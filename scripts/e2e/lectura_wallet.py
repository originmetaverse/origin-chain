#!/usr/bin/env python3
"""Lo que Origin Wallet lee de la cadena para su Resumen, leído como lo leería ella: por RPC y sin firmar nada.

    ORIGIN_RPC=http://127.0.0.1:9944 python3 scripts/e2e/lectura_wallet.py <cuenta> \
        [--genesis 0x…] [--cotiza <llamada>] [--espera-disponible PLANCKS]

<cuenta> es una dirección SS58 o 32 bytes en hex. Es el contrato de lectura de la Wallet escrito como sonda:
cada dato dice de dónde sale, y la sonda sale con 1 si alguno no se puede dar por confirmado.

  1. RED. La red se reconoce por el hash de su génesis, no por el nombre que anuncia el RPC (ese lo pone quien
     arranca el nodo). Con --genesis se exige que coincida; sin él, la sonda lo enseña y avisa de que no está
     fijado. Símbolo, decimales y prefijo de dirección: `system_properties`.
  2. BLOQUE. Todo se lee en la cabeza FINALIZADA, y la Wallet enseña su altura y su hora (`Timestamp.Now` de ese
     bloque). Un saldo leído en la cabeza sin finalizar puede cambiar: es «Sin confirmar».
  3. CUENTA. `System.Account` en ese bloque. Una cuenta que no existe devuelve vacío: son 0 OGC confirmados, no
     un error de lectura. Las cifras:
        total      = libre + reservado
        disponible = libre − max(congelado − reservado, depósito de existencia)
        reservado  = depósitos retenidos (identidad, contratos, propuestas)
        congelado  = lo que respalda un voto: sigue siendo tuyo, pero no se puede enviar
     Es la cuenta de `reducible_balance` de pallet-balances 44.0.0 (Preserve, Polite), la que aplica una
     transferencia que mantiene viva la cuenta. «Disponible + congelado» NO suma el total: lo congelado se
     solapa con lo reservado. El depósito de existencia se lee de la metadata (`Balances.ExistentialDeposit`).
  4. TARIFA (--cotiza, spec 25 o posterior). `EffectiveFeesApi_quote_effective_fee` sobre una plantilla del
     extrinsic (`firmar_como_wallet plantilla_cotizacion`), en el mismo bloque finalizado. Da lo que pagará la
     cuenta, lo que cubre el fondo de subsidio, cuántos usos gratuitos le quedan, cuándo acaba la ventana y el
     máximo con el cupo agotado. La Wallet guarda el bloque de la cotización y vuelve a cotizar a los 64
     bloques, al acabar la ventana, o si cambia la política o el runtime. Sin esa API (spec 24), la tarifa es
     «Sin confirmar» y no se firma.

Entradas que declara: el RPC, la cuenta, el génesis esperado y, para cotizar, el firmador (ORIGIN_FIRMADOR).
La dirección se valida con su suma de control antes de leer nada: una dirección con la suma mal no se consulta.

Charon, 7-dic-2026, al revisar la maqueta W0 de Atenea (su dirección de ejemplo tiene la suma inválida a
propósito, y esta sonda la rechaza: es su contrafactual).
"""
import argparse
import datetime
import hashlib
import os
import subprocess
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from upgrade_en_vivo import rpc, RAIZ  # noqa: E402
from rv17_tesoro import twox128  # noqa: E402

ALFABETO = "123456789ABCDEFGHJKLMNPQRSTUVWXYZabcdefghijkmnopqrstuvwxyz"
BOGOTA = datetime.timezone(datetime.timedelta(hours=-5))


def suma(cuerpo):
    return hashlib.blake2b(b"SS58PRE" + cuerpo, digest_size=64).digest()[:2]


def de_ss58(texto):
    """(prefijo, 32 bytes). Sólo direcciones de 32 bytes con prefijo de un byte (0-63), como las de hoy."""
    n = 0
    for c in texto:
        if c not in ALFABETO:
            sys.exit(f"dirección no válida: el carácter {c!r} no es base58")
        n = n * 58 + ALFABETO.index(c)
    d = n.to_bytes(35, "big") if n.bit_length() <= 280 else b""
    if len(d) != 35 or d[0] > 63:
        sys.exit("dirección no válida: no son 35 bytes con prefijo de un byte")
    if suma(d[:33]) != d[33:]:
        sys.exit("dirección no válida: la suma de control no coincide (¿un carácter cambiado?)")
    return d[0], d[1:33]


def a_ss58(prefijo, cuenta):
    d = bytes([prefijo]) + cuenta
    n = int.from_bytes(d + suma(d), "big")
    s = ""
    while n:
        n, r = divmod(n, 58)
        s = ALFABETO[r] + s
    return s


def r(metodo, params=None):
    d = rpc(metodo, params)
    if "error" in d:
        sys.exit(f"{metodo}: {d['error']}")
    return d["result"]


def deposito_de_existencia(bloque):
    """Balances.ExistentialDeposit, de la metadata: nombre (18 caracteres) · tipo · valor de 16 bytes."""
    meta = bytes.fromhex(r("state_getMetadata", [bloque])[2:])
    marca = b"\x48ExistentialDeposit"
    sitios = [i for i in range(len(meta)) if meta.startswith(marca, i)]
    valores = set()
    for i in sitios:
        j = i + len(marca)
        j += 1 if meta[j] & 3 == 0 else 2          # el id del tipo, en compacto de 1 o 2 bytes
        if meta[j] == 0x40:                        # un valor de 16 bytes
            valores.add(int.from_bytes(meta[j + 1:j + 17], "little"))
    if len(valores) != 1:
        sys.exit(f"no encuentro un único ExistentialDeposit de 16 bytes en la metadata ({len(sitios)} apariciones)")
    return valores.pop()


