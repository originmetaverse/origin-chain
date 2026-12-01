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


def rutas_normalizadas(objetivo):
    """Los --remap-path-prefix que quitan del WASM las rutas de la máquina que compila.

    Por qué (Charon, 1-dic-2026): el WASM de la spec 24 que corre en la rp1 (bf8038f9…) lleva 399 rutas
    absolutas del Mac que lo compiló (/Users/<usuario>/.cargo/registry/…, /Users/<usuario>/.rustup/…, el
    repo). Rust las escribe en los mensajes de pánico. Así ninguna otra máquina puede reproducir el WASM byte
    a byte (L-15), y el nombre de usuario viaja en el código de la cadena. Es lo mismo que se arregló en la
    alfa.3 de origin-oit.
    Se normalizan cinco prefijos: el repo, el registro y los checkouts git de cargo, las fuentes de la
    librería estándar (como hace rustc con /rustc/<commit>) y la carpeta de compilación. ORIGIN_WASM_SIN_REMAP=1
    construye como antes, para reproducir un WASM viejo en la misma máquina."""
    if os.environ.get("ORIGIN_WASM_SIN_REMAP") == "1":
        return []
    rustc = lambda *a: subprocess.run(["rustc", *a], cwd=RAIZ, capture_output=True, text=True,
                                      check=True).stdout
    sysroot = rustc("--print", "sysroot").strip()
    commit = re.search(r"^commit-hash: ([0-9a-f]{40})$", rustc("-vV"), re.M).group(1)
    cargo = os.environ.get("CARGO_HOME") or os.path.join(os.path.expanduser("~"), ".cargo")
    pares = [(RAIZ, "/build"), (os.path.join(cargo, "registry", "src"), "/cargo/registry/src"),
             (os.path.join(cargo, "git", "checkouts"), "/cargo/git/checkouts"),
             (os.path.join(sysroot, "lib", "rustlib", "src", "rust"), f"/rustc/{commit}"),
             (os.path.abspath(objetivo), "/target")]
    pares = [(os.path.realpath(o), d) for o, d in pares]
    for origen, _ in pares:
        if " " in origen:
            raise Viejo(f"una ruta con espacios no cabe en WASM_BUILD_RUSTFLAGS: {origen}")
    # Dentro del contenedor de rutas fijas (wasm.Containerfile) el repo YA es /build y cargo YA es /cargo: esos
    # pares no cambian nada y su ruta no es de la máquina. Sólo cuenta como fuga una ruta que se renombra.
    return [(f"--remap-path-prefix={o}={d}", o if o != d else None) for o, d in pares]


def main(salida):
    objetivo = os.environ.get("CARGO_TARGET_DIR") or os.path.join(RAIZ, "target")
    # Un segundo de margen hacia atrás: la fecha de un fichero se redondea según el sistema de ficheros.
    desde = time.time() - 1
    env = dict(os.environ, WASM_BUILD_STD="0", WASM_BUILD_WORKSPACE_HINT=RAIZ, FORCE_WASM_BUILD=repr(desde))
    remap = rutas_normalizadas(objetivo)
    if remap:
        env["WASM_BUILD_RUSTFLAGS"] = " ".join(filter(None, [os.environ.get("WASM_BUILD_RUSTFLAGS", ""),
                                                            *(bandera for bandera, _ in remap)]))
    # En el Mac, el clang de Apple no tiene el destino wasm: se usa el de Homebrew. En Linux, el del sistema.
    if os.path.isdir(LLVM):
        env.update(CC_wasm32v1_none=f"{LLVM}/clang", AR_wasm32v1_none=f"{LLVM}/llvm-ar")
    subprocess.run(["cargo", "build", "--release", "--locked", "--offline", "-p", "origin-chain-runtime",
                    "--features", "wasm-build"], cwd=RAIZ, env=env, check=True)
    wb = os.path.join(objetivo, "release", "wbuild", "origin-chain-runtime")
    plano = os.path.join(wb, "origin_chain_runtime.compact.wasm")
    comprimido = os.path.join(wb, "origin_chain_runtime.compact.compressed.wasm")
    spec = comprobar((plano, comprimido), spec_declarada(), desde)
    # La guarda de rutas va ANTES de entregar nada: un WASM con rutas de la máquina no sale de aquí.
    plano_bytes = open(plano, "rb").read()
    fugas = sorted({m.decode() for m in re.findall(rb"/(?:Users|home)/[A-Za-z0-9._-]+/", plano_bytes)}
                   | {origen for _, origen in remap if origen and origen.encode() in plano_bytes})
    if remap and fugas:
        raise Viejo(f"el WASM aún lleva rutas de esta máquina: {', '.join(fugas)}")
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
    print(f"✅ spec {spec} · {destino}\n   sha256 {h}"
          f"\n   rutas: {'normalizadas, ninguna de la máquina' if remap else 'SIN normalizar (ORIGIN_WASM_SIN_REMAP=1)'}")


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
