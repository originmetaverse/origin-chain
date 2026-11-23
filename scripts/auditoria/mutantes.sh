#!/usr/bin/env bash
# Prueba de mutantes de UN paquete de la cadena, con cargo-mutants.
#
#   ORIGIN_AUDITORIA_DIR=/ruta/fuera/del/repo scripts/auditoria/mutantes.sh <paquete> [opciones de cargo mutants]
#
# Ejemplos:
#   scripts/auditoria/mutantes.sh origin-identity-core
#   scripts/auditoria/mutantes.sh origin-chain-fees --file crates/origin-chain-fees/src/lib.rs
#   scripts/auditoria/mutantes.sh origin-identity-core --list        (sólo los enumera)
#
# Sale con el código de cargo mutants: 0 = todos cazados; 2 = alguno sobrevivió;
# 3 = alguno agotó el tiempo; 4 = los tests ya fallaban sin mutar nada.
#
# POR QUÉ NO LLAMAR A cargo mutants A MANO
#
# cargo-mutants copia el árbol a un directorio temporal y compila ahí cada mutante. Si
# CARGO_TARGET_DIR está puesto, la copia y tu árbol real comparten los artefactos, y cargo
# los distingue por fecha, no por contenido. Medido el 2026-11-23 con cargo-mutants 27.1.0
# y rustc 1.88.0: después de una corrida, cargo test en el árbol REAL enlazó la biblioteca
# del último mutante y dio dos rojos que no existían; con un target limpio, 7 de 7.
# Con -j 2 es peor: dos mutantes escriben el mismo binario de test.
#
# Por eso este guion:
#   1. quita CARGO_TARGET_DIR, y así cada copia compila en su propio target;
#   2. manda las copias a $ORIGIN_AUDITORIA_DIR/tmp (un pallet entero ocupa varios GB:
#      que no caigan en el disco interno);
#   3. deja el informe fuera del repo, en $ORIGIN_AUDITORIA_DIR/mutantes/<paquete>-<commit>.
#
# Una corrida por spec y por pallet, en tu turno de compilación. No es una campaña.
set -euo pipefail

if [ "$#" -lt 1 ]; then
    sed -n '2,13p' "$0" | sed 's/^# \{0,1\}//'
    exit 64
fi
paquete="$1"
shift

: "${ORIGIN_AUDITORIA_DIR:?pon ORIGIN_AUDITORIA_DIR en un directorio tuyo fuera del repo, con sitio para compilar}"
case "$ORIGIN_AUDITORIA_DIR" in
    /*) ;;
    *) echo "ORIGIN_AUDITORIA_DIR tiene que ser una ruta absoluta: $ORIGIN_AUDITORIA_DIR" >&2; exit 64 ;;
esac

raiz="$(git rev-parse --show-toplevel)"
case "${ORIGIN_AUDITORIA_DIR}/" in
    "${raiz}/"*) echo "ORIGIN_AUDITORIA_DIR está dentro del repo (${raiz}): cargo-mutants se copiaría a sí mismo" >&2; exit 64 ;;
esac

command -v cargo-mutants >/dev/null 2>&1 || {
    echo "falta cargo-mutants: cargo install --locked cargo-mutants (pide permiso para la descarga)" >&2
    exit 69
}

commit="$(git -C "$raiz" rev-parse --short=12 HEAD)"
if [ -n "$(git -C "$raiz" status --porcelain)" ]; then
    commit="${commit}-sucio"
fi
salida="${ORIGIN_AUDITORIA_DIR}/mutantes/${paquete}-${commit}"
mkdir -p "${ORIGIN_AUDITORIA_DIR}/tmp" "$salida"

if [ -n "${CARGO_TARGET_DIR:-}" ]; then
    echo "aviso: ignoro CARGO_TARGET_DIR=${CARGO_TARGET_DIR} (lee la cabecera de este guion)" >&2
fi

cd "$raiz"
set +e
env -u CARGO_TARGET_DIR TMPDIR="${ORIGIN_AUDITORIA_DIR}/tmp" \
    cargo mutants -p "$paquete" --no-shuffle -o "$salida" "$@"
codigo=$?
set -e

echo "informe: ${salida}/mutants.out (código ${codigo})" >&2
exit "$codigo"
