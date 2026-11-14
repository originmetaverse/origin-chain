#!/usr/bin/env python3
"""
Contrafactuales de las 12 invariantes de Origin Chain (I-1 a I-12) — Auditoría Linceo.
Cada mutante rompe una invariante en tiempo de ejecución (no en compilación)
y comprueba que la prueba asociada falla en la aserción (rc=101 en Rust, rc=1 en Python)
y restaura el árbol en un bloque `finally`.
"""

import json
import os
import subprocess
import sys
import time
from dataclasses import dataclass
from pathlib import Path

RAIZ = Path(__file__).resolve().parents[2]
SALIDA_DEFECTO = Path("/tmp/linceo-mutantes-i1-i12")


@dataclass(frozen=True)
class Mutante:
    codigo: str
    invariante: str
    nombre: str
    fichero: str
    original: str
    mutado: str
    comando: list[str]
    es_rust: bool = True


MUTANTES: tuple[Mutante, ...] = (
    Mutante(
        codigo="M_I1",
        invariante="I-1",
        nombre="Techo de emisión 1,000,000,000 OGC (suma de balances de génesis != 1B)",
        fichero="crates/origin-chain-runtime/src/genesis_config_presets.rs",
        original="    let vault_allocation: Balance = FOUNDATION_ALLOCATION - SUDO_OPERATIONAL_FLOAT;",
        mutado="    let vault_allocation: Balance = FOUNDATION_ALLOCATION;",
        comando=[
            "cargo", "test", "--locked", "--offline",
            "-p", "origin-chain-runtime", "--lib",
            "--", "genesis_config_presets::tests::mainnet_balances_suman_genesis_supply_1b", "--exact", "--nocapture",
        ],
    ),
    Mutante(
        codigo="M_I2",
        invariante="I-2",
        nombre="Recompensa de bloque 70/20/10 desde og/ecosy (alterar reparto de autor)",
        fichero="crates/origin-chain-emission/src/lib.rs",
        original=(
            "            let (a, rest) =\n"
            "                credit.split(reward.saturating_mul(T::AuthorShareBps::get() as u128) / 10_000);"
        ),
        mutado=(
            "            let (a, rest) =\n"
            "                credit.split(\n"
            "                    reward.saturating_mul(T::AuthorShareBps::get().saturating_sub(1000) as u128) / 10_000,\n"
            "                );"
        ),
        comando=[
            "cargo", "test", "--locked", "--offline",
            "-p", "origin-chain-emission", "--lib",
            "--", "tests::block_reward_released_and_split_correctly", "--exact", "--nocapture",
        ],
    ),
    Mutante(
        codigo="M_I3",
        invariante="I-3",
        nombre="Comisiones y subsidio og/subsy con Preservation::Preserve",
        fichero="crates/origin-chain-fees/src/unified.rs",
        original=(
            "            F::withdraw(\n"
            "                &crate::Pallet::<T>::subsidy_account(),\n"
            "                pool,\n"
            "                Precision::BestEffort,\n"
            "                Preservation::Preserve,\n"
            "                Fortitude::Polite,\n"
            "            )"
        ),
        mutado=(
            "            F::withdraw(\n"
            "                &crate::Pallet::<T>::subsidy_account(),\n"
            "                pool,\n"
            "                Precision::BestEffort,\n"
            "                Preservation::Expendable,\n"
            "                Fortitude::Polite,\n"
            "            )"
        ),
        comando=[
            "cargo", "test", "--locked", "--offline",
            "-p", "origin-chain-fees", "--lib",
            "--", "tests_adapter::temis_refund_conserva_dinero_con_pool_parcial_y_tips",
            "--exact", "--nocapture",
        ],
    ),
    Mutante(
        codigo="M_I4a",
        invariante="I-4 (quórum 10% votable)",
        nombre="Quórum 10% sobre OGC votable descontando og/emiss, og/gvtry, og/subsy y og/cntrs",
        fichero="crates/origin-chain-runtime/src/configs.rs",
        original=(
            "        emision\n"
            "            .saturating_sub(sin_llave)\n"
            "            .div_ceil(10)\n"
            "            .max(origin_chain_governance::MIN_PROPOSAL_STAKE + 1)"
        ),
        mutado=(
            "        let _ = sin_llave;\n"
            "        emision\n"
            "            .div_ceil(10)\n"
            "            .max(origin_chain_governance::MIN_PROPOSAL_STAKE + 1)"
        ),
        comando=[
            "cargo", "test", "--locked", "--offline",
            "-p", "origin-chain-runtime", "--lib",
            "--", "genesis_config_presets::tests::quorums_del_runtime", "--exact", "--nocapture",
        ],
    ),
    Mutante(
        codigo="M_I4b",
        invariante="I-4 (tesoro 2/3)",
        nombre="Supermayoría 2/3 para propuestas de tesoro (GSUN-3)",
        fichero="crates/origin-chain-governance/src/lib.rs",
        original="pub const TREASURY_SUPERMAJORITY: (u32, u32) = (2, 3);",
        mutado="pub const TREASURY_SUPERMAJORITY: (u32, u32) = (3, 5);",
        comando=[
            "cargo", "test", "--locked", "--offline",
            "-p", "origin-chain-governance", "--lib",
            "--", "una_propuesta_de_tesoro_exige_dos_tercios_y_dice_por_que", "--nocapture",
        ],
    ),
    Mutante(
        codigo="M_I4c",
        invariante="I-4 (override 4/5)",
        nombre="Supermayoría 4/5 para anular veto del consejo",
        fichero="crates/origin-chain-governance/src/lib.rs",
        original="        (total_stake.saturating_mul(4).saturating_add(4)) / 5",
        mutado="        (total_stake.saturating_mul(3).saturating_add(4)) / 5",
        comando=[
            "cargo", "test", "--locked", "--offline",
            "-p", "origin-chain-governance", "--lib",
            "--", "quien_voto_nay_puede_sostener_el_veto_y_el_umbral_es_4_de_5_exacto", "--nocapture",
        ],
    ),
    Mutante(
        codigo="M_I4d",
        invariante="I-4 (peso <= saldo libre)",
        nombre="Peso de voto acotado por el saldo libre del votante",
        fichero="crates/origin-chain-governance/src/lib.rs",
        original=(
            "            ensure!(\n"
            "                weight <= T::Currency::balance(who),\n"
            "                Error::<T>::VoteWeightExceedsBalance\n"
            "            );"
        ),
        mutado=(
            "            ensure!(\n"
            "                true || weight <= T::Currency::balance(who),\n"
            "                Error::<T>::VoteWeightExceedsBalance\n"
            "            );"
        ),
        comando=[
            "cargo", "test", "--locked", "--offline",
            "-p", "origin-chain-governance", "--lib",
            "--", "un_voto_no_puede_pesar_mas_que_el_saldo_del_votante", "--nocapture",
        ],
    ),
    Mutante(
        codigo="M_I5",
        invariante="I-5",
        nombre="Contratos PolkaVM: AllowEVMBytecode = false y UploadOrigin = Root",
        fichero="crates/origin-chain-runtime/src/configs.rs",
        original="    type AllowEVMBytecode = ConstBool<false>;",
        mutado="    type AllowEVMBytecode = ConstBool<true>;",
        comando=[
            "cargo", "test", "--locked", "--offline",
            "-p", "origin-chain-runtime", "--lib",
            "--", "genesis_config_presets::tests::spec23_el_bytecode_evm_se_rechaza", "--exact", "--nocapture",
        ],
    ),
    Mutante(
        codigo="M_I6",
        invariante="I-6",
        nombre="Validadores: MinValidators = 1 y guarda de finalidad GRANDPA",
        fichero="crates/origin-chain-validators/src/lib.rs",
        original="            ensure!(!T::Finalidad::ocupada(ahora), Error::<T>::FinalidadOcupada);",
        mutado="            ensure!(true || !T::Finalidad::ocupada(ahora), Error::<T>::FinalidadOcupada);",
        comando=[
            "cargo", "test", "--locked", "--offline",
            "-p", "origin-chain-validators", "--lib",
            "--", "tests::con_la_finalidad_ocupada_no_se_fuerza_ni_se_rota_por_periodo", "--exact", "--nocapture",
        ],
    ),
    Mutante(
        codigo="M_I7",
        invariante="I-7",
        nombre="AgentIdentity RV14: rotación exige firma de la llave nueva y quema la vieja",
        fichero="crates/origin-chain-agent-identity/src/lib.rs",
        original=(
            "            ensure!(\n"
            "                sp_io::crypto::ed25519_verify(\n"
            "                    &ed25519::Signature::from_raw(new_key_signature),\n"
            "                    &message,\n"
            "                    &ed25519::Public::from_raw(new_public_key),\n"
            "                ),\n"
            "                Error::<T>::InvalidNewKeySignature\n"
            "            );"
        ),
        mutado=(
            "            ensure!(\n"
            "                true || sp_io::crypto::ed25519_verify(\n"
            "                    &ed25519::Signature::from_raw(new_key_signature),\n"
            "                    &message,\n"
            "                    &ed25519::Public::from_raw(new_public_key),\n"
            "                ),\n"
            "                Error::<T>::InvalidNewKeySignature\n"
            "            );"
        ),
        comando=[
            "cargo", "test", "--locked", "--offline",
            "-p", "origin-chain-agent-identity", "--lib",
            "--", "no_se_puede_ceder_la_autoridad_a_una_llave_ajena", "--nocapture",
        ],
    ),
    Mutante(
        codigo="M_I8",
        invariante="I-8",
        nombre="Provenance: exige nivel autorizado >= 3 en AuthorizedValidators",
        fichero="crates/origin-chain-provenance/src/lib.rs",
        original="            ensure!(authorized_level >= 3, Error::<T>::ValidatorTierInsufficient);",
        mutado="            ensure!(authorized_level >= 1, Error::<T>::ValidatorTierInsufficient);",
        comando=[
            "cargo", "test", "--locked", "--offline",
            "-p", "origin-chain-provenance", "--lib",
            "--", "registered_but_low_level_rejected", "--nocapture",
        ],
    ),
    Mutante(
        codigo="M_I9",
        invariante="I-9",
        nombre="BaseCallFilter bloquea Session::purge_keys para orígenes firmados",
        fichero="crates/origin-chain-runtime/src/configs.rs",
        original=(
            "        !matches!(\n"
            "            call,\n"
            "            crate::RuntimeCall::Session(pallet_session::Call::purge_keys { .. })\n"
            "        )"
        ),
        mutado="        let _ = call; true",
        comando=[
            "cargo", "test", "--locked", "--offline",
            "-p", "origin-chain-runtime", "--lib",
            "--", "genesis_config_presets::tests::el_runtime_filtra_purge_keys_y_nada_mas_de_la_sesion", "--exact", "--nocapture",
        ],
    ),
    Mutante(
        codigo="M_I10",
        invariante="I-10",
        nombre="Generador/verificador de génesis rechaza llaves débiles o de desarrollo",
        fichero="scripts/testnet/generar_chain_spec.py",
        original="    return len(set(b)) < MINIMO_DE_BYTES_DISTINTOS",
        mutado="    return False",
        comando=[
            "python3", "-m", "unittest", "discover", "-s", "scripts/testnet", "-p", "test_*.py",
        ],
        es_rust=False,
    ),
    Mutante(
        codigo="M_I11",
        invariante="I-11",
        nombre="Migración on_runtime_upgrade de Validators idempotente",
        fichero="crates/origin-chain-validators/src/lib.rs",
        original="            if Validators::<T>::exists() {",
        mutado="            if false && Validators::<T>::exists() {",
        comando=[
            "cargo", "test", "--locked", "--offline",
            "-p", "origin-chain-validators", "--lib",
            "--", "tests::la_migracion_corre_por_el_camino_de_la_cadena_viva", "--exact", "--nocapture",
        ],
    ),
    Mutante(
        codigo="M_I12",
        invariante="I-12",
        nombre="Weights no nulos en ref_time y proof_size en los extrinsics propios",
        fichero="crates/origin-chain-validators/src/weights.rs",
        original=(
            "impl WeightInfo for () {\n"
            "\tfn add_validator() -> Weight {\n"
            "\t\tWeight::from_parts(60_574_000, 0)\n"
            "\t\t\t.saturating_add(Weight::from_parts(0, 5_258))"
        ),
        mutado=(
            "impl WeightInfo for () {\n"
            "\tfn add_validator() -> Weight {\n"
            "\t\tWeight::from_parts(60_574_000, 0)\n"
            "\t\t\t.saturating_add(Weight::from_parts(0, 0))"
        ),
        comando=[
            "cargo", "test", "--locked", "--offline",
            "-p", "origin-chain-validators", "--lib",
            "--", "weights::guard::ningun_weight_declara_proof_size_cero", "--exact", "--nocapture",
        ],
    ),
)


