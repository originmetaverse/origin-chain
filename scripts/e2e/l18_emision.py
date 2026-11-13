#!/usr/bin/env python3
"""E2E de L-18 en local: con la génesis de la testnet pública, el autor de cada bloque COBRA.

    ORIGIN_NODO=target/release/origin-chain-node \\
    ORIGIN_WASM=<runtime.compact.compressed.wasm> python3 scripts/e2e/l18_emision.py ensayo
    ... python3 scripts/e2e/l18_emision.py ensayo --sin-pool     # el contrafactual: debe salir en ROJO

Todo es efímero y local (puertos 9957 a 9961 y 30557 a 30561, que se comprueban libres, y carpetas
temporales). No toca la rp1:
  1. Un nodo --dev de usar y tirar genera cinco juegos de llaves con author_rotateKeys, en un keystore
     temporal: el de sesión del validador, y cuatro más cuyas llaves aura hacen de cuenta del validador
     (DISTINTA de su llave aura: así se ve que cobra la cuenta y no la llave), sudo, reserva y grifo.
  2. generar_chain_spec.py construye la génesis de la testnet pública con esas llaves, y
     verificar_chain_spec.py la construye con el WASM de verdad, la compara cuenta por cuenta y saca el raw.
     verificar_chain_spec además rehace la génesis con las mismas entradas y exige que sea idéntica.
     Con --sin-pool, el E2E le quita después los 400M al pool (se los da a la reserva, para que el total
     siga en 1B): es la testnet de la casa de hoy. Primero exige que el verificador lo RECHACE (la guarda
     del pool, de Temis); y como ese rechazo no mide nada de la emisión, arranca luego el validador con el
     chain spec SIN verificar, para medir en bloques que así nadie cobra.
  3. El validador arranca con el RAW y ese keystore, y produce bloques solo.
  4. Se mide por RPC, como lo vería un wallet, entre el bloque A y el B:
       - la cuenta del validador recibe 7 OGC por bloque, el tesoro og/gvtry 2 y el subsidio og/subsy 1,
         y la cuenta de su llave aura, nada;
       - el pool og/ecosy pierde 10 por bloque, y TotalEmitted sube lo mismo;
       - la emisión total no cambia: se libera, no se acuña;
     en el bloque 0, el pool con sus 400M; y la finalidad tiene que pasar del bloque A.
Sale con código 1 en el primer fallo; los nodos se apagan siempre, por su PID.
"""
import copy, json, os, shutil, sys, tempfile, time, urllib.request

AQUI = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, AQUI)
sys.path.insert(0, os.path.join(os.path.dirname(AQUI), "testnet"))
from rv17_tesoro import twox128  # noqa: E402
from upgrade_en_vivo import TOOL  # noqa: E402
import generar_chain_spec as gen  # noqa: E402
import verificar_chain_spec as ver  # noqa: E402

OGC = 10**18
A, B = 2, 12                      # se mide entre estos dos bloques: 10 bloques de emisión
RECOMPENSA = {"autor": 7 * OGC, "gvtry": 2 * OGC, "subsy": 1 * OGC}
ECOSY = gen.ECOSY.hex()
GVTRY = gen.GVTRY.hex()
SUBSY = gen.de_pallet(b"og/subsy").hex()


def falla(msg):
    print(f"❌ {msg}")
    sys.exit(1)


def rpc(url, m, p=None):
    req = urllib.request.Request(url, json.dumps({"id": 1, "jsonrpc": "2.0", "method": m, "params": p or []}).encode(),
                                 {"Content-Type": "application/json"})
    with urllib.request.urlopen(req, timeout=60) as r:
        out = json.load(r)
    if "error" in out:
        raise RuntimeError(f"{m}: {out['error']}")
    return out["result"]


def cabeza(url):
    return int(rpc(url, "chain_getHeader")["number"], 16)


def arrancar(nodo, args, rpc_puerto, p2p_puerto, log):
    """El arranque del verificador: puertos libres y el RPC que responde es el de ESTE nodo."""
    try:
        return ver.arrancar(nodo, args, rpc_puerto, p2p_puerto, log)
    except ver.Falla as e:
        falla(str(e))


apagar = ver.apagar


def clave_cuenta(cuenta_hex):
    import hashlib
    b = bytes.fromhex(cuenta_hex)
    return "0x" + twox128("System") + twox128("Account") + hashlib.blake2b(b, digest_size=16).hexdigest() + cuenta_hex


def libre(url, cuenta_hex, h):
    v = rpc(url, "state_getStorage", [clave_cuenta(cuenta_hex), h])
    return int.from_bytes(bytes.fromhex(v[2:])[16:32], "little") if v else 0


