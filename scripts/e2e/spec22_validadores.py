#!/usr/bin/env python3
"""E2E del spec 22 contra la testnet viva: el conjunto de validadores deja de ser fijo.

    ORIGIN_RPC=http://127.0.0.1:9944 python3 scripts/e2e/spec22_validadores.py comprobar
    ORIGIN_RPC=... ORIGIN_RPC_NUEVO=http://127.0.0.1:9945 python3 scripts/e2e/spec22_validadores.py alta
    ORIGIN_RPC=... python3 scripts/e2e/spec22_validadores.py baja

comprobar (no cambia el conjunto):
  1. la migración: Validators.Validators es EXACTAMENTE el conjunto activo de la sesión;
  2. un alta sin llaves de sesión → SinLlavesDeSesion; quitar al único → TooFewValidators;
  3. session.purge_keys de Alice → la filtra el runtime (System.CallFiltered).
alta (//Bob, con un nodo nuevo que ya corre con --validator en ORIGIN_RPC_NUEVO):
  4. el nodo nuevo genera sus llaves (author_rotateKeys); //Bob las registra con set_keys y el
     nodo confirma que las tiene (author_hasSessionKeys);
  5. sudo(add_validator(//Bob)) y dos forzar_rotacion en bloques distintos;
  6. Session, Aura y GRANDPA tienen a los dos, la finalidad avanza más allá del cambio y hay
     bloques de los DOS autores (el slot de Aura).
baja:
  7. sudo(remove_validator(//Bob)) y dos forzar_rotacion; Session, Aura y GRANDPA vuelven a uno y
     la finalidad avanza. Sólo entonces se apaga el nodo nuevo.
Se detiene en el primer fallo, con código de salida 1.
"""
import json, os, subprocess, sys, time, urllib.request

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from upgrade_en_vivo import TOOL, ALICE, rpc, best, finalizado, eventos, falla  # noqa: E402
from rv17_tesoro import xxh64, twox128, BOB, BOB_HEX  # noqa: E402

ALICE_HEX = "d43593c715fdd31c61141abd04a99fd6822c8558854ccde39a5684e7a56da27d"
SPEC = 22


def k(pallet, item, sufijo=""):
    return "0x" + twox128(pallet) + twox128(item) + sufijo


def compacto(b):
    """(valor, bytes que ocupa) de un Compact<u32> SCALE pequeño."""
    m = b[0] & 3
    if m == 0:
        return b[0] >> 2, 1
    if m == 1:
        return int.from_bytes(b[:2], "little") >> 2, 2
    return int.from_bytes(b[:4], "little") >> 2, 4


def lista(clave, ancho):
    r = rpc("state_getStorage", [clave])["result"]
    if r is None:
        return None
    b = bytes.fromhex(r[2:])
    n, o = compacto(b)
    return [b[o + i * ancho:o + (i + 1) * ancho].hex() for i in range(n)]


def estado():
    return {
        "deseado": lista(k("Validators", "Validators"), 32),
        "sesion": lista(k("Session", "Validators"), 32),
        "aura": lista(k("Aura", "Authorities"), 32),
        "grandpa": lista(k("Grandpa", "Authorities"), 40),
    }


def rpc_en(url, m, p=None):
    req = urllib.request.Request(url, json.dumps({"id": 1, "jsonrpc": "2.0", "method": m, "params": p or []}).encode(),
                                 {"Content-Type": "application/json"})
    with urllib.request.urlopen(req, timeout=60) as r:
        return json.load(r)


