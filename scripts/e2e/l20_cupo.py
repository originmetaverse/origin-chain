#!/usr/bin/env python3
"""Ejecuta L-20 con el WASM spec25, un nodo propio y el firmador de Origin Wallet.

ORIGIN_NODO, ORIGIN_FIRMADOR y ORIGIN_WASM apuntan a artefactos del mismo build.
--sin-tope usa la política Root con Q=u32::MAX en un génesis nuevo. Mantiene las
mismas aserciones y debe quedar rojo al admitir la llamada 101 de la cuenta pobre.
"""
import argparse
import hashlib
import json
import os
from pathlib import Path
import re
import subprocess
import tempfile

from l19_genesis import cuenta, esperar, eventos_del_extrinsic, exigir, gen, ver


ALICE = bytes.fromhex("d43593c715fdd31c61141abd04a99fd6822c8558854ccde39a5684e7a56da27d")


def firmador(tool, *args, semilla=None):
    env = dict(os.environ, ORIGIN_FIRMANTE="//Alice")
    env.pop("ORIGIN_FIRMANTE_FICHERO", None)
    if semilla is not None:
        env["ORIGIN_FIRMANTE_FICHERO"] = str(semilla)
    return subprocess.run([tool, *args], env=env, capture_output=True, text=True, check=True).stdout.strip()


def generar_firmante(tool, carpeta, nombre):
    semilla = Path(carpeta) / nombre
    datos = firmador(tool, "generar_cuenta", str(semilla))
    publica = next(linea.split()[-1] for linea in datos.splitlines() if linea.startswith("sr25519 publica"))
    return bytes.fromhex(publica[2:]), semilla


def cotizar(rpc, xt, bloque):
    raw = bytes.fromhex(rpc("state_call", ["EffectiveFeesApi_quote_effective_fee", xt, bloque])[2:])
    cursor = 0
    error = f"cotización inválida: {raw.hex()}"

    def entero(ancho):
        nonlocal cursor
        fin = cursor + ancho
        exigir(fin <= len(raw), error)
        valor = int.from_bytes(raw[cursor:fin], "little")
        cursor = fin
        return valor

    def opcional(ancho):
        tag = entero(1)
        exigir(tag in (0, 1), error)
        return entero(ancho) if tag == 1 else None

    exigir(entero(1) == 0, error)  # Result::Ok
    resultado = entero(1)
    exigir(resultado in (0, 1), error)
    cobro = (entero(16), entero(16)) if resultado == 0 else None
    cotizacion = {
        "cobro": cobro,
        "cupo_restante": entero(4),
        "ventana_termina_en": opcional(4),
        "version_politica": entero(4),
        "maximo": opcional(16),
    }
    exigir(cursor == len(raw) and (cobro is None) == (cotizacion["maximo"] is None), error)
    return cotizacion


def buscar_inclusiones(rpc, tool, desde, extrinsics, segundos=360):
    pendientes = set(extrinsics)
    incluidos = {}
    ultimo = desde

    def buscar():
        nonlocal ultimo
        mejor = int(rpc("chain_getHeader")["number"], 16)
        for numero in range(ultimo + 1, mejor + 1):
            h = rpc("chain_getBlockHash", [numero])
            x = rpc("chain_getBlock", [h])["block"]["extrinsics"]
            coincidencias = [(i, xt) for i, xt in enumerate(x) if xt in pendientes]
            if coincidencias:
                clave = "0x" + ver.twox128("System") + ver.twox128("Events")
                eventos = firmador(tool, "eventos", rpc("state_getStorage", [clave, h]))
                for indice, xt in coincidencias:
                    evs = eventos_del_extrinsic(eventos, indice)
                    exigir(any("System(Event::ExtrinsicSuccess" in e for e in evs),
                           f"extrinsic {indice} del bloque {numero} falló: {evs}")
                    incluidos[xt] = (numero, h, evs)
                    pendientes.remove(xt)
        ultimo = mejor
        return incluidos if not pendientes else None

    return esperar(buscar, f"faltan inclusiones desde el bloque {desde}", segundos)


