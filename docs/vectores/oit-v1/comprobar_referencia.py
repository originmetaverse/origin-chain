#!/usr/bin/env python3
"""Referencia independiente del corpus OIT histórico; no es una API de Wallet.

Sólo acepta las frases PÚBLICAS de prueba enumeradas aquí. No carga código
del portal ni de origin-oit, no descarga dependencias y no imprime semillas.
PBKDF2/HMAC usan la biblioteca estándar; OpenSSL calcula la pública Ed25519.
Las salidas esperadas se congelan desde Irhis o la referencia TS fijada.
"""

import argparse
import hashlib
import hmac
import json
from pathlib import Path
import subprocess
import unicodedata


PUBLIC_TEST_MNEMONICS = {
    " ".join(["abandon"] * 23 + ["art"]),
    " ".join(["zoo"] * 23 + ["vote"]),
    "legal winner thank year wave sausage worth useful legal winner thank year wave sausage worth useful legal winner thank year wave sausage worth title",
    "letter advice cage absurd amount doctor acoustic avoid letter advice cage absurd amount doctor acoustic avoid letter advice cage absurd amount doctor acoustic bless",
    # Entradas sintéticas de entropía cero (128, 160, 192 y 224 bits),
    # obtenidas con scure1.6.0; no sustituyen las entradas abreviadas de Irhis.
    " ".join(["abandon"] * 11 + ["about"]),
    " ".join(["abandon"] * 14 + ["address"]),
    " ".join(["abandon"] * 17 + ["agent"]),
    " ".join(["abandon"] * 20 + ["admit"]),
}
PKCS8_ED25519_PREFIX = bytes.fromhex("302e020100300506032b657004220420")
SPKI_ED25519_PREFIX = bytes.fromhex("302a300506032b6570032100")
INFO = b"origin-bang/ed25519/v1"


def public_key(seed):
    """La entrada de OpenSSL viaja por stdin; no se escribe en disco."""
    if len(seed) != 32:
        raise ValueError("se necesitan 32 bytes de semilla de prueba")
    result = subprocess.run(
        ["openssl", "pkey", "-inform", "DER", "-pubout", "-outform", "DER"],
        input=PKCS8_ED25519_PREFIX + seed,
        capture_output=True,
        check=True,
    ).stdout
    if len(result) != 44 or not result.startswith(SPKI_ED25519_PREFIX):
        raise ValueError("salida SPKI Ed25519 inesperada")
    return result[len(SPKI_ED25519_PREFIX):]


def check_openssl_rfc8032():
    # Semillas PÚBLICAS de RFC 8032 §7.1 TEST 1 y 2, nunca para una cuenta real.
    for seed_hex, expected_public in [
        ("9d61b19deffd5a60ba844af492ec2cc44449c5697b326919703bac031cae7f60",
         "d75a980182b10ab7d54bfed3c964073a0ee172f3daa62325af021a68f707511a"),
        ("4ccd089b28ff96da9db6c346ec114e0f5b8a319f35aba624da8cf6ed4fb8a6fb",
         "3d4017c3e843895a92b70aa74d1b7ebc9c982ccf2ec4968cc0cd55f12af4660c"),
    ]:
        if public_key(bytes.fromhex(seed_hex)).hex() != expected_public:
            raise AssertionError("OpenSSL no reproduce la pública RFC8032")


def derive_public_test(mnemonic, mutant):
    # Sólo se cubren extremos U+0020 y entradas ASCII de este corpus parcial.
    # No pretende implementar trim ECMAScript ni un validador BIP39 completo.
    text = mnemonic.strip(" ")
    if text not in PUBLIC_TEST_MNEMONICS:
        raise ValueError("sólo se admiten las frases públicas de prueba enumeradas")
    text = unicodedata.normalize("NFKD", text)
    password = text.encode("utf-8")
    bip39_passphrase = b""
    info, salt = INFO, b""
    if mutant == "entropia-en-vez-de-frase":
        password = bytes(32) if text.startswith("abandon ") else b"\xff" * 32
    if mutant == "passphrase-no-vacia":
        bip39_passphrase = b"TREZOR"
    if mutant == "info-distinta":
        info = b"origin-bang/ed25519/v2"
    if mutant == "sal-no-vacia":
        salt = b"origin"
    seed = hashlib.pbkdf2_hmac(
        "sha512", password, b"mnemonic" + bip39_passphrase, 2048, dklen=64
    )
    # HKDF-Extract y primer bloque HKDF-Expand: L=32 <= SHA512.digest_size.
    prk = hmac.digest(salt, seed, "sha512")
    ed25519_seed = hmac.digest(prk, info + b"\x01", "sha512")[:32]
    return public_key(ed25519_seed).hex()


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--mutante", choices=[
        "entropia-en-vez-de-frase", "passphrase-no-vacia",
        "info-distinta", "sal-no-vacia",
    ])
    args = parser.parse_args()
    path = Path(__file__).with_name("candidatos.json")
    corpus_bytes = path.read_bytes()
    corpus = json.loads(corpus_bytes)
    check_openssl_rfc8032()
    results = []
    for case in corpus["cases"]:
        actual = derive_public_test(case["mnemonic_public_test_only"], args.mutante)
        if actual != case["expected_public_key_hex"]:
            raise AssertionError(f"{case['id']}: la pública difiere del esperado congelado")
        results.append({"id": case["id"], "public_key_hex": actual})
    print(json.dumps({
        "status": "candidate_reference_checks_passed_not_product_acceptance",
        "corpus_sha256": hashlib.sha256(corpus_bytes).hexdigest(),
        "rfc8032_public_keys": 2,
        "cases": results,
    }, sort_keys=True, indent=2))


if __name__ == "__main__":
    main()
