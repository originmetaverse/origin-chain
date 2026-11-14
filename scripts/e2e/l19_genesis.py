#!/usr/bin/env python3
"""L-19 en nodos locales propios: génesis construida y transferencia firmada como un wallet.

ORIGIN_NODO=... ORIGIN_FIRMADOR=... ORIGIN_WASM=... python3 scripts/e2e/l19_genesis.py
El mismo comando con --sin-prefinanciar debe fallar en TotalIssuance: retira sólo la entrada
inicial de revive y devuelve su ED a FNDT, conservando la suma de la lista. El WASM real
construye ese contrafactual; no se cuenta el rechazo del generador como prueba de emisión.
No recibe una URL RPC: sólo opera los nodos que arranca y apaga por PID. El firmante se
genera en un fichero temporal 0600 y se elimina junto al ensayo, sin imprimir su semilla.
TMPDIR permite ubicar los nodos y sus bases en el disco externo.
"""
import argparse
import copy
import hashlib
import json
import os
from pathlib import Path
import re
import subprocess
import tempfile
import time

import l18_emision as l18
import generar_chain_spec as gen
import verificar_chain_spec as ver


def exigir(condicion, mensaje):
    if not condicion:
        raise AssertionError(mensaje)


def sin_prefinanciar(mainnet):
    salida = copy.deepcopy(mainnet)
    entradas = salida["balances"]["balances"]
    revive = next(x for x in entradas if gen.a_bytes(x[0]) == gen.REVIVE)
    fndt = next(x for x in entradas if gen.a_bytes(x[0]) == gen.FNDT)
    ed = int(revive[1])
    exigir(ed == gen.DEPOSITO_EXISTENCIAL, "la precondición es un preset con revive=ED")
    fndt[1] = int(fndt[1]) + ed
    entradas.remove(revive)
    exigir(sum(int(v) for _, v in entradas) == gen.TOTAL, "el contrafactual conserva la lista de 1B")
    return salida


def u128(url, pallet, item, h):
    clave = "0x" + ver.twox128(pallet) + ver.twox128(item)
    valor = ver.rpc(url, "state_getStorage", [clave, h])
    exigir(valor is not None, f"falta {pallet}.{item} en {h}")
    return int.from_bytes(bytes.fromhex(valor[2:]), "little")


def cuenta(url, publica, h):
    clave = l18.clave_cuenta(publica.hex())
    valor = ver.rpc(url, "state_getStorage", [clave, h])
    exigir(valor is not None, f"falta cuenta pública {publica.hex()}")
    datos = bytes.fromhex(valor[2:])
    return {"nonce": int.from_bytes(datos[:4], "little"),
            "libre": int.from_bytes(datos[16:32], "little")}


def esperar(predicado, mensaje, segundos=150):
    limite = time.monotonic() + segundos
    while time.monotonic() < limite:
        resultado = predicado()
        if resultado:
            return resultado
        time.sleep(1)
    raise AssertionError(mensaje)


def eventos_del_extrinsic(eventos, indice):
    fase = f"Phase::ApplyExtrinsic({indice})"
    return [e for e in eventos.splitlines() if e.partition(" · ")[0] == fase]


def probar_mainnet(nodo, wasm, mainnet, tmp, contrafactual):
    configuracion = sin_prefinanciar(mainnet) if contrafactual else mainnet
    spec = Path(tmp) / "mainnet.json"
    spec.write_text(json.dumps(gen.chain_spec(configuracion, wasm, "Ensayo L19 mainnet", "ensayo_l19", "l19", [])))
    proceso, url = ver.arrancar(nodo, ["--chain", str(spec), "--tmp"], 9959, 30559, str(Path(tmp) / "mainnet.log"))
    try:
        h = ver.rpc(url, "chain_getBlockHash", [0])
        emision = u128(url, "Balances", "TotalIssuance", h)
        print(json.dumps({"fase": "mainnet_construida", "contrafactual": contrafactual,
                          "hash": h, "emision": emision, "esperada": gen.TOTAL}), flush=True)
        exigir(emision == gen.TOTAL, f"L-19: emisión construida {emision} != {gen.TOTAL}; diferencia {emision - gen.TOTAL}")
        exigir(cuenta(url, gen.REVIVE, h)["libre"] == gen.DEPOSITO_EXISTENCIAL, "revive no nace con ED")
        esperado = {gen.a_bytes(a): int(v) for a, v in mainnet["balances"]["balances"]}
        exigir(cuenta(url, gen.FNDT, h)["libre"] == esperado[gen.FNDT], "float FNDT construido distinto")
        return {"hash": h, "emision": emision, "revive": gen.DEPOSITO_EXISTENCIAL, "fndt": esperado[gen.FNDT]}
    finally:
        ver.apagar(proceso)