def valor_u128(url, pallet, item, h):
    v = rpc(url, "state_getStorage", ["0x" + twox128(pallet) + twox128(item), h])
    return int.from_bytes(bytes.fromhex(v[2:]), "little") if v else 0


def foto(url, n, autor):
    h = rpc(url, "chain_getBlockHash", [n])
    return {
        "autor": libre(url, autor, h), "gvtry": libre(url, GVTRY, h), "subsy": libre(url, SUBSY, h),
        "ecosy": libre(url, ECOSY, h), "emitido": valor_u128(url, "Emission", "TotalEmitted", h),
        "emision_total": valor_u128(url, "Balances", "TotalIssuance", h), "hash": h,
    }


def llaves_de_sesion(nodo, keystore, tmp):
    """Siete juegos (aura sr25519, grandpa ed25519), generados por el nodo en el keystore temporal."""
    p, url = arrancar(nodo, ["--dev", "--tmp", "--keystore-path", keystore, "--rpc-methods", "unsafe"],
                      9957, 30557, os.path.join(tmp, "llaves.log"))
    try:
        juegos = []
        for _ in range(7):
            b = bytes.fromhex(rpc(url, "author_rotateKeys")[2:])
            if len(b) != 64:
                falla(f"author_rotateKeys devolvió {len(b)} bytes, no 64 (aura + grandpa)")
            juegos.append((b[:32], b[32:]))
        return juegos
    finally:
        apagar(p)


