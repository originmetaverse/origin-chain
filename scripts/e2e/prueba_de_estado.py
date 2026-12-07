#!/usr/bin/env python3
"""Lee un valor del estado de la cadena SIN fiarse del nodo que lo sirve: verifica la cabecera y la prueba de
Merkle con un verificador escrito aparte, en Python y sin librerías de Substrate.

    ORIGIN_RPC=http://127.0.0.1:9944 python3 scripts/e2e/prueba_de_estado.py <clave> [--bloque 0x…] [--sha256 …]

<clave> es la clave de almacenamiento en hex, o «:code». Sólo lee.

Qué comprueba, en este orden:
  1. la cabecera del bloque, recodificada (SCALE) y pasada por BLAKE2b-256, da el hash del bloque: eso fija
     su raíz de estado;
  2. la prueba (`state_getReadProof`) lleva de esa raíz a la clave, nodo a nodo, cada uno encontrado por el
     hash que lo referencia. Un nodo alterado deja de encontrarse;
  3. con --sha256, que el valor es el esperado (p. ej. el del WASM reproducible para «:code»).
Si la prueba demuestra que la clave NO existe, lo dice («ausente, probado») y sale con 0, salvo con --sha256.

De quién se fía: del HASH DEL BLOQUE. Con --bloque lo pones tú (de otro nodo, de un punto de control, o el del
génesis, que es fijo); sin él se usa la cabeza finalizada que dice el propio nodo, y la sonda lo avisa.

Límite medido (7-dic-2026): un nodo con poda, como la rp1, sólo guarda el estado de los últimos 256 bloques.
La cabecera del génesis la tiene siempre; su estado, no («State already discarded»). Una prueba contra el
génesis hay que pedírsela a un nodo de archivo, o llevarla guardada: el génesis no cambia, así que su prueba
tampoco.

Formato de los nodos (sp-trie, NodeCodec con el esquema V1): un byte de cabecera dice el tipo y cuántos nibbles
lleva la clave parcial; las ramas llevan un mapa de 16 bits y sus hijos, cada uno un hash de 32 bytes o el
nodo entero si mide menos; con la versión de estado 1, un valor de más de 32 bytes no va en la hoja sino su
hash, y el valor viaja como un nodo más de la prueba.

Charon, 7-dic-2026. Nació del ensayo de L-21 (anclar una llave poscuántica en el génesis): «un cliente que
sólo conoce el hash del génesis» tiene que poder leer esa llave sin creerse a nadie. Prueba: test_prueba_de_estado.py.
"""
import argparse
import hashlib
import os
import sys


class Falta(Exception):
    """A la prueba le falta un nodo, o alguno no casa con el hash que lo referencia."""


def blake(b):
    return hashlib.blake2b(b, digest_size=32).digest()


def compacto(n):
    if n < 1 << 6:
        return bytes([n << 2])
    if n < 1 << 14:
        return ((n << 2) | 1).to_bytes(2, "little")
    if n < 1 << 30:
        return ((n << 2) | 2).to_bytes(4, "little")
    raise ValueError("compacto demasiado grande para este verificador")


def lee_compacto(b, i):
    modo = b[i] & 3
    if modo == 0:
        return b[i] >> 2, i + 1
    if modo == 1:
        return int.from_bytes(b[i:i + 2], "little") >> 2, i + 2
    if modo == 2:
        return int.from_bytes(b[i:i + 4], "little") >> 2, i + 4
    raise Falta("longitud compacta de modo grande: no cabe en un nodo")


def raiz_de_estado(cabecera, hash_esperado):
    """`cabecera` es lo que devuelve chain_getHeader; `hash_esperado`, 32 bytes. Devuelve la raíz de estado."""
    h = lambda x: bytes.fromhex(x[2:])
    logs = [h(x) for x in cabecera["digest"]["logs"]]
    cod = (h(cabecera["parentHash"]) + compacto(int(cabecera["number"], 16)) + h(cabecera["stateRoot"])
           + h(cabecera["extrinsicsRoot"]) + compacto(len(logs)) + b"".join(logs))
    if blake(cod) != hash_esperado:
        raise Falta("la cabecera no es la del hash esperado")
    return h(cabecera["stateRoot"])


