#!/usr/bin/env python3
"""El chain spec de la testnet PÚBLICA de Origin Chain (L-18): la génesis de mainnet, con las llaves de verdad.

    python3 scripts/testnet/generar_chain_spec.py \\
        --nodo target/release/origin-chain-node \\
        --firmador target/release/examples/firmar_como_wallet \\
        --wasm <runtime.compact.compressed.wasm> \\
        --sudo <ss58|0xhex> --reserva <ss58|0xhex> --grifo <ss58|0xhex> \\
        --validador <cuenta>,<aura>,<grandpa> [--validador ...] \\
        --bootnode /dns/<host>/tcp/30333/p2p/12D3Koo… > testnet.json

Y después, SIEMPRE, `scripts/testnet/verificar_chain_spec.py`: construye la génesis con el WASM de verdad,
la compara con lo que se pidió y saca el chain spec raw, que es el que se reparte (L-15).

Parte de la génesis de mainnet (`origin-chain-node print-preset mainnet_genesis`) y cambia SÓLO quién tiene
cada llave:
  - el pool og/ecosy (400M) y el vault og/gvtry (250M menos el float) se quedan como están. Son las cuentas
    sin llave de las que liberan la emisión y el tesoro: con el pool fondeado, el autor de cada bloque cobra
    (eso es lo que le faltaba a la testnet de la casa, que corre la génesis de desarrollo);
  - el resto del float operacional de FNDT, después de financiar revive, pasa a la llave de sudo;
  - lo de SALE, TEAM y LIQD (350M), placeholders sin llave, pasa a la RESERVA, una llave fría. Sin llave
    contarían como «puede votar» y el quórum (el 10 % de lo que puede votar) sería inalcanzable;
  - el GRIFO, la llave caliente que reparte OGC de prueba, recibe sólo --grifo-saldo (1M por defecto),
    sacado de la reserva. Así quien roba el grifo no se lleva el gobierno de la testnet;
  - con --reparto (scripts/testnet/reparto.json), parte del voto va a las hermanas que se registran, el grifo
    de los testers crece y parte de la reserva pasa al tesoro og/gvtry, que no vota y sólo se gasta por voto.
    El quórum es el 10 % de TODO lo que puede votar, reserva incluida: regalar OGC no basta, hay que sacarlo
    de la reserva. Se niega si una sola cuenta queda con más de la mitad del voto (salvo
    --permitir-mayoria, para un ensayo). David, 13-nov: «Reparte parte del voto entre testers y hermanas»;
  - conserva la cuenta de pallet-revive con el depósito existencial que mainnet financia desde FNDT
    (L-19). No vuelve a descontarlo de la reserva. Se niega ante un preset anterior sin esa financiación;
  - los cinco validadores placeholder se cambian por los de verdad.
Lo demás (fees, staking, revive, el multiplicador) queda igual que en mainnet. La cuenta og/cntrs, que paga
los depósitos de los contratos (spec 23), nace sin fondos, como en mainnet: sudo la fondea antes de aprobar
el primer código. Va como `config` completa,
no como `patch`: si el runtime tuviera un campo de génesis que el preset no trae, el nodo se niega a
arrancar en vez de tomar un valor por defecto en silencio.

Se niega, con código 1 y sin escribir nada, si una llave:
  - es de desarrollo, es decir, su semilla es pública (con una así de sudo, cualquiera sería Root). La lista
    sale de tres fuentes: el firmador (sp_core, como el nodo con --alice: //Alice … //Two, con y sin
    //stash, y la frase de desarrollo), los presets development y local_testnet, y las constantes de
    genesis_config_presets.rs. Las constantes tienen que estar en la del firmador, o el instrumento está roto;
  - tiene menos de 16 bytes distintos: 0x00…00 (en sr25519, el punto identidad; en ed25519, un punto de
    orden 4), un placeholder como «SUDO» + ceros, o una llave fabricada. Una llave al azar tiene unos 30;
  - leída como punto ed25519, en cualquier codificación, es de orden pequeño (firmador:
    llave_de_orden_pequeno). Vale para TODAS, también sudo, reserva, grifo y las cuentas: una AccountId32 se
    verifica también con MultiSignature::Ed25519, cuyo verificador (ed25519-zebra, ZIP-215) acepta esas
    llaves, y con una así cualquiera firma por la cuenta. Un punto de orden 8 tiene 31 bytes distintos: la
    entropía no lo ve (lo encontró la segunda revisión adversarial, 12-nov);
  - es grandpa (ed25519) y es débil: fuera de la curva o no canónica, además de lo anterior. Lo decide el
    firmador con is_strong_ed25519_key, el chequeo de la cadena desde RV14;
  - es una cuenta de pallet o se repite.
Las mismas varas se vuelven a pasar sobre la génesis resultante (comprobar), y verificar_chain_spec.py las
pasa otra vez sobre el JSON que de verdad se va a desplegar.
Y si sobrevive una cuenta placeholder de mainnet, el total no es 1 000 000 000 OGC, el pool no tiene sus
400M o la génesis de mainnet trae una cuenta que este script no conoce.
Límite honesto: no puede saber si una llave nueva es segura, sólo que no es una de las conocidas ni una
débil. Tampoco comprueba que una aura sea un punto Ristretto válido: si no lo es, ese validador no produce
bloques (un problema de vida, no de seguridad: sr25519 no tiene puntos débiles salvo 0x00…00, que ya cae). Las de sesión se generan en el nodo de cada validador (author_rotateKeys) y nunca salen de él; la de
sudo y la de la reserva, en un wallet frío.
"""
import argparse, copy, hashlib, json, os, re, subprocess, sys
from dataclasses import dataclass
from typing import Callable