def ensayo(sin_pool):
    nodo, wasm = os.environ.get("ORIGIN_NODO"), os.environ.get("ORIGIN_WASM")
    if not nodo or not wasm:
        falla("declara ORIGIN_NODO (el binario del nodo) y ORIGIN_WASM (el runtime que va en la génesis)")
    tmp = tempfile.mkdtemp(prefix="origin-l18-")
    keystore, base = os.path.join(tmp, "keystore"), os.path.join(tmp, "base")
    validador = None
    try:
        juegos = llaves_de_sesion(nodo, keystore, tmp)
        (aura, grandpa), (cuenta, _), (sudo, _), (reserva, _), (grifo, _) = juegos[:5]
        # El reparto del voto (David, 13-nov): dos hermanas con 1M cada una y 300M de la reserva al tesoro.
        reparto = [("Hermana A", juegos[5][0], 1_000_000 * OGC), ("Hermana B", juegos[6][0], 1_000_000 * OGC)]
        autor, llave_aura = cuenta.hex(), aura.hex()
        print(f"1 · llaves nuevas: validador {gen.a_ss58(cuenta)[:12]}… (aura {gen.a_ss58(aura)[:12]}…), "
              f"sudo {gen.a_ss58(sudo)[:12]}…, reserva {gen.a_ss58(reserva)[:12]}…, grifo {gen.a_ss58(grifo)[:12]}…")

        genesis = gen.transformar(gen.preset(nodo, "mainnet_genesis"), gen.jueces_de(nodo, TOOL), sudo, reserva,
                                  grifo, [(cuenta, aura, grandpa)], 10_000_000 * OGC, reparto, 300_000_000 * OGC)
        buena = copy.deepcopy(genesis)
        if sin_pool:
            sal = genesis["balances"]["balances"]
            pool = next(x for x in sal if gen.a_bytes(x[0]) == gen.ECOSY)
            sal.remove(pool)
            next(x for x in sal if gen.a_bytes(x[0]) == reserva)[1] += pool[1]
            print("   CONTRAFACTUAL: el pool og/ecosy, sin fondos (sus 400M pasan a la reserva)")
        spec, raw = os.path.join(tmp, "testnet.json"), os.path.join(tmp, "testnet-raw.json")
        json.dump(gen.chain_spec(genesis, open(wasm, "rb").read(), "Origin Chain Testnet (ensayo L-18)",
                                 "origin_chain_testnet_ensayo", "ogct", []), open(spec, "w"))
        print(f"2 · génesis de la testnet pública generada ({os.path.getsize(spec)} bytes); se verifica:")
        if sin_pool:
            try:
                ver.verificar(nodo, TOOL, wasm, spec, raw, esperado=buena)
            except (ver.Falla, gen.Rechazo) as e:
                print(f"   el verificador la rechaza, como debe: {e}")
            else:
                falla("el verificador aceptó una génesis sin pool")
            print("   CONTRAFACTUAL: el validador arranca con el chain spec SIN verificar, para medir la emisión")
            cadena = spec
        else:
            try:
                ver.verificar(nodo, TOOL, wasm, spec, raw, esperado=buena)
            except (ver.Falla, gen.Rechazo) as e:
                falla(f"verificar_chain_spec: {e}")
            cadena = raw

        validador, url = arrancar(nodo, ["--chain", cadena, "--validator", "--force-authoring", "--base-path", base,
                                         "--keystore-path", keystore, "--name", "ensayo-l18",
                                         # Un validador de verdad guarda su llave de red (la rp1 lo hace en
                                         # arrancar.sh); éste es de usar y tirar, y se la genera al arrancar.
                                         "--unsafe-force-node-key-generation"],
                                  9958, 30558, os.path.join(tmp, "validador.log"))
        for _ in range(240):
            if cabeza(url) >= B:
                break
            if validador.poll() is not None:
                falla("el validador se cayó; mira " + os.path.join(tmp, "validador.log"))
            time.sleep(1)
        else:
            falla(f"el validador no llegó al bloque {B} en 4 minutos (va por #{cabeza(url)})")
        print(f"3 · el validador, arrancado con el {'chain spec SIN verificar' if sin_pool else 'raw'}, produce "
              f"bloques solo: #{cabeza(url)}")

        cero, fa, fb = foto(url, 0, autor), foto(url, A, autor), foto(url, B, autor)
        esperado_pool = 0 if sin_pool else gen.POOL
        if cero["ecosy"] != esperado_pool:
            falla(f"bloque 0: el pool og/ecosy tiene {cero['ecosy'] / OGC} OGC, no {esperado_pool / OGC}")
        hermanas = [libre(url, c.hex(), cero["hash"]) for _, c, _ in reparto]
        if hermanas != [v for _, _, v in reparto]:
            falla(f"bloque 0: las hermanas tienen {[h / OGC for h in hermanas]} OGC, no 1M cada una")
        if cero["gvtry"] != (249_000_000 + 300_000_000) * OGC:
            falla(f"bloque 0: el tesoro tiene {cero['gvtry'] / OGC:,.0f} OGC, no 549M")
        print(f"4 · bloque 0: pool og/ecosy con {cero['ecosy'] / OGC:,.0f} OGC; las dos hermanas con 1M cada una "
              f"y el tesoro con {cero['gvtry'] / OGC:,.0f} OGC (300M de la reserva)")

        n = B - A
        delta = {k: fb[k] - fa[k] for k in ("autor", "gvtry", "subsy", "ecosy", "emitido", "emision_total")}
        print(f"5 · del bloque {A} al {B} ({n} bloques): autor {delta['autor'] / OGC:+.4f} OGC, "
              f"tesoro {delta['gvtry'] / OGC:+.4f}, subsidio {delta['subsy'] / OGC:+.4f}, "
              f"pool {delta['ecosy'] / OGC:+.4f}, TotalEmitted {delta['emitido'] / OGC:+.4f}, "
              f"emisión total {delta['emision_total'] / OGC:+.4f}")
        esperado = {"autor": n * RECOMPENSA["autor"], "gvtry": n * RECOMPENSA["gvtry"],
                    "subsy": n * RECOMPENSA["subsy"], "ecosy": -n * 10 * OGC, "emitido": n * 10 * OGC,
                    "emision_total": 0}
        malos = [k for k in esperado if delta[k] != esperado[k]]
        aura_a, aura_b = libre(url, llave_aura, fa["hash"]), libre(url, llave_aura, fb["hash"])
        if (aura_a, aura_b) != (0, 0):
            malos.append(f"la cuenta de la llave aura cobró ({aura_a} → {aura_b}): debía cobrar la del validador")
        if malos:
            falla("no cuadra: " + ", ".join(f"{k} {delta[k] / OGC:+} ≠ {esperado[k] / OGC:+}" if k in delta else k
                                             for k in malos))
        fin = int(rpc(url, "chain_getHeader", [rpc(url, "chain_getFinalizedHead")])["number"], 16)
        if fin <= A:
            falla(f"la finalidad va por #{fin}: no pasó del bloque {A}")
        print(f"6 · la finalidad avanza: #{fin}")
        print(f"✅ L-18: con el pool fondeado, el autor cobra 7 OGC por bloque, el tesoro 2 y el subsidio 1,"
              f" sin acuñar nada")
    finally:
        apagar(validador)
        if os.environ.get("ORIGIN_CONSERVAR") != "1":
            shutil.rmtree(tmp, ignore_errors=True)
        else:
            print(f"   (conservado en {tmp})")


if __name__ == "__main__":
    if len(sys.argv) < 2 or sys.argv[1] != "ensayo":
        falla("uso: l18_emision.py ensayo [--sin-pool]")
    ensayo("--sin-pool" in sys.argv[2:])