def main():
    ap = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    ap.add_argument("cuenta")
    ap.add_argument("--genesis")
    ap.add_argument("--cotiza", metavar="LLAMADA", help="p. ej. transferir://Bob:1000000000000000000")
    ap.add_argument("--espera-disponible", type=int, metavar="PLANCKS")
    a = ap.parse_args()

    prop = r("system_properties")
    prefijo, dec, simbolo = prop["ss58Format"], prop["tokenDecimals"], prop["tokenSymbol"]
    if a.cuenta.startswith("0x"):
        cuenta = bytes.fromhex(a.cuenta[2:])
        if len(cuenta) != 32:
            sys.exit("la cuenta en hex tiene que ser de 32 bytes")
    else:
        pref, cuenta = de_ss58(a.cuenta)
        if pref != prefijo:
            sys.exit(f"la dirección es de otra red: prefijo {pref}, y esta cadena usa {prefijo}")

    def ogc(x):
        return f"{x // 10**dec:,}.{x % 10**dec:0{dec}d}".rstrip("0").rstrip(".") + f" {simbolo}"

    fallos = []
    genesis = r("chain_getBlockHash", [0])
    version = r("state_getRuntimeVersion")
    print(f"red      génesis {genesis} · se anuncia como «{r('system_chain')}» · spec {version['specVersion']}")
    if a.genesis is None:
        print("         AVISO: sin --genesis no sé qué red es; la Wallet lleva fijado el de cada red que conoce")
    elif a.genesis.lower() != genesis.lower():
        fallos.append(f"el génesis no es el esperado ({a.genesis}): es OTRA red, no se enseña ni se firma nada")

    fin = r("chain_getFinalizedHead")
    altura = int(r("chain_getHeader", [fin])["number"], 16)
    cabeza = int(r("chain_getHeader")["number"], 16)
    ms = int.from_bytes(bytes.fromhex(r("state_getStorage", ["0x" + twox128("Timestamp") + twox128("Now"), fin])[2:]), "little")
    hora = datetime.datetime.fromtimestamp(ms / 1000, BOGOTA).strftime("%d-%b %H:%M:%S")
    print(f"bloque   finalizado #{altura} ({hora}, Bogotá) · {fin} · la cabeza va {cabeza - altura} por delante")

    clave = "0x" + twox128("System") + twox128("Account") + hashlib.blake2b(cuenta, digest_size=16).hexdigest() + cuenta.hex()
    crudo = r("state_getStorage", [clave, fin])
    ed = deposito_de_existencia(fin)
    print(f"cuenta   {a_ss58(prefijo, cuenta)} · 0x{cuenta.hex()}")
    if crudo is None:
        nonce = libre = reservado = congelado = disponible = 0
        print(f"         no existe en la cadena: 0 {simbolo}, confirmado en ese bloque")
    else:
        b = bytes.fromhex(crudo[2:])
        if len(b) != 80:
            sys.exit(f"System.Account mide {len(b)} bytes y esperaba 80: cambió el formato de la cuenta")
        nonce = int.from_bytes(b[0:4], "little")
        libre, reservado, congelado = (int.from_bytes(b[o:o + 16], "little") for o in (16, 32, 48))
        disponible = max(libre - max(max(congelado - reservado, 0), ed), 0)
        print(f"         total {ogc(libre + reservado)} · disponible {ogc(disponible)} · reservado {ogc(reservado)} · "
              f"congelado {ogc(congelado)} · nonce {nonce}")
    print(f"         depósito de existencia {ogc(ed)} (de la metadata)")
    if a.espera_disponible is not None and disponible != a.espera_disponible:
        fallos.append(f"disponible: veo {disponible} y esperaba {a.espera_disponible}")

    if a.cotiza:
        import l20_cupo                                             # el decodificador de la cotización, el del E2E
        apis = {x[0] for x in version["apis"]}
        if "0x" + hashlib.blake2b(b"EffectiveFeesApi", digest_size=8).hexdigest() not in apis:
            fallos.append(f"tarifa: «Sin confirmar». La spec {version['specVersion']} no anuncia EffectiveFeesApi: no se firma")
        else:
            tool = os.environ.get("ORIGIN_FIRMADOR", os.path.join(RAIZ, "target/release/examples/firmar_como_wallet"))
            xt = subprocess.run([tool, "plantilla_cotizacion", a.cotiza, cuenta.hex(), str(nonce)],
                                capture_output=True, text=True, check=True).stdout.strip()
            c = l20_cupo.cotizar(lambda m, p: r(m, p), xt, fin)
            if c["cobro"] is None:
                print(f"tarifa   {a.cotiza}: BLOQUEADA por el perfil de la cuenta; no hay importe")
            else:
                paga, fondo = c["cobro"]
                print(f"tarifa   {a.cotiza}: pagas {ogc(paga)} · el fondo de subsidio cubre {ogc(fondo)} · "
                      f"como mucho {ogc(c['maximo'])} con el cupo agotado")
            fin_ventana = c["ventana_termina_en"]
            print(f"         usos gratuitos que quedan: {c['cupo_restante']} · la ventana acaba en el bloque "
                  f"#{fin_ventana} ({(fin_ventana - altura) * 6 / 3600:.1f} h) · política v{c['version_politica']} · "
                  f"cotizado en #{altura}, vale 64 bloques")

    for f in fallos:
        print(f"ROJO: {f}")
    if fallos:
        sys.exit(1)
    print("VERDE: todo lo enseñado está confirmado en el bloque finalizado")


if __name__ == "__main__":
    main()
