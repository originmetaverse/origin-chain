#!/usr/bin/env python3
"""Contrafactuales locales y seriales de spec 22; restaura cada fuente incluso al fallar.

No usa red, no añade dependencias, no toca llaves. Requiere el turno de compilación
coordinado y target externo ya montado. Ejemplo desde la raíz de la cadena:
  SDKROOT=... ORIGIN_AUDITORIA_TARGET=/ruta/del/target/externo \
    python3 scripts/auditoria/spec22_mutantes.py --output /ruta/privada
"""

import argparse
import hashlib
import json
import os
from pathlib import Path
import subprocess
import sys


ROOT = Path(__file__).resolve().parents[2]
CASES = [
    ("M1_sin_guarda_finalidad", "crates/origin-chain-validators/src/lib.rs",
     "if T::Finalidad::ocupada(now) {", "if false && T::Finalidad::ocupada(now) {",
     "temis_spec22_secuencias"),
    ("M2_sin_filtro_purge", "crates/origin-chain-runtime/src/configs.rs",
     "!matches!(\n            call,\n            crate::RuntimeCall::Session(pallet_session::Call::purge_keys { .. })\n        )",
     "true", "temis_spec22_el_filtro"),
    ("M3_migracion_sobrescribe", "crates/origin-chain-validators/src/lib.rs",
     "if Validators::<T>::exists() {", "if false && Validators::<T>::exists() {",
     "temis_spec22_executive"),
    ("M4_solo_cuatro_lecturas", "crates/origin-chain-runtime/src/configs.rs",
     "fn lecturas() -> u64 {\n        4\n    }", "fn lecturas() -> u64 {\n        3\n    }",
     "cinco_lecturas"),
    ("M5_stalled_con_cola_vacia", "crates/origin-chain-runtime/src/configs.rs",
     "|| pallet_session::QueuedKeys::<Runtime>::decode_len().unwrap_or(0) == 0",
     "|| false", "con_la_cola_vacia_y_un_forzado_pedido_no_se_rota"),
    ("M6_forzar_cola_vacia", "crates/origin-chain-validators/src/lib.rs",
     "pallet_session::QueuedKeys::<T>::decode_len().unwrap_or(0) > 0,",
     "true || pallet_session::QueuedKeys::<T>::decode_len().unwrap_or(0) > 0,",
     "no_se_fuerza_si_la_rotacion_activaria_una_sesion_vacia"),
]


def run(output, only=None):
    target = ROOT / "target"
    # El target externo se declara: cada hermana compila en el suyo, nunca en el de otra.
    declarado = os.environ.get("ORIGIN_AUDITORIA_TARGET")
    if not declarado:
        raise RuntimeError("declara ORIGIN_AUDITORIA_TARGET con tu target externo; no se modifica nada")
    expected = Path(declarado).resolve()
    if not target.is_symlink() or target.resolve() != expected or not expected.is_dir():
        raise RuntimeError("target/ no es un enlace a ORIGIN_AUDITORIA_TARGET; no se modifica nada")
    output.mkdir(parents=True, exist_ok=True)
    results = []
    for name, filename, old, new, test_filter in CASES:
        if only is not None and name != only:
            continue
        path = ROOT / filename
        original = path.read_bytes()
        source = original.decode()
        if source.count(old) != 1:
            raise RuntimeError(f"{name}: patrón ambiguo o ausente; no se modifica nada")
        log_path = output / f"{name}.log"
        package = "origin-chain-validators" if name.startswith("M6_") else "origin-chain-runtime"
        command = ["cargo", "test", "-p", package, "--locked", "--offline", test_filter,
                   "--", "--nocapture"]
        try:
            path.write_text(source.replace(old, new, 1))
            with log_path.open("wb") as log:
                proc = subprocess.run(command, cwd=ROOT, env=os.environ.copy(), stdout=log,
                                      stderr=subprocess.STDOUT, check=False)
        finally:
            path.write_bytes(original)
        log = log_path.read_text(errors="replace")
        # Un error de compilación o un filtro vacío NO son contrafactuales válidos.
        assertion_red = (proc.returncode != 0 and "panicked at" in log
                         and "test result: FAILED" in log and "assertion" in log
                         and "error[E" not in log)
        result = dict(name=name, source=filename, original_sha256=hashlib.sha256(original).hexdigest(),
                      old=old, new=new, command=command, exit_code=proc.returncode,
                      assertion_red=assertion_red, restored=path.read_bytes() == original)
        results.append(result)
        (output / "mutantes.json").write_text(json.dumps(results, ensure_ascii=False, indent=2) + "\n")
        print(f"{name}: rc={proc.returncode}, rojo_en_asercion={assertion_red}", flush=True)
        if not assertion_red:
            return 1
    return 0


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--output", type=Path, required=True)
    parser.add_argument("--only", choices=[case[0] for case in CASES])
    args = parser.parse_args()
    sys.exit(run(args.output.resolve(), args.only))