def liquidacion(evs):
    evento = next((e for e in evs if "Fees(Event::TransactionFeeSettled" in e), "")
    valores = re.search(r"user_paid: (\d+), pool_covered: (\d+)", evento)
    total = next((e for e in evs if "TransactionPayment(Event::TransactionFeePaid" in e), "")
    bruto = re.search(r"actual_fee: (\d+), tip: 0\b", total)
    exigir(valores and bruto, f"faltan liquidación y fee corregido: {evs}")
    return int(valores[1]), int(valores[2]), int(bruto[1])


def comprobar_finalidad(rpc, numero, incluido):
    final = rpc("chain_getFinalizedHead")
    if int(rpc("chain_getHeader", [final])["number"], 16) < numero:
        return None
    canonico = rpc("chain_getBlockHash", [numero])
    exigir(canonico == incluido,
           f"la inclusión observada en {incluido} difiere del bloque finalizado {canonico} a altura {numero}")
    return final


def uso(rpc, publica, bloque):
    pre = ver.twox128("Fees") + ver.twox128("FreeSubsidyUsage")
    clave = "0x" + pre + hashlib.blake2b(publica, digest_size=16).hexdigest() + publica.hex()
    valor = rpc("state_getStorage", [clave, bloque])
    if valor is None:
        return None
    raw = bytes.fromhex(valor[2:])
    exigir(len(raw) == 12, f"uso con longitud inesperada: {len(raw)}")
    return tuple(int.from_bytes(raw[i:i + 4], "little") for i in range(0, 12, 4))