def main() -> int:
    SALIDA_DEFECTO.mkdir(parents=True, exist_ok=True)
    env = os.environ.copy()
    env["CARGO_INCREMENTAL"] = "0"
    env["SKIP_WASM_BUILD"] = "1"
    env["PROTOC"] = "/opt/homebrew/bin/protoc"
    env["PATH"] = f"/opt/homebrew/bin:/usr/local/bin:{env.get('PATH', '')}"

    for m in MUTANTES:
        ruta = RAIZ / m.fichero
        texto_original = ruta.read_text(encoding="utf-8")
        ocurrencias = texto_original.count(m.original)
        if ocurrencias != 1:
            print(f"[ERROR] {m.codigo}: patrón esperado 1 vez en {m.fichero}, hallado {ocurrencias}", file=sys.stderr)
            return 2

    filtro = set(sys.argv[1:])
    resumen_path = SALIDA_DEFECTO / "resumen.json"
    previos = {}
    if resumen_path.exists():
        for item in json.loads(resumen_path.read_text(encoding="utf-8")):
            previos[item["codigo"]] = item

    resultados = []
    todo_ok = True

    for m in MUTANTES:
        if filtro and m.codigo not in filtro and m.codigo in previos:
            item = previos[m.codigo]
            resultados.append(item)
            if not item.get("rojo_en_asercion"):
                todo_ok = False
            continue
        ruta = RAIZ / m.fichero
        texto_original = ruta.read_text(encoding="utf-8")

        t0 = time.monotonic()
        try:
            ruta.write_text(texto_original.replace(m.original, m.mutado, 1), encoding="utf-8")
            proc = subprocess.run(
                m.comando,
                cwd=RAIZ,
                env=env,
                stdout=subprocess.PIPE,
                stderr=subprocess.STDOUT,
                text=True,
                check=False,
            )
            salida = proc.stdout
            rc = proc.returncode
        finally:
            ruta.write_text(texto_original, encoding="utf-8")
        dt = round(time.monotonic() - t0, 2)

        log_path = SALIDA_DEFECTO / f"{m.codigo}.log"
        log_path.write_text(salida, encoding="utf-8")

        if m.es_rust:
            rojo_en_asercion = (
                rc == 101
                and "panicked at" in salida
                and "test result: FAILED" in salida
                and "error[E" not in salida
                and "could not compile" not in salida
            )
        else:
            rojo_en_asercion = (
                rc != 0
                and "FAILED (" in salida
                and "AssertionError" in salida
            )

        estado = "MATADO_EN_ASERCION" if rojo_en_asercion else "FALLO_CONTRAFACTUAL"
        print(f"[{m.codigo}] ({m.invariante}) {estado} rc={rc} dt={dt}s -> {m.nombre}", flush=True)
        if not rojo_en_asercion:
            todo_ok = False

        resultados.append({
            "codigo": m.codigo,
            "invariante": m.invariante,
            "nombre": m.nombre,
            "fichero": m.fichero,
            "rc": rc,
            "segundos": dt,
            "rojo_en_asercion": rojo_en_asercion,
            "log": str(log_path),
        })

    (SALIDA_DEFECTO / "resumen.json").write_text(
        json.dumps(resultados, indent=2, ensure_ascii=False) + "\n",
        encoding="utf-8",
    )
    return 0 if todo_ok else 1


if __name__ == "__main__":
    sys.exit(main())
