#!/usr/bin/env python3
"""Sonda de sólo lectura de L-20 en una red viva o en un ensayo: lo que deja el upgrade a la spec 25.

    ORIGIN_RPC=http://127.0.0.1:9944 python3 scripts/e2e/sonda_l20.py

No firma ni envía nada. Sale con 1 si algo no es lo que deja el upgrade:
  1. la cabeza corre la spec 25 o posterior, y se localiza el PRIMER bloque que la corre;
  2. Fees.FreeSubsidyPolicy existe y es la política inicial: versión 1, cupo 100, ventana 14 400 bloques,
     y ancla = el primer bloque que EJECUTA la spec 25, el siguiente al del set_code (el gancho
     on_runtime_upgrade corre en él con el número del padre a la vista: install_initial_policy(n + 1));
  3. la versión de almacenamiento de Fees es 2;
  4. el runtime anuncia la API EffectiveFeesApi (la cotización que usa la Wallet).
Contra una red que aún no ha subido (spec 24) tiene que salir en ROJO: es su contrafactual.

Charon, 1-dic-2026. El E2E de Pistis (l20_cupo.py) arranca una génesis nueva con la spec 25, así que no pasa
por el gancho de migración; la prueba nativa l20_policy_upgrade_and_immediate_root_reset sí lo simula. Esta
sonda lo mira en un nodo real, tras un set_code, por el canal del consumidor.
"""
import hashlib
import os
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from upgrade_en_vivo import rpc, best  # noqa: E402
from rv17_tesoro import twox128  # noqa: E402

POLITICA = "0x" + twox128("Fees") + twox128("FreeSubsidyPolicy")
VERSION_FEES = "0x" + twox128("Fees") + twox128(":__STORAGE_VERSION__:")
API = "0x" + hashlib.blake2b(b"EffectiveFeesApi", digest_size=8).hexdigest()
fallos = []


def exigir(cond, texto):
    print(("  ✅ " if cond else "  ❌ ") + texto)
    if not cond:
        fallos.append(texto)


def spec_en(n):
    h = rpc("chain_getBlockHash", [n])["result"]
    return rpc("state_getRuntimeVersion", [h])["result"]["specVersion"], h


cabeza = best()
spec, hash_cabeza = spec_en(cabeza)
print(f"cabeza #{cabeza} · spec {spec}")
exigir(spec >= 25, f"la cabeza corre la spec 25 o posterior (corre la {spec})")

primero = None
if spec >= 25:
    # Búsqueda binaria del primer bloque con spec >= 25 (las specs sólo suben).
    lo, hi = 0, cabeza
    while lo < hi:
        mid = (lo + hi) // 2
        if spec_en(mid)[0] >= 25:
            hi = mid
        else:
            lo = mid + 1
    # El estado del bloque del set_code (N) ya trae el código nuevo y «dice» 25, pero ese bloque lo ejecutó el
    # runtime viejo: el primero que ejecuta la spec 25, y en el que corre on_runtime_upgrade, es N + 1.
    # (En vivo, el 1-dic: #450410 trajo CodeUpdated y cobró el peso viejo; la 24 corrió desde #450411.)
    primero = lo + 1
    print(f"set_code en #{lo}; primer bloque que ejecuta la spec 25: #{primero}")

crudo = rpc("state_getStorage", [POLITICA, hash_cabeza])["result"]
if crudo is None:
    exigir(False, "Fees.FreeSubsidyPolicy existe")
else:
    b = bytes.fromhex(crudo[2:])
    exigir(len(b) == 16, f"la política ocupa 16 bytes (4 × u32): {len(b)}")
    version, cupo, ventana, ancla = (int.from_bytes(b[i:i + 4], "little") for i in range(0, 16, 4))
    print(f"  política: versión {version} · cupo {cupo} · ventana {ventana} · ancla #{ancla}")
    exigir((version, cupo, ventana) == (1, 100, 14_400), "es la política inicial (1, 100, 14 400)")
    exigir(primero is not None and ancla == primero, f"el ancla es el primer bloque de la spec 25 (#{primero})")

v = rpc("state_getStorage", [VERSION_FEES, hash_cabeza])["result"]
version_fees = int.from_bytes(bytes.fromhex(v[2:]), "little") if v else 0
exigir(version_fees == 2, f"la versión de almacenamiento de Fees es 2 (es {version_fees})")

apis = rpc("state_getRuntimeVersion", [hash_cabeza])["result"]["apis"]
exigir(any(a[0] == API for a in apis), "el runtime anuncia EffectiveFeesApi")

print("✅ L-20 tras el upgrade: todo en su sitio" if not fallos else f"❌ {len(fallos)} fallo(s)")
sys.exit(1 if fallos else 0)
