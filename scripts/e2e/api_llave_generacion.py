#!/usr/bin/env python3
"""E2E de AgentKeyStateApi: la llave vigente y la generación de un DID, por el canal del consumidor.

    ORIGIN_NODO=<nodo con la spec 25 dentro> ORIGIN_FIRMADOR=<firmar_como_wallet de la misma rama> \\
    python3 scripts/e2e/api_llave_generacion.py

Arranca un nodo --dev de usar y tirar (puertos 9971 y 30971) y, firmando como un wallet:
  1. registra un DID de agente con una llave Ed25519 de ENSAYO (semilla fija y pública);
  2. pregunta a la API por ese DID, por state_call en el bloque FINALIZADO, como hará Nexus:
     tiene que dar (llave de nacimiento, generación 0);
  3. rota la llave, firmada por la vigente y por la nueva;
  4. vuelve a preguntar: (llave nueva, generación 1);
  5. reenvía la MISMA rotación (firmada para la generación 0): tiene que fallar y la respuesta no cambia.
Y los contrafactuales de la propia API: un DID que no existe da None, y la cuenta del agente en lugar de
su DID también da None (la API se consulta por DID).
Sale con 1 en el primer fallo; el nodo se apaga siempre, por su PID.

Charon, 1-dic-2026. La runtime API se probó en nativo con contrafactuales (rama 85df697); esto la prueba
por RPC, como la consumirán Vega (Nexus) y Eunomía (la OIT de las AGIs).
"""
import os
import subprocess
import sys
import tempfile
import time

AQUI = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, AQUI)
sys.path.insert(0, os.path.join(os.path.dirname(AQUI), "testnet"))
import verificar_chain_spec as ver  # noqa: E402

SEMILLA_1 = "11" * 32  # llaves de ENSAYO: públicas, nunca de verdad
SEMILLA_2 = "22" * 32
ALICE = "d43593c715fdd31c61141abd04a99fd6822c8558854ccde39a5684e7a56da27d"
ALICE_SS58 = "5GrwvaEF5zXb26Fz9rcQpDWS57CtERHpNehXCPcNoHGKutQY"


def falla(texto):
    raise SystemExit(f"❌ {texto}")


def firmador(*args):
    return subprocess.run([os.environ["ORIGIN_FIRMADOR"], *args], capture_output=True, text=True,
                          check=True).stdout.strip()


def agente(semilla):
    """(llave pública, DID de nacimiento) en hex sin 0x, como los calcula el runtime."""
    datos = dict(linea.rsplit(" ", 1) for linea in firmador("agente", semilla).splitlines())
    return datos["ed25519 publica"][2:], datos["did"][2:]


def main():
    nodo = os.environ.get("ORIGIN_NODO")
    if not os.environ.get("ORIGIN_FIRMADOR"):
        falla("declara ORIGIN_FIRMADOR")
    # Sin ORIGIN_NODO, usa el nodo de ORIGIN_RPC: así corre como --despues del ensayo de upgrade, sobre
    # la cadena ya subida y con el WASM exacto que se activaría.
    if nodo:
        tmp = tempfile.mkdtemp(prefix="api-llave-")
        proc, url = ver.arrancar(nodo, ["--dev", "--tmp", "--in-peers", "0", "--out-peers", "0"], 9971, 30971,
                                 os.path.join(tmp, "nodo.log"))
    elif os.environ.get("ORIGIN_RPC"):
        proc, url = None, os.environ["ORIGIN_RPC"]
    else:
        falla("declara ORIGIN_NODO (arranca uno) u ORIGIN_RPC (usa uno en marcha)")
    rpc = lambda m, p=None: ver.rpc(url, m, p or [])
    try:
        version = rpc("state_getRuntimeVersion")
        genesis = rpc("chain_getBlockHash", [0])
        print(f"nodo {proc.pid if proc else url}: spec {version['specVersion']} · génesis {genesis[:18]}…")

        def enviar(llamada):
            nonce = rpc("system_accountNextIndex", [ALICE_SS58])
            xt = firmador("firmar", llamada, str(nonce), genesis, str(version["specVersion"]),
                          str(version["transactionVersion"]))
            return rpc("author_submitExtrinsic", [xt])

        def api(did_hex):
            fin = rpc("chain_getFinalizedHead")
            b = bytes.fromhex(rpc("state_call", ["AgentKeyStateApi_current_key_and_generation",
                                                 "0x" + did_hex, fin])[2:])
            if b == b"\x00":
                return None
            if len(b) != 37 or b[0] != 1:
                falla(f"respuesta SCALE inesperada: {b.hex()}")
            return b[1:33].hex(), int.from_bytes(b[33:37], "little")

        def esperar(pred, texto, segundos=90):
            limite = time.monotonic() + segundos
            while time.monotonic() < limite:
                r = pred()
                if r:
                    return r
                time.sleep(1)
            falla(f"no llegó: {texto}")

        llave_1, did = agente(SEMILLA_1)
        llave_2, _ = agente(SEMILLA_2)
        print(f"DID de ensayo 0x{did[:16]}… · llave 1 0x{llave_1[:12]}… · llave 2 0x{llave_2[:12]}…")

        print(f"contrafactual: un DID que no existe → {api('ab' * 32)}")
        if api("ab" * 32) is not None:
            falla("un DID que no existe no da None")

        enviar(f"registrar_agente:{SEMILLA_1}")
        r = esperar(lambda: api(did), "el DID registrado, en un bloque finalizado")
        print(f"tras registrar: {('0x' + r[0][:12] + '…', r[1])}")
        if r != (llave_1, 0):
            falla(f"tras registrar se esperaba (llave 1, 0) y dio {r}")
        if api(ALICE) is not None:
            falla("la cuenta del agente, en lugar de su DID, no da None")
        print("contrafactual: la cuenta en lugar del DID → None")

        rotacion = f"rotar_agente:{SEMILLA_1}:{SEMILLA_2}:{did}:0:{genesis[2:]}"
        enviar(rotacion)
        r = esperar(lambda: (x := api(did)) and x[1] == 1 and x, "la rotación, en un bloque finalizado")
        print(f"tras rotar: {('0x' + r[0][:12] + '…', r[1])}")
        if r != (llave_2, 1):
            falla(f"tras rotar se esperaba (llave 2, 1) y dio {r}")

        try:
            enviar(rotacion)  # la misma, firmada para la generación 0
            reenvio = "aceptada en el pool"
        except Exception as e:
            reenvio = f"rechazada ({str(e)[:80]})"
        cabeza = rpc("chain_getHeader")["number"]
        esperar(lambda: int(rpc("chain_getHeader", [rpc("chain_getFinalizedHead")])["number"], 16)
                >= int(cabeza, 16) + 2, "dos bloques finalizados más")
        print(f"reenvío de la rotación vieja: {reenvio} · la API dice {api(did)[1]}")
        if api(did) != (llave_2, 1):
            falla("el reenvío de una rotación vieja cambió la llave o la generación")
        print("✅ AgentKeyStateApi: registro → (llave, 0); rotación → (nueva, 1); reenvío sin efecto; None donde toca")
    finally:
        if proc:
            proc.terminate()
            try:
                proc.wait(timeout=20)
            except subprocess.TimeoutExpired:
                proc.kill()
            print(f"nodo {proc.pid} apagado")


main()
