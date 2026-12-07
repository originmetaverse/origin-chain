#!/usr/bin/env python3
"""Prueba de prueba_de_estado.py con vectores grabados de la testnet de la casa (bloque finalizado del
7-dic-2026, spec 25). Sin red.

    python3 scripts/e2e/test_prueba_de_estado.py

VERDE: una cuenta (80 bytes), System.Number (4 bytes, y tiene que ser la altura de la cabecera) y una clave
que no existe (la prueba demuestra la ausencia). ROJO, uno por uno: cada nodo de cada prueba con un bit
cambiado, cada prueba sin uno de sus nodos, la raíz de otro sitio, y la cabecera con la raíz de estado, la
altura o un registro del digest cambiados. Un verificador que no mirase los hashes pasaría los verdes: los
rojos son los que dicen que mira.
"""
import json
import os
import sys

AQUI = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, AQUI)
import prueba_de_estado as pe  # noqa: E402

hx = lambda x: bytes.fromhex(x[2:])
fallos = 0


def caso(bien, texto):
    global fallos
    fallos += not bien
    print(("bien  " if bien else "MAL   ") + texto)


def rechaza(fn):
    try:
        fn()
    except pe.Falta:
        return True
    return False


def main():
    v = json.load(open(os.path.join(AQUI, "vectores/prueba_de_estado.json")))
    cab, bloque = v["cabecera"], hx(v["bloque"])
    raiz = pe.raiz_de_estado(cab, bloque)
    caso(raiz == hx(cab["stateRoot"]), f"la cabecera del bloque #{int(cab['number'], 16)} da su hash")

    for nombre, c in v["casos"].items():
        clave, prueba = hx(c["clave"]), [hx(x) for x in c["prueba"]]
        esperado = hx(c["valor"]) if c["valor"] else None
        caso(pe.lee(raiz, prueba, clave) == esperado,
             f"{nombre}: {'ausente, probado' if esperado is None else str(len(esperado)) + ' bytes'} con {len(prueba)} nodos")
        for k, nodo in enumerate(prueba):
            mal = bytearray(nodo)
            mal[len(nodo) // 2] ^= 1
            caso(rechaza(lambda: pe.lee(raiz, prueba[:k] + [bytes(mal)] + prueba[k + 1:], clave)),
                 f"{nombre}: un bit cambiado en el nodo {k + 1} ({len(nodo)} bytes) se rechaza")
            caso(rechaza(lambda: pe.lee(raiz, prueba[:k] + prueba[k + 1:], clave)),
                 f"{nombre}: sin el nodo {k + 1} se rechaza")
        caso(rechaza(lambda: pe.lee(pe.blake(raiz), prueba, clave)), f"{nombre}: contra otra raíz se rechaza")

    numero = hx(v["casos"]["numero"]["valor"])
    caso(int.from_bytes(numero, "little") == int(cab["number"], 16), "System.Number probado = la altura de la cabecera")
    cuenta = v["casos"]["cuenta"]
    otra = bytearray(hx(cuenta["clave"]))
    otra[-1] ^= 1
    try:
        r = pe.lee(raiz, [hx(x) for x in cuenta["prueba"]], bytes(otra))
    except pe.Falta:
        r = None
    caso(r != hx(cuenta["valor"]), "la prueba de una cuenta no da su valor para la clave de otra")

    for campo, cambia in (("stateRoot", lambda x: x[:-1] + ("0" if x[-1] != "0" else "1")),
                          ("number", lambda x: hex(int(x, 16) + 1)),
                          ("parentHash", lambda x: x[:-1] + ("0" if x[-1] != "0" else "1"))):
        falsa = dict(cab, **{campo: cambia(cab[campo])})
        caso(rechaza(lambda: pe.raiz_de_estado(falsa, bloque)), f"la cabecera con {campo} cambiado se rechaza")
    logs = cab["digest"]["logs"]
    falsa = dict(cab, digest={"logs": [logs[0][:-1] + ("0" if logs[0][-1] != "0" else "1")] + logs[1:]})
    caso(rechaza(lambda: pe.raiz_de_estado(falsa, bloque)), "la cabecera con un registro del digest cambiado se rechaza")

    if fallos:
        sys.exit(f"{fallos} caso(s) mal")
    print("todo bien")


if __name__ == "__main__":
    main()
