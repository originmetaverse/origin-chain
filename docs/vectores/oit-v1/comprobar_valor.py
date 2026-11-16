#!/usr/bin/env python3
"""Contrasta el oráculo Rust existente y la puerta R1 del corpus candidato.

No compila, firma extrinsics ni usa RPC. La puerta es un montaje de referencia
con el validador TS histórico, no la implementación futura de origin-oit.
"""
import argparse
import hashlib
import json
from pathlib import Path
import re
import subprocess


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--oraculo", required=True, type=Path)
    parser.add_argument("--repo-web", required=True)
    parser.add_argument("--mutante", choices=["saltar-puerta-comun", "usar-oit-para-valor"])
    args = parser.parse_args()
    folder = Path(__file__).parent
    corpus_bytes = (folder / "candidatos.json").read_bytes()
    corpus = json.loads(corpus_bytes)
    binary_hash = hashlib.sha256(args.oraculo.read_bytes()).hexdigest()
    if binary_hash != corpus["oracle_reference"]["binary_sha256"]:
        raise RuntimeError("El binario no coincide con la huella de Pistis")
    portal = json.loads(subprocess.run(
        ["node", str(folder / "comprobar_portal.cjs"), "--repo-web", args.repo_web],
        capture_output=True, text=True, check=True,
    ).stdout)
    actual_gate = {c["id"]: c for c in portal["import_cases"]}

    def account(mnemonic, route):
        output = subprocess.run(
            [str(args.oraculo), "cuenta", mnemonic, route],
            capture_output=True, text=True, check=True,
        ).stdout
        public_key = re.search(r"sr25519 publica 0x([0-9a-f]{64})", output)
        address = re.search(r"ss58 \(42\)\s+(\S+)", output)
        if public_key is None or address is None:
            raise RuntimeError("Formato público inesperado del oráculo")
        return public_key[1], address[1]

    oit_keys = {c["id"]: c["expected_public_key_hex"] for c in corpus["cases"]}
    value_keys = {c["id"]: c["expected_public_key_hex"] for c in corpus["value_cases"]}
    value_by_oit_address = {
        c["expected_portal_address"]: value_keys[c["id"]]
        for c in corpus["cases"] if c["id"] in value_keys
    }
    results = []
    for case in corpus["value_cases"]:
        public_key, address = account(case["mnemonic_public_test_only"], case["derivation"])
        if args.mutante == "usar-oit-para-valor" and case["id"] in oit_keys:
            public_key = oit_keys[case["id"]]
        if public_key != case["expected_public_key_hex"] or address != case["expected_ss58"]:
            raise AssertionError(f"{case['id']}: cuenta de valor distinta de la congelada")
        if case["id"] in oit_keys and public_key == oit_keys[case["id"]]:
            raise AssertionError("La llave OIT se confundió con la cuenta de valor")
        results.append({"id": case["id"], "public_key_hex": public_key, "ss58": address})

    gate_results = []
    for case in corpus["import_cases"]:
        observation = actual_gate[case["id"]]
        valid = observation["accepted"]
        calls = 0
        if valid:
            # R1 exige la misma normalización histórica ANTES de substrate-bip39.
            actual_public, _ = account(observation["canonical_public_test_mnemonic"], "")
            calls += 1
            if actual_public != value_by_oit_address[case["expected_portal_address"]]:
                raise AssertionError(f"{case['id']}: OIT y valor usan normalizaciones distintas")
        elif args.mutante == "saltar-puerta-comun" and case["id"] == "doble-espacio-ascii":
            # El parser de Rust acepta esta frase aunque la OIT la rechace.
            account(case["mnemonic_public_test_only"], "")
            calls += 1
        expected_calls = int(case["common_gate_required"]["derive_value_account"])
        if calls != expected_calls:
            raise AssertionError(f"{case['id']}: cuenta de valor emitida tras rechazo OIT")
        gate_results.append({"id": case["id"], "oit_accepted": valid, "value_derivation_calls": calls})

    # Contraste observado del riesgo: no confundir la aceptación del parser Rust
    # por sí solo con una importación válida de OIT+valor.
    double_space = next(c for c in corpus["import_cases"] if c["id"] == "doble-espacio-ascii")
    raw_public, _ = account(double_space["mnemonic_public_test_only"], "")
    print(json.dumps({
        "status": "existing_oracle_and_reference_gate_not_origin_oit_product",
        "corpus_sha256": hashlib.sha256(corpus_bytes).hexdigest(),
        "binary_sha256": binary_hash,
        "value_cases": results,
        "common_gate_cases": gate_results,
        "raw_rust_parser_accepts_double_space": True,
        "raw_double_space_public_key_hex": raw_public,
        "cargo_invoked": False,
    }, sort_keys=True, indent=2))


if __name__ == "__main__":
    main()
