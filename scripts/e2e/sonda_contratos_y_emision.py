#!/usr/bin/env python3
"""Sonda de sólo lectura de las compuertas L-17 y L-18 contra una red viva. No firma ni envía nada.

    ORIGIN_RPC=http://127.0.0.1:9944 python3 scripts/e2e/sonda_contratos_y_emision.py

Contra la testnet de la casa, su RPC sólo escucha en la rp1. Se llega por un túnel EN EL MISMO PUERTO:
`ssh -N -L 9944:127.0.0.1:9944 rp1 & TUN=$!`. Con otro puerto local, el nodo responde 403, porque
filtra la cabecera Host. Al terminar, `kill $TUN`: por su PID guardado, nunca con pkill.

Qué mide:
  L-17  los contratos de pallet-revive que hay en la red: códigos (PristineCode, CodeInfoOf),
        contratos (AccountInfoOf) y cuentas mapeadas (OriginalAccount);
  L-18  la emisión: si la cuenta del pool Ecosystem (og/ecosy) existe, TotalEmitted,
        DepletionAnnounced y EmissionPaused, y si algún saldo cambió entre dos alturas
        (por defecto, la cabeza y 200 bloques antes; un nodo con poda no guarda más).
Control positivo: System.Account tiene que devolver al menos una cuenta. Si da 0, el instrumento está
mal y la sonda sale con código 1 antes de concluir nada.
"""
import os, sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from upgrade_en_vivo import rpc, best  # noqa: E402
from rv17_tesoro import twox128  # noqa: E402

DISTANCIA = int(os.environ.get("ORIGIN_DISTANCIA", "200"))


def prefijo(pallet, item):
    return "0x" + twox128(pallet) + twox128(item)


def claves(pallet, item, h=None):
    """Todas las claves de un mapa, paginando de 1000 en 1000."""
    pre, out, desde = prefijo(pallet, item), [], None
    while True:
        p = [pre, 1000] + ([desde] if desde else [None]) + ([h] if h else [])
        lote = rpc("state_getKeysPaged", p)["result"]
        out += lote
        if len(lote) < 1000:
            return out
        desde = lote[-1]


def valor(pallet, item, h=None):
    return rpc("state_getStorage", [prefijo(pallet, item)] + ([h] if h else []))["result"]


def cuenta_de(clave):
    """System.Account usa Blake2_128Concat: la AccountId son los 32 bytes del final."""
    return clave[-64:]


def nombre(cuenta_hex):
    b = bytes.fromhex(cuenta_hex).rstrip(b"\0")
    return b.decode("latin1") if b.startswith(b"modl") else cuenta_hex[:16] + "…"


def libres(h):
    out = {}
    for k in claves("System", "Account", h):
        v = rpc("state_getStorage", [k, h])["result"]
        b = bytes.fromhex(v[2:]) if v else b""
        out[cuenta_de(k)] = int.from_bytes(b[16:32], "little") if b else None
    return out


def main():
    cabeza = best()
    h_ahora = rpc("chain_getBlockHash", [cabeza])["result"]
    # Una cadena recién nacida (un ensayo local) tiene menos bloques que DISTANCIA: se mira desde el 1.
    atras = max(1, cabeza - DISTANCIA)
    h_antes = rpc("chain_getBlockHash", [atras])["result"]
    print(f"red {rpc('system_chain')['result']} · spec {rpc('state_getRuntimeVersion')['result']['specVersion']}"
          f" · cabeza #{cabeza}")

    cuentas = claves("System", "Account", h_ahora)
    if not cuentas:
        print("CONTROL FALLIDO: System.Account no devuelve cuentas; el instrumento está mal")
        sys.exit(1)
    print(f"control: System.Account = {len(cuentas)} cuentas: "
          + ", ".join(nombre(cuenta_de(k)) for k in cuentas))

    print("\nL-17 · contratos (pallet-revive)")
    for item in ("PristineCode", "CodeInfoOf", "AccountInfoOf", "OriginalAccount"):
        print(f"  Revive.{item}: {len(claves('Revive', item, h_ahora))}")

    print("\nL-18 · emisión")
    ecosy = "modlog/ecosy".encode().hex().ljust(64, "0")
    print(f"  la cuenta del pool og/ecosy existe: {'sí' if any(cuenta_de(k) == ecosy for k in cuentas) else 'NO'}")
    total = valor("Emission", "TotalEmitted", h_ahora)
    print(f"  TotalEmitted: {int.from_bytes(bytes.fromhex(total[2:]), 'little') / 1e18 if total else 0} OGC")
    print(f"  DepletionAnnounced: {valor('Emission', 'DepletionAnnounced', h_ahora) == '0x01'}")
    print(f"  EmissionPaused: {valor('Emission', 'EmissionPaused', h_ahora) == '0x01'}")
    a, b = libres(h_antes), libres(h_ahora)
    cambios = [c for c in b if a.get(c) != b[c]]
    print(f"  saldos libres que cambiaron entre #{atras} y #{cabeza}: {len(cambios)}")
    for c in cambios:
        print(f"    {nombre(c)}: {a.get(c)} → {b[c]}")


if __name__ == "__main__":
    main()