def transferencia(url, firmador, semilla, publica, destino):
    h0 = ver.rpc(url, "chain_getBlockHash", [0])
    version = ver.rpc(url, "state_getRuntimeVersion")
    exigir(version["specVersion"] == 24, f"se esperaba spec24, recibida {version['specVersion']}")
    nonce = ver.rpc(url, "system_accountNextIndex", [gen.a_ss58(publica)])
    monto = gen.OGC
    xt = subprocess.run([firmador, "firmar", f"transferir:0x{destino.hex()}:{monto}",
                         str(nonce), h0, str(version["specVersion"]), str(version["transactionVersion"])],
                        env=dict(os.environ, ORIGIN_FIRMANTE_FICHERO=str(semilla)),
                        capture_output=True, text=True, check=True).stdout.strip()
    exigir(xt.startswith("0x"), "el firmador no devolvió un extrinsic hexadecimal")
    inicio = int(ver.rpc(url, "chain_getHeader")["number"], 16)
    hash_xt = ver.rpc(url, "author_submitExtrinsic", [xt])
    observado = inicio

    def incluido():
        nonlocal observado
        mejor = int(ver.rpc(url, "chain_getHeader")["number"], 16)
        for n in range(observado + 1, mejor + 1):
            h = ver.rpc(url, "chain_getBlockHash", [n])
            extrinsics = ver.rpc(url, "chain_getBlock", [h])["block"]["extrinsics"]
            if xt in extrinsics:
                return n, h, extrinsics.index(xt)
        observado = mejor
        return None

    n, h, indice = esperar(incluido, "el extrinsic firmado no apareció en bloques")
    anterior = ver.rpc(url, "chain_getBlockHash", [n - 1])
    clave_eventos = "0x" + ver.twox128("System") + ver.twox128("Events")
    eventos_hex = ver.rpc(url, "state_getStorage", [clave_eventos, h])
    exigir(eventos_hex is not None, "el bloque no tiene eventos")
    eventos = subprocess.run([firmador, "eventos", eventos_hex], capture_output=True, text=True, check=True).stdout
    print(json.dumps({"fase": "eventos_transferencia", "bloque": n, "hash": h,
                      "indice": indice, "eventos": eventos.splitlines()}), flush=True)
    propios = eventos_del_extrinsic(eventos, indice)
    exigir(any("ExtrinsicSuccess" in e for e in propios), "la transferencia no terminó con éxito")
    settlement = next((e for e in propios if "TransactionFeeSettled" in e), "")
    fracciones = re.search(r"user_paid: (\d+), pool_covered: (\d+)", settlement)
    exigir(fracciones is not None, "falta la liquidación de fees del extrinsic exacto")
    usuario, pool = map(int, fracciones.groups())
    antes, despues = cuenta(url, publica, anterior), cuenta(url, publica, h)
    receptor_antes, receptor_despues = cuenta(url, destino, anterior), cuenta(url, destino, h)
    emision_antes = u128(url, "Balances", "TotalIssuance", anterior)
    emision_despues = u128(url, "Balances", "TotalIssuance", h)
    muestra = {"firmante": publica.hex(), "receptor": destino.hex(),
               "firmante_antes": antes, "firmante_despues": despues,
               "receptor_antes": receptor_antes, "receptor_despues": receptor_despues,
               "emision_antes": emision_antes, "emision_despues": emision_despues,
               "liquidacion": settlement}
    print(json.dumps({"fase": "transferencia_wallet", "bloque": n, "hash": h, **muestra}), flush=True)
    exigir(despues["nonce"] == nonce + 1, "nonce final incorrecto")
    exigir(receptor_despues["libre"] - receptor_antes["libre"] == monto, "el receptor no recibió 1 OGC exacto")
    exigir(antes["libre"] - despues["libre"] == monto + usuario, "el saldo del firmante no cuadra con monto y fee")
    exigir(usuario > 0, "el firmante Desktop debe pagar su fee")
    exigir(emision_antes - emision_despues == usuario + pool,
           "la emisión sólo puede disminuir por las fees liquidadas")
    esperar(lambda: int(ver.rpc(url, "chain_getHeader", [ver.rpc(url, "chain_getFinalizedHead")])["number"], 16) > n,
            "la finalidad no pasó la transferencia")
    return {"bloque": n, "hash": h, "extrinsic_hash": hash_xt, "indice": indice,
            "spec": version["specVersion"], "nonce_antes": nonce, "nonce_despues": despues["nonce"],
            "monto": monto, "usuario": usuario, "pool": pool, "mediciones": muestra}