def enviar(llamada, firmante="//Alice", cuenta=ALICE):
    """Firma como `firmante` con su nonce, envía y devuelve (bloque, eventos) de su inclusión."""
    genesis = rpc("chain_getBlockHash", [0])["result"]
    v = rpc("state_getRuntimeVersion")["result"]
    nonce = rpc("system_accountNextIndex", [cuenta])["result"]
    xt = subprocess.run([TOOL, "firmar", llamada, str(nonce), genesis, str(v["specVersion"]), str(v["transactionVersion"])],
                        capture_output=True, text=True, check=True, env=dict(os.environ, ORIGIN_FIRMANTE=firmante)).stdout.strip()
    n0 = best()
    r = rpc("author_submitExtrinsic", [xt])
    if "error" in r:
        falla(f"{llamada}: rechazada en el pool: {r['error']}")
    t0 = time.time()
    while time.time() - t0 < 90:
        for n in range(n0 + 1, best() + 1):
            evs = eventos(n)
            if any("ExtrinsicSuccess" in e or "ExtrinsicFailed" in e for e in evs) and \
                    rpc("system_accountNextIndex", [cuenta])["result"] > nonce:
                return n, evs
        time.sleep(2)
    falla(f"{llamada}: no se incluyó en 90 s")


def sudo_error(evs, indice_error):
    return any("Sudid" in e and "index: 15" in e and f"error: [{indice_error}, 0, 0, 0]" in e for e in evs)


def esperar_rotacion(desde, espera=120):
    t0 = time.time()
    while time.time() - t0 < espera:
        for n in range(desde, best() + 1):
            if any("Session(Event::NewSession" in e or "NewSession" in e for e in eventos(n)):
                return n
        time.sleep(2)
    falla(f"no hubo rotación de sesión en {espera} s desde #{desde}")


def forzar_dos_veces():
    n, evs = enviar("forzar_rotacion")
    if not any("RotacionAdelantada" in e for e in evs):
        falla("forzar_rotacion no se aceptó\n" + "\n".join(evs))
    r1 = esperar_rotacion(n)
    n, evs = enviar("forzar_rotacion")
    if not any("RotacionAdelantada" in e for e in evs):
        falla("el segundo forzar_rotacion no se aceptó\n" + "\n".join(evs))
    r2 = esperar_rotacion(n)
    return r1, r2


def esperar_finalidad(mas_alla, espera=120):
    t0 = time.time()
    while time.time() - t0 < espera:
        if finalizado() > mas_alla:
            return finalizado()
        time.sleep(3)
    falla(f"la finalidad no pasó de #{mas_alla} en {espera} s (va en #{finalizado()})")


def autores(desde, hasta, n_autoridades):
    """Índices de autor de Aura (slot % n) de los bloques [desde, hasta]."""
    vistos = set()
    for n in range(desde, hasta + 1):
        h = rpc("chain_getHeader", [rpc("chain_getBlockHash", [n])["result"]])["result"]
        for log in h["digest"]["logs"]:
            b = bytes.fromhex(log[2:])
            if b[0] == 6 and b[1:5] == b"aura":
                ln, o = compacto(b[5:])
                slot = int.from_bytes(b[5 + o:5 + o + 8], "little")
                vistos.add(slot % n_autoridades)
    return vistos


def comprobar():
    v = rpc("state_getRuntimeVersion")["result"]
    if v["specVersion"] < SPEC:
        falla(f"la cadena está en spec {v['specVersion']}, no en {SPEC}")
    e = estado()
    if e["deseado"] is None:
        falla("Validators.Validators no existe: la migración no corrió")
    if e["deseado"] != e["sesion"]:
        falla(f"el conjunto {e['deseado']} no es el activo {e['sesion']}")
    print(f"1 ✅ spec {v['specVersion']} · la migración copió el conjunto activo: {[x[:8] for x in e['deseado']]}")
    n, evs = enviar(f"alta_validador:0x{BOB_HEX}")
    if not sudo_error(evs, 4):
        falla("un alta sin llaves no dio SinLlavesDeSesion (Module 15, error 4)\n" + "\n".join(evs))
    n2, evs2 = enviar(f"baja_validador:0x{e['deseado'][0]}")
    if len(e["deseado"]) == 1 and not sudo_error(evs2, 3):
        falla("quitar al único no dio TooFewValidators (Module 15, error 3)\n" + "\n".join(evs2))
    print(f"2 ✅ #{n}: alta sin llaves → SinLlavesDeSesion · #{n2}: quitar al único → TooFewValidators")
    n, evs = enviar("purgar_llaves")
    if not any("ExtrinsicFailed" in x and "index: 0, error: [5, 0, 0, 0]" in x for x in evs):
        falla("session.purge_keys no la filtró el runtime (System.CallFiltered)\n" + "\n".join(evs))
    if estado()["sesion"] != e["sesion"]:
        falla("el conjunto de la sesión cambió tras el purge filtrado")
    print(f"3 ✅ #{n}: session.purge_keys → System.CallFiltered; la sesión sigue igual")


