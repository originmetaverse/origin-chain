#!/usr/bin/env python3
"""Lo que la cadena COBRA a cada bloque, leído por RPC. No firma ni envía nada.

    ORIGIN_RPC=http://127.0.0.1:9944 python3 scripts/e2e/peso_de_bloque.py [desde] [hasta]
    ... python3 scripts/e2e/peso_de_bloque.py 8 14 --espera <ref_time_ps> <proof_bytes>

Imprime, por bloque, la spec con la que se ejecutó, cuántos extrinsics trae y el peso de la clase
`mandatory` (lo que cobran los hooks y los inherentes: `System.BlockWeight`).

Para qué (Charon, 30-nov-2026): comprobar por el canal del consumidor que un upgrade aplica un peso
MEDIDO. Con la spec 24, el hook de la emisión dejó de cobrar una estimación a mano (3 lecturas y 6
escrituras, proof 0) y pasó a cobrar el máximo de sus seis caminos medidos. En el ensayo, un bloque
vacío pasó de 1725,2 a 2637,8 µs y de 3136 a 14538 bytes de proof: +912,6 µs y +11402, que es
exactamente la diferencia entre los dos pesos.

Con --espera, compara el ÚLTIMO bloque vacío de la spec más vieja del rango con el último bloque vacío
de la más nueva, y sale con 1 si la diferencia no es la pedida. El primer bloque tras un upgrade lleva
además el coste de la migración: por eso se toma el último.
"""
import json, os, sys, urllib.request

RPC = os.environ.get("ORIGIN_RPC", "http://127.0.0.1:9944")
BLOCK_WEIGHT = "0x26aa394eea5630e07c48ae0c9558cef734abf5cb34d6244378cddbf18e849d96"  # System.BlockWeight


def rpc(metodo, params=None):
    cuerpo = json.dumps({"id": 1, "jsonrpc": "2.0", "method": metodo, "params": params or []}).encode()
    with urllib.request.urlopen(urllib.request.Request(RPC, cuerpo, {"Content-Type": "application/json"}), timeout=120) as r:
        respuesta = json.load(r)
    if "result" not in respuesta:
        sys.exit(f"{metodo}{params}: {respuesta.get('error')}")
    return respuesta["result"]


def compacto(b, i):
    modo = b[i] & 3
    if modo == 0:
        return b[i] >> 2, i + 1
    if modo == 1:
        return int.from_bytes(b[i:i + 2], "little") >> 2, i + 2
    if modo == 2:
        return int.from_bytes(b[i:i + 4], "little") >> 2, i + 4
    n = (b[i] >> 2) + 4
    return int.from_bytes(b[i + 1:i + 1 + n], "little"), i + 1 + n


def bloque(n):
    h = rpc("chain_getBlockHash", [n])
    crudo = bytes.fromhex(rpc("state_getStorage", [BLOCK_WEIGHT, h])[2:])
    i, clases = 0, []
    for _ in range(3):  # normal, operational, mandatory
        ref, i = compacto(crudo, i)
        proof, i = compacto(crudo, i)
        clases.append((ref, proof))
    return {
        "n": n,
        "spec": rpc("state_getRuntimeVersion", [h])["specVersion"],
        "extrinsics": len(rpc("chain_getBlock", [h])["block"]["extrinsics"]),
        "ref": clases[2][0],
        "proof": clases[2][1],
    }


def main():
    args = sys.argv[1:]
    espera = None
    if "--espera" in args:
        i = args.index("--espera")
        espera = (int(args[i + 1]), int(args[i + 2]))
        args = args[:i] + args[i + 3:]
    cabeza = int(rpc("chain_getHeader")["number"], 16)
    hasta = int(args[1]) if len(args) > 1 else cabeza
    desde = int(args[0]) if args else max(1, hasta - 5)
    filas = [bloque(n) for n in range(desde, hasta + 1)]
    for f in filas:
        print(f"bloque #{f['n']} · spec {f['spec']} · {f['extrinsics']} extrinsics · "
              f"mandatory {f['ref'] / 1e6:.1f} µs, proof {f['proof']}")
    if espera is None:
        return
    specs = sorted({f["spec"] for f in filas})
    if len(specs) < 2:
        sys.exit("❌ el rango no cruza un upgrade: todos los bloques son de la misma spec")
    vacios = lambda spec: [f for f in filas if f["spec"] == spec and f["extrinsics"] == 1]
    antes, despues = vacios(specs[0]), vacios(specs[-1])
    if not antes or not despues:
        sys.exit("❌ falta un bloque vacío de la spec vieja o de la nueva en el rango")
    d_ref, d_proof = despues[-1]["ref"] - antes[-1]["ref"], despues[-1]["proof"] - antes[-1]["proof"]
    print(f"spec {specs[0]} (#{antes[-1]['n']}) → spec {specs[-1]} (#{despues[-1]['n']}): "
          f"ref_time {d_ref / 1e6:+.1f} µs, proof {d_proof:+d}")
    if (d_ref, d_proof) != espera:
        sys.exit(f"❌ se esperaba ref_time {espera[0] / 1e6:+.1f} µs y proof {espera[1]:+d}")
    print("✅ la cadena cobra el peso esperado")


main()