def ensayo(contrafactual=False):
    nodo, firmador, ruta_wasm = (os.environ[k] for k in ("ORIGIN_NODO", "ORIGIN_FIRMADOR", "ORIGIN_WASM"))
    wasm = Path(ruta_wasm).read_bytes()
    mainnet = gen.preset(nodo, "mainnet_genesis")
    with tempfile.TemporaryDirectory(prefix="origin-l19-") as tmp:
        referencia = probar_mainnet(nodo, wasm, mainnet, tmp, contrafactual)
        semilla = Path(tmp) / "firmante"
        salida = subprocess.run([firmador, "generar_cuenta", str(semilla)], capture_output=True, text=True, check=True).stdout
        publica = bytes.fromhex(next(l.split()[-1][2:] for l in salida.splitlines() if l.startswith("sr25519 publica")))
        keystore = str(Path(tmp) / "keystore")
        juegos = l18.llaves_de_sesion(nodo, keystore, tmp)
        aura, grandpa = juegos[0]
        autor, reserva, grifo = (juegos[i][0] for i in (1, 2, 3))
        genesis = gen.transformar(mainnet, gen.jueces_de(nodo, firmador), publica, reserva, grifo,
                                  [(autor, aura, grandpa)])
        spec, raw = Path(tmp) / "testnet.json", Path(tmp) / "testnet-raw.json"
        spec.write_text(json.dumps(gen.chain_spec(genesis, wasm, "Ensayo local L19", "ensayo_l19_testnet", "l19", [])))
        ver.verificar(nodo, firmador, ruta_wasm, str(spec), str(raw), esperado=genesis)
        proceso, url = ver.arrancar(nodo, ["--chain", str(raw), "--validator", "--force-authoring",
                                            "--base-path", str(Path(tmp) / "base"), "--keystore-path", keystore,
                                            "--unsafe-force-node-key-generation"],
                                    9958, 30558, str(Path(tmp) / "validador.log"))
        try:
            h0 = ver.rpc(url, "chain_getBlockHash", [0])
            exigir(u128(url, "Balances", "TotalIssuance", h0) == gen.TOTAL, "testnet no nace con 1B")
            exigir(cuenta(url, gen.REVIVE, h0)["libre"] == gen.DEPOSITO_EXISTENCIAL, "revive no conserva ED")
            pago = transferencia(url, firmador, semilla, publica, grifo)
            resultado = {"mainnet": referencia, "testnet_hash": h0, "wallet": pago,
                         "wasm_sha256": hashlib.sha256(wasm).hexdigest()}
            print(json.dumps(resultado, ensure_ascii=False, indent=2), flush=True)
            return resultado
        finally:
            ver.apagar(proceso)


if __name__ == "__main__":
    args = argparse.ArgumentParser(description=__doc__)
    args.add_argument("--sin-prefinanciar", action="store_true")
    ensayo(args.parse_args().sin_prefinanciar)