def _nodo(b):
    c, i = b[0], 1
    if c == 0:
        return {"tipo": "vacio"}
    if c >> 6 == 0b01:
        tipo, bits = "hoja", 2
    elif c >> 6 == 0b10:
        tipo, bits = "rama", 2
    elif c >> 6 == 0b11:
        tipo, bits = "rama_valor", 2
    elif c >> 5 == 0b001:
        tipo, bits = "hoja_hash", 3
    elif c >> 4 == 0b0001:
        tipo, bits = "rama_hash", 4
    else:
        raise Falta(f"cabecera de nodo desconocida: {c:#04x}")
    tope = 0xFF >> bits
    n = c & tope
    if n == tope:                                   # la cuenta de nibbles sigue en los bytes siguientes
        n -= 1
        while True:
            x = b[i]
            i += 1
            if x < 255:
                n += x + 1
                break
            n += 255
    crudo = b[i:i + (n + 1) // 2]
    i += (n + 1) // 2
    parcial = [q for x in crudo for q in (x >> 4, x & 15)]
    if n % 2:
        if parcial[0] != 0:
            raise Falta("el relleno de una clave parcial impar no es cero")
        parcial = parcial[1:]
    d = {"tipo": tipo, "parcial": parcial, "valor": None, "hash_valor": None, "hijos": [None] * 16}
    if tipo.startswith("rama"):
        mapa = int.from_bytes(b[i:i + 2], "little")
        i += 2
    if tipo in ("hoja", "rama_valor"):
        largo, i = lee_compacto(b, i)
        d["valor"] = b[i:i + largo]
        i += largo
    elif tipo in ("hoja_hash", "rama_hash"):
        d["hash_valor"] = b[i:i + 32]
        i += 32
    if tipo.startswith("rama"):
        for k in range(16):
            if mapa >> k & 1:
                largo, i = lee_compacto(b, i)
                d["hijos"][k] = b[i:i + largo]
                i += largo
    if i != len(b):
        raise Falta("sobran o faltan bytes en un nodo")
    return d


def lee(raiz, prueba, clave):
    """El valor de `clave` bajo `raiz`, o None si la prueba DEMUESTRA que no existe. Lanza Falta si no alcanza."""
    nodos = {blake(n): n for n in prueba}

    def por_hash(x, que):
        if x not in nodos:
            raise Falta(f"a la prueba le falta {que} (o está alterado: nadie casa con el hash {x.hex()[:16]}…)")
        return nodos[x]

    def valor(d):
        return por_hash(d["hash_valor"], "el valor") if d["hash_valor"] is not None else d["valor"]

    camino = [q for x in clave for q in (x >> 4, x & 15)]
    nodo = por_hash(raiz, "el nodo raíz")
    while True:
        try:
            d = _nodo(nodo)
        except IndexError:
            raise Falta("un nodo de la prueba está truncado") from None
        if d["tipo"] == "vacio":
            return None
        p = d["parcial"]
        if camino[:len(p)] != p:
            return None                              # el camino se separa: la clave no está, y está probado
        camino = camino[len(p):]
        if d["tipo"].startswith("hoja"):
            return valor(d) if not camino else None
        if not camino:
            return valor(d)
        hijo, camino = d["hijos"][camino[0]], camino[1:]
        if hijo is None:
            return None
        nodo = por_hash(hijo, "un nodo intermedio") if len(hijo) == 32 else hijo


def main():
    sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
    from upgrade_en_vivo import rpc

    ap = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    ap.add_argument("clave", help="clave de almacenamiento en hex, o «:code»")
    ap.add_argument("--bloque", help="hash del bloque del que te fías; por defecto, la cabeza finalizada del nodo")
    ap.add_argument("--sha256", help="sha256 esperado del valor")
    a = ap.parse_args()
    clave = b":code" if a.clave == ":code" else bytes.fromhex(a.clave[2:] if a.clave.startswith("0x") else a.clave)

    def r(metodo, params=None):
        d = rpc(metodo, params)
        if "error" in d:
            sys.exit(f"ROJO: {metodo}: {d['error']}")
        return d["result"]

    bloque = a.bloque or r("chain_getFinalizedHead")
    if not a.bloque:
        print("AVISO: sin --bloque, el hash del bloque lo da el mismo nodo: se comprueba que no se contradice, no quién es")
    cab = r("chain_getHeader", [bloque])
    try:
        raiz = raiz_de_estado(cab, bytes.fromhex(bloque[2:]))
        prueba = [bytes.fromhex(x[2:]) for x in r("state_getReadProof", [["0x" + clave.hex()], bloque])["proof"]]
        v = lee(raiz, prueba, clave)
    except Falta as e:
        sys.exit(f"ROJO: {e}")
    print(f"bloque #{int(cab['number'], 16)} {bloque} · su cabecera da su hash · raíz de estado 0x{raiz.hex()}")
    print(f"prueba: {len(prueba)} nodos, {sum(map(len, prueba))} bytes")
    if v is None:
        print("valor: ausente, probado")
        sys.exit("ROJO: se esperaba un valor" if a.sha256 else 0)
    huella = hashlib.sha256(v).hexdigest()
    print(f"valor: {len(v)} bytes · sha256 {huella}" + (f" · 0x{v.hex()}" if len(v) <= 80 else ""))
    if a.sha256 and a.sha256.lower() != huella:
        sys.exit(f"ROJO: el sha256 esperado era {a.sha256}")
    print("VERDE")


if __name__ == "__main__":
    main()