OGC = 10**18
TOTAL = 1_000_000_000 * OGC
POOL = 400_000_000 * OGC
GRIFO_SALDO = 1_000_000 * OGC
SS58 = 42
B58 = "123456789ABCDEFGHJKLMNPQRSTUVWXYZabcdefghijkmnopqrstuvwxyz"
RAIZ = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
FUENTE = os.path.join(RAIZ, "crates/origin-chain-runtime/src/genesis_config_presets.rs")
PROPIEDADES = {"ss58Format": SS58, "tokenDecimals": 18, "tokenSymbol": "OGC"}
MINIMO_DE_BYTES_DISTINTOS = 16
BOOTNODE = re.compile(r"^/(ip4|ip6|dns|dns4|dns6)/[^/]+/tcp/\d{1,5}(/ws|/wss)?/p2p/12D3Koo[1-9A-HJ-NP-Za-km-z]{44,}$")


class Rechazo(Exception):
    pass


# --- direcciones -------------------------------------------------------------------------------

def _b58decode(s):
    n = 0
    for c in s:
        n = n * 58 + B58.index(c)
    cuerpo = n.to_bytes((n.bit_length() + 7) // 8, "big") if n else b""
    return b"\0" * (len(s) - len(s.lstrip("1"))) + cuerpo


def _b58encode(b):
    n, s = int.from_bytes(b, "big"), ""
    while n:
        n, r = divmod(n, 58)
        s = B58[r] + s
    return "1" * (len(b) - len(b.lstrip(b"\0"))) + s


def _suma(datos):
    return hashlib.blake2b(b"SS58PRE" + datos, digest_size=64).digest()[:2]


def a_bytes(direccion):
    """SS58 (formato 42) o 0x + 64 hex → los 32 bytes. Cualquier otra cosa es un Rechazo."""
    if direccion.startswith("0x"):
        try:
            b = bytes.fromhex(direccion[2:])
        except ValueError:
            raise Rechazo(f"{direccion}: no es hexadecimal")
        if len(b) != 32:
            raise Rechazo(f"{direccion}: no son 32 bytes")
        return b
    try:
        b = _b58decode(direccion)
    except ValueError:
        raise Rechazo(f"{direccion}: no es una dirección SS58")
    if len(b) != 35 or b[0] != SS58 or _suma(b[:33]) != b[33:]:
        raise Rechazo(f"{direccion}: no es una dirección SS58 de formato {SS58} válida")
    return b[1:33]


def a_ss58(b):
    datos = bytes([SS58]) + b
    return _b58encode(datos + _suma(datos))


def de_pallet(id8):
    return b"modl" + id8 + b"\0" * (28 - len(id8))


def placeholder(tag):
    return tag + b"\0" * (32 - len(tag))


ECOSY, GVTRY = de_pallet(b"og/ecosy"), de_pallet(b"og/gvtry")
# Las cuentas sin llave que NO votan (configs.rs, cuentas_sin_llave): para calcular el quórum.
NO_VOTAN = {ECOSY, GVTRY, de_pallet(b"og/subsy"), de_pallet(b"og/cntrs")}
# pallet-revive 0.10.1 ACUÑA el depósito existencial en su cuenta (py/reviv) al construir la génesis si esa
# cuenta no existe (lib.rs:546-552). Medido el 12-nov en el E2E de L-18: el bloque 0 nacía con
# 1 000 000 000,001 OGC. Balances construye antes que Revive (índices 2 y 11), así que si la cuenta ya trae
# ese saldo, revive no acuña nada y el techo duro de 1B se cumple al céntimo.
REVIVE = de_pallet(b"py/reviv")
DEPOSITO_EXISTENCIAL = 10**15  # 1 MILLI_OGC (configs.rs, ExistentialDeposit)
FNDT, SALE, TEAM, LIQD = (placeholder(t) for t in (b"FNDT", b"SALE", b"TEAM", b"LIQD"))


# --- las llaves prohibidas y las débiles -------------------------------------------------------

def direcciones_en(valor):
    """Todas las direcciones SS58 que aparecen en un JSON de preset, a cualquier profundidad."""
    out = set()
    if isinstance(valor, dict):
        for v in valor.values():
            out |= direcciones_en(v)
    elif isinstance(valor, list):
        for v in valor:
            out |= direcciones_en(v)
    elif isinstance(valor, str) and 46 <= len(valor) <= 50:
        try:
            out.add(a_bytes(valor))
        except Rechazo:
            pass
    return out


def constantes_de_desarrollo(fuente):
    """Las llaves públicas `const X_SR25519/ED25519: [u8; 32]` de genesis_config_presets.rs."""
    out = set()
    for m in re.finditer(r"const \w+_(?:SR|ED)25519: \[u8; 32\] = \[(.*?)\];", fuente, re.S):
        out.add(bytes(int(x, 16) for x in re.findall(r"0x([0-9a-fA-F]{2})", m.group(1))))
    return out


def llaves_del_firmador(salida):
    """Las líneas «<esquema> <uri> 0x<hex>» de `firmar_como_wallet llaves_de_desarrollo`."""
    return {bytes.fromhex(l.split()[-1][2:]) for l in salida.splitlines() if l.strip()}


def baja_entropia(b):
    return len(set(b)) < MINIMO_DE_BYTES_DISTINTOS


@dataclass
class Jueces:
    """Lo que decide si una llave puede entrar: la lista de desarrollo y los dos jueces ed25519."""
    prohibidas: set
    es_debil_ed25519: Callable[[bytes], bool]       # para las grandpa: is_strong_ed25519_key
    es_de_orden_pequeno: Callable[[bytes], bool]    # para TODAS: leída como punto ed25519

    def juzgar(self, que, b, es_grandpa=False, entrada=True):
        donde = "es" if entrada else "sobrevive como"
        if b in self.prohibidas:
            raise Rechazo(f"{que} ({a_ss58(b)}) {donde} una llave de desarrollo: su semilla es pública")
        if baja_entropia(b):
            raise Rechazo(f"{que} ({b.hex()}) tiene {len(set(b))} bytes distintos: {donde} un placeholder o "
                          f"una llave fabricada, no una generada al azar")
        if self.es_de_orden_pequeno(b):
            raise Rechazo(f"{que} ({b.hex()}) {donde} un punto ed25519 de orden pequeño: cualquiera firmaría "
                          f"por ella")
        if es_grandpa and self.es_debil_ed25519(b):
            raise Rechazo(f"{que} ({a_ss58(b)}) {donde} una llave ed25519 débil: cualquiera firmaría votos de "
                          f"finalidad en su nombre")


# --- la transformación -------------------------------------------------------------------------

def saldos_de_mainnet(mainnet):
    """El preset L-19 debe traer revive financiado una sola vez dentro del 1B."""
    saldos = {}
    for direccion, valor in mainnet["balances"]["balances"]:
        b = a_bytes(direccion)
        if b in saldos:
            raise Rechazo("la génesis de mainnet repite una cuenta de balances")
        saldos[b] = int(valor)
    total = sum(saldos.values())
    if total != TOTAL:
        raise Rechazo(f"la génesis de mainnet suma {total / OGC} OGC, no 1 000 000 000")
    if saldos.get(REVIVE) != DEPOSITO_EXISTENCIAL:
        raise Rechazo("la génesis de mainnet debe prefinanciar revive con exactamente su depósito existencial (L-19)")
    return saldos


def comprobar_roles(llaves):
    vistas = {}
    for que, b in llaves:
        if b[:4] == b"modl":
            raise Rechazo(f"{que} ({a_ss58(b)}) es una cuenta de pallet: nadie la firma")
        # Sólo la cuenta y aura del mismo validador pueden coincidir.
        if b in vistas and not (que.endswith(" aura") and vistas[b] == que.replace(" aura", " cuenta")):
            raise Rechazo(f"{que} repite la llave de {vistas[b]}")
        vistas.setdefault(b, que)


def transformar(mainnet, jueces, sudo, reserva, grifo, validadores, grifo_saldo=GRIFO_SALDO, reparto=(),
                al_tesoro=0):
    """mainnet: el preset mainnet_genesis (dict). validadores: [(cuenta, aura, grandpa)] en bytes.
    reparto: [(nombre, cuenta, plancks)], las hermanas que votan. al_tesoro: plancks de la reserva que pasan
    al vault og/gvtry, que no vota. Devuelve la génesis de la testnet pública, o lanza Rechazo."""
    if not validadores:
        raise Rechazo("hace falta al menos un validador")
    llaves = [("sudo", sudo), ("reserva", reserva), ("grifo", grifo)]
    for i, (c, a, g) in enumerate(validadores):
        llaves += [(f"validador {i} cuenta", c), (f"validador {i} aura", a), (f"validador {i} grandpa", g)]
    nombres = set()
    for nombre, c, v in reparto:
        if not nombre or nombre in nombres:
            raise Rechazo(f"el reparto repite o deja vacío el nombre «{nombre}»")
        if v <= 0:
            raise Rechazo(f"el reparto da {v / OGC} OGC a {nombre}")
        nombres.add(nombre)
        llaves.append((f"la cuenta de {nombre}", c))
    comprobar_roles(llaves)
    for que, b in llaves:
        jueces.juzgar(que, b, es_grandpa=que.endswith(" grandpa"))

    destino = {ECOSY: ECOSY, GVTRY: GVTRY, REVIVE: REVIVE,
               FNDT: sudo, SALE: reserva, TEAM: reserva, LIQD: reserva}
    saldos = {}
    for b, v in saldos_de_mainnet(mainnet).items():
        if b not in destino:
            raise Rechazo(f"la génesis de mainnet trae una cuenta que este script no conoce: {a_ss58(b)}")
        saldos[destino[b]] = saldos.get(destino[b], 0) + v
    if saldos.get(ECOSY) != POOL:
        raise Rechazo(f"el pool og/ecosy tiene {saldos.get(ECOSY, 0) / OGC} OGC, no 400 000 000")
    # El ED de revive ya sale de FNDT en mainnet; sólo grifo/reparto/tesoro salen de la reserva.
    repartido = sum(v for _, _, v in reparto)
    if grifo_saldo <= 0 or al_tesoro < 0:
        raise Rechazo(f"el grifo no puede tener {grifo_saldo / OGC} OGC ni el tesoro recibir {al_tesoro / OGC}")
    if grifo_saldo + repartido + al_tesoro >= saldos[reserva]:
        raise Rechazo(f"el grifo ({grifo_saldo / OGC}), el reparto ({repartido / OGC}) y el tesoro "
                      f"({al_tesoro / OGC}) no caben en la reserva ({saldos[reserva] / OGC} OGC)")
    saldos[reserva] -= grifo_saldo + repartido + al_tesoro
    saldos[grifo] = grifo_saldo
    saldos[GVTRY] += al_tesoro
    for _, c, v in reparto:
        saldos[c] = v

    out = copy.deepcopy(mainnet)
    out["balances"]["balances"] = [[a_ss58(b), v] for b, v in saldos.items()]
    out["sudo"]["key"] = a_ss58(sudo)
    out["session"]["keys"] = [
        [a_ss58(c), a_ss58(c), {"aura": a_ss58(a), "grandpa": a_ss58(g)}] for c, a, g in validadores
    ]
    comprobar(out, mainnet, jueces)
    return out


def comprobar(genesis, mainnet, jueces):
    """Repite las guardas de llaves, roles y reparto del generador sobre un JSON ya hecho."""
    saldos = {}
    for direccion, valor in genesis["balances"]["balances"]:
        b = a_bytes(direccion)
        if b in saldos:
            raise Rechazo("la génesis repite una cuenta de balances")
        saldos[b] = int(valor)
    if sum(saldos.values()) != TOTAL:
        raise Rechazo("el resultado no suma 1 000 000 000 OGC")
    if any(v <= 0 for v in saldos.values()):
        raise Rechazo("todas las cuentas financiadas deben tener saldo positivo")
    sudo = a_bytes(genesis["sudo"]["key"])
    llaves = [("sudo", sudo)] + [(f"cuenta con saldo {i}", b) for i, b in enumerate(saldos)
                                if b[:4] != b"modl" and b != sudo]
    if not genesis["session"]["keys"]:
        raise Rechazo("hace falta al menos un validador")
    for i, (cuenta, identificador, k) in enumerate(genesis["session"]["keys"]):
        c = a_bytes(cuenta)
        if c != a_bytes(identificador):
            raise Rechazo("la cuenta del validador no coincide con su identificador")
        llaves += [(f"validador {i} cuenta", c), (f"validador {i} aura", a_bytes(k["aura"])),
                   (f"validador {i} grandpa", a_bytes(k["grandpa"]))]
    comprobar_roles(llaves)
    placeholders = {b for b in direcciones_en(mainnet) if b[:4] != b"modl"}
    grandpas = {a_bytes(k["grandpa"]) for _, _, k in genesis["session"]["keys"]}
    for b in direcciones_en(genesis) | {b for _, b in llaves}:
        if b in placeholders:
            raise Rechazo(f"sobrevive una cuenta placeholder de mainnet: {a_ss58(b)}")
        if b[:4] != b"modl":
            jueces.juzgar("una llave de la génesis", b, es_grandpa=b in grandpas, entrada=False)
    origen = saldos_de_mainnet(mainnet)
    fijos = {ECOSY: POOL, sudo: origen[FNDT], REVIVE: DEPOSITO_EXISTENCIAL}
    for b, valor in fijos.items():
        if saldos.get(b) != valor:
            raise Rechazo(f"saldo fijo distinto al del generador: {a_ss58(b)}")
    # El vault sólo crece: el reparto le pasa parte de la reserva (al_tesoro). Nunca menos que en mainnet.
    if saldos.get(GVTRY, 0) < origen[GVTRY]:
        raise Rechazo(f"el vault og/gvtry tiene menos que en mainnet: {saldos.get(GVTRY, 0) / OGC} OGC")
    if {b for b in saldos if b[:4] == b"modl"} != {ECOSY, GVTRY, REVIVE}:
        raise Rechazo("las cuentas de pallet con saldo tienen que ser exactamente el pool, el vault y revive")
    if sum(1 for b in saldos if b[:4] != b"modl") < 3:
        raise Rechazo("se esperan al menos sudo, reserva y grifo con saldo")


def reparto_del_voto(genesis):
    """{cuenta: fracción de lo que puede votar} y el quórum en el bloque 0: el 10 % de lo que puede votar,
    redondeado hacia arriba (configs.rs, DiezPorCientoDeLoQuePuedeVotar). El runtime además exige como
    mínimo MIN_PROPOSAL_STAKE + 1, que con 351M votables no cuenta."""
    saldos = {a_bytes(a): int(v) for a, v in genesis["balances"]["balances"]}
    votable = sum(v for b, v in saldos.items() if b not in NO_VOTAN)
    return {b: v / votable for b, v in saldos.items() if b not in NO_VOTAN}, -(-votable // 10)


def sin_mayoria(genesis):
    """Rechazo si una sola cuenta tiene más de la mitad de lo que puede votar: entonces el DAO de la testnet
    sería esa cuenta (David, 13-nov: «Reparte parte del voto entre testers y hermanas»)."""
    fracciones, _ = reparto_del_voto(genesis)
    b, f = max(fracciones.items(), key=lambda x: x[1])
    if f > 0.5:
        raise Rechazo(f"{a_ss58(b)} tiene el {f:.1%} de lo que puede votar: el DAO de la testnet sería esa cuenta. "
                      f"Reparte (--reparto) o pásalo al tesoro, o di --permitir-mayoria")


def leer_reparto(ruta):
    """El fichero del reparto: las hermanas que votan, cuánto va a cada una, al grifo y al tesoro.
    Devuelve (reparto [(nombre, cuenta, plancks)], grifo en plancks, al tesoro en plancks)."""
    try:
        with open(ruta) as f:
            d = json.load(f)
        por_hermana = int(d["ogc_por_hermana"]) * OGC
        reparto = [(h["nombre"], a_bytes(h["cuenta"]), int(h.get("ogc", d["ogc_por_hermana"])) * OGC)
                   for h in d["hermanas"]]
        return reparto, int(d["grifo_ogc"]) * OGC, int(d["al_tesoro_ogc"]) * OGC
    except (OSError, ValueError, KeyError, TypeError) as e:
        raise Rechazo(f"el reparto {ruta} no se puede leer: {e}")


def chain_spec(genesis, wasm, nombre, id_, protocolo, bootnodes):
    for b in bootnodes:
        if not BOOTNODE.match(b):
            raise Rechazo(f"bootnode {b}: se espera /dns|ip4|ip6/<host>/tcp/<puerto>/p2p/12D3Koo…")
    return {
        "name": nombre,
        "id": id_,
        "chainType": "Live",
        "bootNodes": bootnodes,
        "telemetryEndpoints": None,
        "protocolId": protocolo,
        "properties": PROPIEDADES,
        "codeSubstitutes": {},
        "genesis": {"runtimeGenesis": {"code": "0x" + wasm.hex(), "config": genesis}},
    }


# --- las fuentes reales ------------------------------------------------------------------------

def preset(nodo, nombre):
    out = subprocess.run([nodo, "print-preset", nombre], capture_output=True, text=True, check=True).stdout
    return json.loads(out)


def prohibidas_de(nodo, firmador):
    salida = subprocess.run([firmador, "llaves_de_desarrollo"], capture_output=True, text=True, check=True).stdout
    del_firmador = llaves_del_firmador(salida)
    with open(FUENTE) as f:
        constantes = constantes_de_desarrollo(f.read())
    # Control positivo: si el firmador no trae las constantes del runtime, el instrumento está roto.
    if not constantes or not constantes <= del_firmador:
        raise Rechazo("la lista del firmador no trae las llaves de desarrollo del runtime: instrumento roto")
    out = del_firmador | constantes
    for p in ("development", "local_testnet"):
        out |= direcciones_en(preset(nodo, p))
    # Una cuenta de pallet no tiene semilla que filtrar: no es «de desarrollo» aunque aparezca en un preset.
    return {b for b in out if b[:4] != b"modl"}


def _juez_del_firmador(firmador, modo, malo, bueno):
    def juzga(b):
        r = subprocess.run([firmador, modo, b.hex()], capture_output=True, text=True)
        veredicto = r.stdout.strip()
        if veredicto not in (malo, bueno) or (r.returncode == 0) != (veredicto == bueno):
            raise Rechazo(f"el firmador no supo juzgar la llave {b.hex()} ({modo}): instrumento roto")
        return veredicto == malo
    return juzga


def jueces_de(nodo, firmador):
    """Los jueces de verdad: la lista de desarrollo y los dos chequeos ed25519 del firmador."""
    return Jueces(prohibidas_de(nodo, firmador),
                  _juez_del_firmador(firmador, "llave_ed25519_fuerte", "debil", "fuerte"),
                  _juez_del_firmador(firmador, "llave_de_orden_pequeno", "pequeno", "no"))


def validador(texto):
    partes = texto.split(",")
    if len(partes) != 3:
        raise Rechazo(f"--validador {texto}: se espera cuenta,aura,grandpa")
    return tuple(a_bytes(p) for p in partes)


def anadir_entradas(ap):
    """Lo que decide la génesis: el generador lo usa para hacerla y el verificador para rehacerla."""
    ap.add_argument("--nodo", required=True, help="binario origin-chain-node, para leer los presets")
    ap.add_argument("--firmador", required=True, help="firmar_como_wallet: llaves de desarrollo y ed25519")
    ap.add_argument("--wasm", required=True, help="el runtime que se despliega (.compact.compressed.wasm)")
    ap.add_argument("--sudo", required=True)
    ap.add_argument("--reserva", required=True, help="llave fría: recibe SALE, TEAM y LIQD")
    ap.add_argument("--grifo", required=True, help="llave caliente: reparte OGC de prueba")
    ap.add_argument("--grifo-saldo", type=int, default=GRIFO_SALDO // OGC, help="en OGC (1 000 000)")
    ap.add_argument("--validador", action="append", default=[], required=True)
    ap.add_argument("--reparto", help="fichero JSON con las hermanas que votan, el grifo y lo que va al tesoro "
                                      "(scripts/testnet/reparto.json); manda sobre --grifo-saldo")
    ap.add_argument("--permitir-mayoria", action="store_true",
                    help="deja que una sola cuenta tenga más de la mitad del voto (sólo para un ensayo)")


def genesis_de(a):
    """La génesis que producen esas entradas, con los jueces de verdad. Lanza Rechazo."""
    reparto, grifo_saldo, al_tesoro = leer_reparto(a.reparto) if a.reparto else ((), a.grifo_saldo * OGC, 0)
    genesis = transformar(preset(a.nodo, "mainnet_genesis"), jueces_de(a.nodo, a.firmador), a_bytes(a.sudo),
                          a_bytes(a.reserva), a_bytes(a.grifo), [validador(v) for v in a.validador],
                          grifo_saldo, reparto, al_tesoro)
    if not a.permitir_mayoria:
        sin_mayoria(genesis)
    return genesis, reparto


def main(argv=None):
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    anadir_entradas(ap)
    ap.add_argument("--nombre", default="Origin Chain Testnet")
    ap.add_argument("--id", default="origin_chain_testnet")
    ap.add_argument("--protocolo", default="ogct")
    ap.add_argument("--bootnode", action="append", default=[])
    a = ap.parse_args(argv)
    try:
        genesis, reparto = genesis_de(a)
        spec = chain_spec(genesis, open(a.wasm, "rb").read(), a.nombre, a.id, a.protocolo, a.bootnode)
    except Rechazo as e:
        print(f"❌ {e}", file=sys.stderr)
        return 1
    if not a.bootnode:
        print("⚠ sin --bootnode: los nodos de una testnet pública no tendrían cómo encontrarse. Sólo vale para "
              "un ensayo.", file=sys.stderr)
    fracciones, quorum = reparto_del_voto(genesis)
    grupos = {"reserva": a_bytes(a.reserva), "grifo (testers)": a_bytes(a.grifo), "sudo": a_bytes(a.sudo)}
    for que, b in grupos.items():
        print(f"   voto: {que} {fracciones.get(b, 0):.1%} de lo que puede votar", file=sys.stderr)
    print(f"   voto: {len(reparto)} hermanas {sum(fracciones.get(c, 0) for _, c, _ in reparto):.1%} entre todas",
          file=sys.stderr)
    print(f"   quórum: {quorum / OGC:,.0f} OGC", file=sys.stderr)
    print(json.dumps(spec, indent=2))
    return 0


if __name__ == "__main__":
    sys.exit(main())
