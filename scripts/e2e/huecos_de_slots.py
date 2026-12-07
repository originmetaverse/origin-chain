#!/usr/bin/env python3
"""Sonda de sólo lectura: los slots de Aura que la cadena PERDIÓ, es decir, los ratos en que el validador
no produjo bloque (un apagón, la máquina sin memoria, el nodo parado).

    ORIGIN_RPC=http://127.0.0.1:9944 python3 scripts/e2e/huecos_de_slots.py [desde] [hasta] \
        [--tolera SLOTS] [--espera ALTURA:SLOTS ...]

No firma ni envía nada: sólo lee cabeceras. Cada bloque lleva en su digest el slot de Aura en que se produjo,
y con un solo validador «slot − altura» es constante mientras no se pierde ninguno. La sonda bisecta esa
diferencia, así que el coste va con el número de huecos y no con el de bloques (73 504 bloques con 10 huecos:
37 cabeceras).

Qué enseña: cada EPISODIO (huecos en bloques seguidos: la firma de una máquina que se arrastra, no la de un
apagón limpio), cuándo empezó y acabó en hora de Bogotá, cuántos slots perdió y cuántos bloques salieron en
medio; y la disponibilidad del tramo (bloques producidos / slots transcurridos).

Veredicto (sale con 1):
  --tolera SLOTS         si algún episodio perdió MÁS de SLOTS slots;
  --espera ALTURA:SLOTS  si tras el bloque ALTURA no hay un hueco de exactamente SLOTS slots. Es el control
                         positivo: un hueco conocido que la sonda tiene que ver. Sin él, un «0 huecos» no
                         distingue una cadena sana de una sonda ciega.
Sin ninguna de las dos banderas sólo informa y sale con 0.

Entradas que declara: el RPC, el tramo [desde, hasta] (por defecto 1 y la cabeza finalizada) y la duración
del slot, que lee del runtime (AuraApi_slot_duration) en vez de suponer 6 s.

Charon, 7-dic-2026. Nació de medir el apagón del 4-dic (11 801 slots tras el #497476) y de encontrar al lado
dos episodios de 20 y 26 minutos, el 29-nov y el 6-dic a las 19:29: una tarea semanal de CI que dejaba la
Pi sin memoria. Control de la casa: --espera 497476:11801.
"""
import argparse
import datetime
import functools
import os
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from upgrade_en_vivo import rpc, finalizado  # noqa: E402

BOGOTA = datetime.timezone(datetime.timedelta(hours=-5))


@functools.lru_cache(maxsize=None)
def slot(n):
    h = rpc("chain_getHeader", [rpc("chain_getBlockHash", [n])["result"]])["result"]
    for registro in h["digest"]["logs"]:
        b = bytes.fromhex(registro[2:])
        # PreRuntime (6) · motor «aura» · longitud compacta (0x20 = 8 bytes) · slot u64 little-endian
        if b[0] == 6 and b[1:5] == b"aura" and b[5] == 0x20:
            return int.from_bytes(b[6:14], "little")
    sys.exit(f"el bloque #{n} no lleva slot de Aura en su digest")


def huecos(lo, hi, salida):
    """Añade a salida (altura, slot, slot_siguiente) por cada bloque de [lo, hi) tras el que se perdieron slots."""
    if slot(lo) - lo == slot(hi) - hi:
        return
    if hi - lo == 1:
        salida.append((lo, slot(lo), slot(hi)))
        return
    medio = (lo + hi) // 2
    huecos(lo, medio, salida)
    huecos(medio, hi, salida)


def main():
    ap = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    ap.add_argument("desde", nargs="?", type=int, default=1)
    ap.add_argument("hasta", nargs="?", type=int)
    ap.add_argument("--tolera", type=int, metavar="SLOTS")
    ap.add_argument("--espera", action="append", default=[], metavar="ALTURA:SLOTS")
    a = ap.parse_args()
    hasta = a.hasta if a.hasta is not None else finalizado()
    if not 1 <= a.desde < hasta:
        sys.exit(f"tramo no válido: #{a.desde}..#{hasta} (el génesis no lleva slot; desde ≥ 1 y menor que hasta)")
    ms = int.from_bytes(bytes.fromhex(rpc("state_call", ["AuraApi_slot_duration", "0x"])["result"][2:]), "little")

    def hora(s):
        return datetime.datetime.fromtimestamp(s * ms / 1000, BOGOTA).strftime("%d-%b %H:%M:%S")

    lista = []
    huecos(a.desde, hasta, lista)
    bloques, slots = hasta - a.desde, slot(hasta) - slot(a.desde)
    perdidos = sum(s1 - s0 - 1 for _, s0, s1 in lista)
    if slots - bloques != perdidos:
        sys.exit(f"la cuenta no cuadra: {slots} slots − {bloques} bloques ≠ {perdidos} perdidos (¿más de un autor por slot?)")
    print(f"tramo #{a.desde}..#{hasta} · {hora(slot(a.desde))} → {hora(slot(hasta))} (Bogotá) · slot de {ms} ms")
    print(f"  {bloques} bloques en {slots} slots · {perdidos} perdidos en {len(lista)} hueco{'' if len(lista) == 1 else 's'} · "
          f"disponibilidad {100 * bloques / slots:.3f} % · {slot.cache_info().currsize} cabeceras leídas")

    episodios = []                      # huecos en bloques seguidos = un mismo episodio
    for n, s0, s1 in lista:
        if episodios and episodios[-1][-1][0] == n - 1:
            episodios[-1].append((n, s0, s1))
        else:
            episodios.append([(n, s0, s1)])
    fallos = []
    for e in episodios:
        p = sum(s1 - s0 - 1 for _, s0, s1 in e)
        forma = "un hueco" if len(e) == 1 else f"{len(e)} huecos seguidos, {len(e) - 1} bloques en medio"
        print(f"  tras #{e[0][0]} · {hora(e[0][1])} → {hora(e[-1][2])} · {p} slots ({p * ms / 60000:.1f} min) · {forma}")
        if a.tolera is not None and p > a.tolera:
            fallos.append(f"el episodio tras #{e[0][0]} perdió {p} slots, más de los {a.tolera} tolerados")
    for esperado in a.espera:
        altura, cuantos = (int(x) for x in esperado.split(":"))
        visto = [s1 - s0 - 1 for n, s0, s1 in lista if n == altura]
        if visto != [cuantos]:
            fallos.append(f"control: esperaba {cuantos} slots perdidos tras #{altura} y veo {visto[0] if visto else 'ninguno'}")
        else:
            print(f"  control: el hueco de {cuantos} slots tras #{altura} está")
    for f in fallos:
        print(f"ROJO: {f}")
    if fallos:
        sys.exit(1)
    print("VERDE" if a.tolera is not None or a.espera else "sólo informe: sin --tolera ni --espera no hay veredicto")


if __name__ == "__main__":
    main()
