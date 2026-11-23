#!/usr/bin/env bash
# Cobertura de los tests de uno o varios paquetes de la cadena, con cargo-llvm-cov.
#
#   ORIGIN_AUDITORIA_DIR=/ruta/fuera/del/repo scripts/auditoria/cobertura.sh <paquete> [<paquete>...] [-- opciones de cargo llvm-cov]
#
# Ejemplos:
#   scripts/auditoria/cobertura.sh origin-identity-core
#   scripts/auditoria/cobertura.sh origin-identity-core origin-oit
#   scripts/auditoria/cobertura.sh origin-chain-fees -- --html
#
# Sin opciones imprime la tabla resumen. Compila en $ORIGIN_AUDITORIA_DIR/cobertura-target,
# aparte de tu target de siempre: una compilación instrumentada no sirve para nada más.
#
# CÓMO LEER LA CIFRA
#
# La cobertura dice qué líneas se EJECUTAN en los tests, no que alguien compruebe su
# resultado. El 2026-11-23 origin-identity-core y origin-oit daban juntos un 98 % de
# líneas y, aun así, cambiar is_small_order_account_id por false no rompía ningún test.
# Eso lo ve mutantes.sh. Y un paquete medido solo sólo cuenta SUS tests: el mismo núcleo,
# sin origin-oit al lado, daba un 0 %.
#
# Requiere el componente llvm-tools de la toolchain del repo (rustup component add llvm-tools).
set -euo pipefail

if [ "$#" -lt 1 ]; then
    sed -n '2,12p' "$0" | sed 's/^# \{0,1\}//'
    exit 64
fi

: "${ORIGIN_AUDITORIA_DIR:?pon ORIGIN_AUDITORIA_DIR en un directorio tuyo fuera del repo, con sitio para compilar}"
case "$ORIGIN_AUDITORIA_DIR" in
    /*) ;;
    *) echo "ORIGIN_AUDITORIA_DIR tiene que ser una ruta absoluta: $ORIGIN_AUDITORIA_DIR" >&2; exit 64 ;;
esac

command -v cargo-llvm-cov >/dev/null 2>&1 || {
    echo "falta cargo-llvm-cov: cargo install --locked cargo-llvm-cov (pide permiso para la descarga)" >&2
    exit 69
}

paquetes=()
while [ "$#" -gt 0 ]; do
    if [ "$1" = "--" ]; then
        shift
        break
    fi
    paquetes+=(-p "$1")
    shift
done
if [ "${#paquetes[@]}" -eq 0 ]; then
    echo "falta al menos un paquete" >&2
    exit 64
fi
if [ "$#" -eq 0 ]; then
    set -- --summary-only
fi

raiz="$(git rev-parse --show-toplevel)"
mkdir -p "${ORIGIN_AUDITORIA_DIR}/cobertura-target"
cd "$raiz"
CARGO_TARGET_DIR="${ORIGIN_AUDITORIA_DIR}/cobertura-target" \
    exec cargo llvm-cov "${paquetes[@]}" "$@"