def alta():
    nuevo = os.environ["ORIGIN_RPC_NUEVO"]
    llaves = rpc_en(nuevo, "author_rotateKeys")["result"]
    n, evs = enviar(f"transferir:0x{BOB_HEX}:{10 * 10**18}")
    if not any("Transfer" in x for x in evs):
        falla("la transferencia a //Bob no entró\n" + "\n".join(evs))
    n, evs = enviar(f"set_keys:{llaves}", "//Bob", BOB)
    if not any("ExtrinsicSuccess" in x for x in evs):
        falla("set_keys de //Bob falló\n" + "\n".join(evs))
    sufijo = xxh64(bytes.fromhex(BOB_HEX), 0).to_bytes(8, "little").hex() + BOB_HEX
    if rpc("state_getStorage", [k("Session", "NextKeys", sufijo)])["result"] != llaves:
        falla("Session.NextKeys(//Bob) no son las llaves que generó el nodo nuevo")
    if rpc_en(nuevo, "author_hasSessionKeys", [llaves])["result"] is not True:
        falla("el nodo nuevo no tiene en su almacén las llaves registradas")
    print(f"4 ✅ #{n}: //Bob registró las llaves de su nodo, y el nodo las tiene")
    n, evs = enviar(f"alta_validador:0x{BOB_HEX}")
    if not any("ValidatorAdded" in x for x in evs):
        falla("add_validator(//Bob) no entró\n" + "\n".join(evs))
    r1, r2 = forzar_dos_veces()
    print(f"5 ✅ #{n}: ValidatorAdded · rotaciones forzadas en #{r1} (encola) y #{r2} (activa)")
    f = esperar_finalidad(r2)
    e = estado()
    if e["sesion"] != [ALICE_HEX, BOB_HEX] or len(e["aura"]) != 2 or len(e["grandpa"]) != 2:
        falla(f"tras la activación: sesión {e['sesion']}, Aura {len(e['aura'])}, GRANDPA {len(e['grandpa'])}")
    b0 = best()
    t0 = time.time()
    while best() < b0 + 12 and time.time() - t0 < 180:
        time.sleep(3)
    vistos = autores(b0, best(), 2)
    if vistos != {0, 1}:
        falla(f"en #{b0}..#{best()} sólo producen los autores {vistos}")
    f2 = esperar_finalidad(best() - 2)
    print(f"6 ✅ sesión, Aura y GRANDPA con 2 · finalidad #{f} > #{r2} y luego #{f2} · bloques de los dos autores en #{b0}..#{best()}")


def baja():
    n, evs = enviar(f"baja_validador:0x{BOB_HEX}")
    if not any("ValidatorRemoved" in x for x in evs):
        falla("remove_validator(//Bob) no entró\n" + "\n".join(evs))
    r1, r2 = forzar_dos_veces()
    f = esperar_finalidad(r2)
    e = estado()
    if e["sesion"] != [ALICE_HEX] or len(e["aura"]) != 1 or len(e["grandpa"]) != 1:
        falla(f"tras la baja: sesión {e['sesion']}, Aura {len(e['aura'])}, GRANDPA {len(e['grandpa'])}")
    print(f"7 ✅ #{n}: ValidatorRemoved · rotaciones #{r1} y #{r2} · finalizado #{f}: sesión, Aura y GRANDPA con 1. Ya se puede apagar el nodo nuevo.")


if __name__ == "__main__":
    {"comprobar": comprobar, "alta": alta, "baja": baja}[sys.argv[1]]()