def probar(url, tool, cuentas, sin_perfil, sin_tope):
    def rpc(m, p=None):
        return ver.rpc(url, m, p)

    def mejor():
        return int(rpc("chain_getHeader")["number"], 16)

    def firmar(llamada, publica, semilla, nonce=None):
        if nonce is None:
            nonce = rpc("system_accountNextIndex", [gen.a_ss58(publica)])
        xt = firmador(tool, "firmar", llamada, str(nonce), genesis, "25", str(version["transactionVersion"]), semilla=semilla)
        return xt if xt.startswith("0x") else "0x" + xt

    def cotizar_llamada(llamada, publica, nonce, bloque):
        xt = firmador(tool, "plantilla_cotizacion", llamada, publica.hex(), str(nonce))
        return cotizar(rpc, xt if xt.startswith("0x") else "0x" + xt, bloque)

    def enviar(llamada):
        xt = firmar(llamada, ALICE, None)
        desde = mejor()
        rpc("author_submitExtrinsic", [xt])
        return buscar_inclusiones(rpc, tool, desde, [xt], 120)[xt]

    version = rpc("state_getRuntimeVersion")
    exigir(version["specVersion"] == 25, f"se esperaba spec25, recibida {version}")
    genesis = rpc("chain_getBlockHash", [0])

    if sin_tope:
        evs = enviar("cupo_sin_tope_ensayo")[2]
        exigir(any("SubsidyPolicySet" in e and "quota: 4294967295" in e for e in evs), str(evs))

    upload = enviar("subir_codigo_sudo")[2]
    exigir(any("Sudid" in e and "Ok(())" in e for e in upload), str(upload))
    campos = dict(linea.split(None, 1) for linea in firmador(tool, "codigo_minimo").splitlines())
    codigo = campos["keccak"].removeprefix("0x")
    exigir(re.fullmatch(r"[0-9a-fA-F]{64}", codigo), "el firmador no devolvió el hash del contrato")
    instancia = enviar(f"instanciar:{codigo}")[2]
    contrato = next((re.search(r"contract: (0x[0-9a-fA-F]{40})", e) for e in instancia if "Instantiated" in e), None)
    exigir(contrato is not None, str(instancia))
    llamada = f"llamar_l20:{contrato[1][2:]}"

    pobre, pagadora = cuentas
    h = rpc("chain_getBlockHash", [mejor()])
    exigir(cuenta(url, pobre[0], h)["libre"] == gen.DEPOSITO_EXISTENCIAL,
           "el depósito de mapping debe dejar a la cuenta pobre exactamente en ED")
    # Control Blocked con un firmante Desktop+Free y la misma llamada.
    # Se cotiza con plantilla sin enviar nada.
    bloqueada = cotizar_llamada(llamada, sin_perfil, 0, h)
    exigir(bloqueada["cobro"] is None and bloqueada["maximo"] is None,
           "Desktop Free debe quedar Blocked")

    nonces = {p: rpc("system_accountNextIndex", [gen.a_ss58(p)]) for p, _ in cuentas}
    cotizaciones_100 = {}
    cuota = 2**32 - 1 if sin_tope else 100
    for primero, ultimo in [(0, 99), (99, 100)]:
        desde = mejor()
        h = rpc("chain_getBlockHash", [desde])
        lista = []
        for p, seed in cuentas:
            for i in range(primero, ultimo):
                xt = firmar(llamada, p, seed, nonces[p] + i)
                if i == 99:
                    precio = cotizar_llamada(llamada, p, nonces[p] + i, h)
                    exigir(precio["cobro"] is not None and precio["cobro"][0] == 0
                           and precio["cobro"][1] > 0, "la 100 se cotiza gratis")
                    exigir(precio["cupo_restante"] == cuota - 99 and precio["maximo"] > 0,
                           f"cupo o máximo antes de la 100: {precio}")
                    exigir(cotizar(rpc, xt, h) == precio, "la plantilla y la firma tienen distinta cotización")
                    cotizaciones_100[p] = precio
                rpc("author_submitExtrinsic", [xt])
                lista.append(xt)
        consumidas = buscar_inclusiones(rpc, tool, desde, lista)
        for _, _, evs in consumidas.values():
            usuario, pool, bruto = liquidacion(evs)
            exigir(usuario == 0 and pool == bruto and pool > 0, f"regalo incorrecto: {(usuario, pool, bruto)}")
        print(f"{ultimo} inclusiones gratuitas por cuenta", flush=True)

    h = rpc("chain_getBlockHash", [mejor()])
    for publica, _ in cuentas:
        u = uso(rpc, publica, h)
        exigir(u is not None and u[1:] == (0, 100), f"contador después de la 100: {u}")

    p, seed = pobre
    pobre_101 = firmar(llamada, p, seed, nonces[p] + 100)
    antes = cuenta(url, p, h)
    desde_rechazo = mejor()
    try:
        rpc("author_submitExtrinsic", [pobre_101])
    except RuntimeError as error:
        exigir("Inability to pay some fees" in str(error) and "1010" in str(error), str(error))
    else:
        n, _, evs = buscar_inclusiones(rpc, tool, desde_rechazo, [pobre_101], 120)[pobre_101]
        raise AssertionError(f"L-20: la llamada 101 sin saldo gastable debía dar Payment; incluida en {n}, liquidación {liquidacion(evs)}")
    precio = cotizar_llamada(llamada, p, nonces[p] + 100, h)
    retiro = precio["cobro"]
    exigir(retiro is not None and retiro[0] > 0 and retiro[1] > 0,
           "la 101 conserva admisión y cotiza subsidio parcial")

    p2, seed2 = pagadora
    pagada_101 = firmar(llamada, p2, seed2, nonces[p2] + 100)
    precio = cotizar_llamada(llamada, p2, nonces[p2] + 100, h)
    retiro = precio["cobro"]
    exigir(retiro is not None and retiro[0] > 0 and retiro[1] > 0,
           "la 101 con fondos cotiza subsidio parcial")
    anterior = cotizaciones_100[p2]
    exigir(precio["cupo_restante"] == 0 and retiro[0] == precio["maximo"] == anterior["maximo"],
           f"cupo o máximo de la 101: {anterior} -> {precio}")
    exigir(precio["version_politica"] == anterior["version_politica"] == 1
           and precio["ventana_termina_en"] == anterior["ventana_termina_en"] == 14_400,
           f"la 100 y la 101 deben pertenecer a la primera ventana: {anterior} -> {precio}")
    exigir(cotizar(rpc, pagada_101, h) == precio, "la plantilla de la 101 discrepa de la firma")
    desde = mejor()
    rpc("author_submitExtrinsic", [pagada_101])
    numero, incluido, evs = buscar_inclusiones(rpc, tool, desde, [pagada_101], 120)[pagada_101]
    usuario, pool, bruto = liquidacion(evs)
    exigir((usuario, pool) == (bruto // 10, bruto * 9 // 10), f"liquidación 101 incorrecta: {(usuario, pool, bruto)}")
    exigir(bruto > 0 and usuario <= retiro[0] and pool <= retiro[1],
           "la liquidación excede la cotización inicial")
    padre = rpc("chain_getBlockHash", [numero - 1])
    exigir(cuenta(url, p2, padre)["libre"] - cuenta(url, p2, incluido)["libre"] == usuario, "el saldo no cuadra con el fee")
    exigir(uso(rpc, p2, incluido)[2] == 100, "la 101 pagada no debe consumir otro regalo")

    final = esperar(lambda: comprobar_finalidad(rpc, numero, incluido),
                    "la inclusión de la llamada 101 pagada sigue pendiente de finalidad")
    exigir(cuenta(url, p, final) == antes and uso(rpc, p, final)[2] == 100, "avanzó el estado de la 101 rechazada")
    for altura in range(desde_rechazo, int(rpc("chain_getHeader", [final])["number"], 16) + 1):
        hash_bloque = rpc("chain_getBlockHash", [altura])
        exigir(pobre_101 not in rpc("chain_getBlock", [hash_bloque])["block"]["extrinsics"],
               "la 101 rechazada aparece en bloques finalizados")
    print(json.dumps({"spec": 25, "regalos_por_cuenta": 100, "sin_saldo": "Payment",
                      "con_saldo": {"bloque": numero, "hash_inclusion_finalizada": incluido,
                                    "cotizada": precio, "usuario": usuario, "pool": pool},
                      "finalidad": final}), flush=True)


def main(sin_tope):
    nodo, tool, wasm = (os.environ[k] for k in ("ORIGIN_NODO", "ORIGIN_FIRMADOR", "ORIGIN_WASM"))
    with tempfile.TemporaryDirectory(prefix="origin-l20-") as tmp:
        cuentas = [generar_firmante(tool, tmp, nombre) for nombre in ("sin_gastable", "con_saldo")]
        sin_perfil, _ = generar_firmante(tool, tmp, "sin_perfil")
        g = gen.preset(nodo, "development")
        saldo_minimo_mapeado = gen.DEPOSITO_EXISTENCIAL + gen.OGC + 52 * (gen.OGC // 1000)
        g["balances"]["balances"].extend([[gen.a_ss58(cuentas[0][0]), saldo_minimo_mapeado],
                                          [gen.a_ss58(cuentas[1][0]), 100 * gen.OGC]])
        for pallet_id in (b"og/subsy", b"og/cntrs"):
            account = (b"modl" + pallet_id).ljust(32, b"\0")
            g["balances"]["balances"].append([gen.a_ss58(account), 100 * gen.OGC])
        g["fees"]["initialProfiles"].extend([[gen.a_ss58(p), "EmbeddedArm", "Free"] for p, _ in cuentas])
        g["revive"]["mappedAccounts"] = [gen.a_ss58(p) for p, _ in cuentas] + [gen.a_ss58(ALICE)]
        spec = Path(tmp) / "l20.json"
        spec.write_text(json.dumps(gen.chain_spec(g, Path(wasm).read_bytes(), "Ensayo local L20", "ensayo_l20", "l20", [])))
        log = str(Path(tmp) / "nodo.log")
        p, url = ver.arrancar(nodo, ["--chain", str(spec), "--alice", "--force-authoring", "--base-path", tmp,
                                     "--unsafe-force-node-key-generation"], 9962, 30562, log)
        try:
            probar(url, tool, cuentas, sin_perfil, sin_tope)
        except Exception:
            print(ver.cola(log), flush=True)
            raise
        finally:
            ver.apagar(p)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--sin-tope", action="store_true")
    main(parser.parse_args().sin_tope)
