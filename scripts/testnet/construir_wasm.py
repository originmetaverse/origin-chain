#!/usr/bin/env python3
"""Construye el WASM del runtime y se niega a entregar uno viejo.

    python3 scripts/testnet/construir_wasm.py <carpeta-de-salida>
    python3 scripts/testnet/construir_wasm.py --verificar-raw <wasm> <inicio-del-build-epoch>

Por qué existe (Charon, 14-nov): sin `--features wasm-build`, el build.rs del runtime no hace nada a
propósito y en `wbuild/` queda el WASM de la última vez, con su fecha antigua. Pasó con la spec 20
(6b267d80) y otra vez el 14-nov con la spec 24. La guarda de entonces vivía en `spec21/construir.sh`,
fuera del repo, y se borró con esa carpeta. Ahora vive aquí.

Entrega el WASM sólo si:
  1. su sección `runtime_version` dice el `spec_version` que declara `crates/origin-chain-runtime/src/lib.rs`;
  2. se escribió DURANTE esta ejecución. Con FORCE_WASM_BUILD a un valor nuevo, cargo vuelve a correr el
     build.rs y el wasm-builder reescribe siempre compact.wasm y compact.compressed.wasm
     (substrate-wasm-builder 26.0.1, wasm_project.rs: compact_wasm y try_compress_blob).
     No se compara con la fecha de las fuentes: un git checkout las reescribe sin cambiar nada y da un
     falso rojo (medido el 14-nov), y git archive las pone en el pasado y da un falso verde.
Escribe `<salida>/origin_chain_runtime_spec<N>_<commit>.compact.compressed.wasm` y su SHA256SUMS.
"""
import hashlib, os, re, shutil, subprocess, sys, time

RAIZ = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
LIB = os.path.join(RAIZ, "crates", "origin-chain-runtime", "src", "lib.rs")
LLVM = "/opt/homebrew/opt/llvm/bin"


class Viejo(Exception):
    pass


def spec_declarada(lib=LIB):
    m = re.findall(r"^\s*spec_version:\s*(\d+),", open(lib).read(), re.M)
    if len(m) != 1:
        raise Viejo(f"{lib}: se esperaba un solo spec_version, hay {len(m)}")
    return int(m[0])


def _leb(b, i):
    r = s = 0
    while True:
        x = b[i]
        i += 1
        r |= (x & 0x7F) << s
        s += 7
        if x < 0x80:
            return r, i


def version_del_wasm(b):
    """(spec_name, spec_version) de la sección personalizada `runtime_version` de un WASM sin comprimir."""
    if b[:4] != b"\0asm":
        raise Viejo("no es un módulo WASM sin comprimir")
    i = 8
    while i < len(b):
        sid = b[i]
        n, i = _leb(b, i + 1)
        fin = i + n
        if sid == 0:
            ln, j = _leb(b, i)
            if b[j:j + ln] == b"runtime_version":
                k = j + ln
                largo = b[k] >> 2                      # compact de un byte: los nombres son cortos
                nombre = b[k + 1:k + 1 + largo]
                k += 1 + largo
                k += 1 + (b[k] >> 2)                   # impl_name
                return nombre.decode(), int.from_bytes(b[k + 4:k + 8], "little")
        i = fin
    raise Viejo("el WASM no tiene sección runtime_version")


def comprobar(wasms, esperada, desde):
    """La guarda: lanza Viejo si algún WASM no lo escribió esta ejecución o no es de la spec declarada.
    `wasms` = (compact.wasm, compact.compressed.wasm); la versión se lee del primero, sin comprimir."""
    for w in wasms:
        escrito_en_el_build(w, desde)
    return comprobar_version(wasms[0], esperada)


def escrito_en_el_build(wasm, desde):
    if os.path.getmtime(wasm) < desde:
        raise Viejo(f"{wasm} no lo escribió este build: es de antes (¿falta --features wasm-build "
                    "o no corrió el wasm-builder?)")


def comprobar_version(wasm, esperada):
    with open(wasm, "rb") as f:
        nombre, spec = version_del_wasm(f.read())
    if nombre != "origin-chain" or spec != esperada:
        raise Viejo(f"{wasm} dice {nombre} spec {spec}; lib.rs declara origin-chain spec {esperada}")
    return spec


def main(salida):
    objetivo = os.environ.get("CARGO_TARGET_DIR") or os.path.join(RAIZ, "target")
    # Un segundo de margen hacia atrás: la fecha de un fichero se redondea según el sistema de ficheros.
    desde = time.time() - 1
    env = dict(os.environ, WASM_BUILD_STD="0", WASM_BUILD_WORKSPACE_HINT=RAIZ, FORCE_WASM_BUILD=repr(desde),
               CC_wasm32v1_none=f"{LLVM}/clang", AR_wasm32v1_none=f"{LLVM}/llvm-ar")
    subprocess.run(["cargo", "build", "--release", "--locked", "--offline", "-p", "origin-chain-runtime",
                    "--features", "wasm-build"], cwd=RAIZ, env=env, check=True)
    wb = os.path.join(objetivo, "release", "wbuild", "origin-chain-runtime")
    plano = os.path.join(wb, "origin_chain_runtime.compact.wasm")
    comprimido = os.path.join(wb, "origin_chain_runtime.compact.compressed.wasm")
    spec = comprobar((plano, comprimido), spec_declarada(), desde)
    commit = subprocess.run(["git", "rev-parse", "--short=7", "HEAD"], cwd=RAIZ, capture_output=True,
                            text=True, check=True).stdout.strip()
    sucio = subprocess.run(["git", "status", "--porcelain", "--", "crates", "Cargo.lock"], cwd=RAIZ,
                           capture_output=True, text=True, check=True).stdout.strip()
    os.makedirs(salida, exist_ok=True)
    destino = os.path.join(salida, f"origin_chain_runtime_spec{spec}_{commit}{'-sucio' if sucio else ''}"
                                   ".compact.compressed.wasm")
    shutil.copy2(comprimido, destino)
    h = hashlib.sha256(open(destino, "rb").read()).hexdigest()
    with open(os.path.join(salida, "SHA256SUMS"), "a") as f:
        f.write(f"{h}  {os.path.basename(destino)}\n")
    print(f"✅ spec {spec} · {destino}\n   sha256 {h}")


if __name__ == "__main__":
    try:
        if len(sys.argv) == 4 and sys.argv[1] == "--verificar-raw":
            wasm, desde = sys.argv[2], float(sys.argv[3])
            escrito_en_el_build(wasm, desde)
            print(f"✅ spec {comprobar_version(wasm, spec_declarada())} · {wasm}")
        elif len(sys.argv) == 2:
            main(sys.argv[1])
        else:
            print(__doc__)
            sys.exit(2)
    except Viejo as e:
        print(f"❌ {e}")
        sys.exit(1)
