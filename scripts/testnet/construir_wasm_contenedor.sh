#!/bin/bash
# Construye el WASM del runtime en un contenedor con rutas fijas, para que cualquier máquina obtenga los mismos
# bytes. Lee el porqué en scripts/testnet/wasm.Containerfile.
#
#   scripts/testnet/construir_wasm_contenedor.sh <carpeta de salida>
#
# Usa podman (o docker si se pone CONTENEDOR=docker). La caché (dependencias y compilación) vive fuera del repo,
# en ORIGIN_WASM_CACHE (por defecto ~/.cache/origin-wasm). Primero baja las dependencias que fija Cargo.lock,
# con red; después compila SIN red (--network=none) con el repo montado de sólo lectura, así que lo que se
# construye es exactamente el árbol que hay en disco.
set -euo pipefail
[ "$#" -eq 1 ] || { sed -n '2,10p' "$0" | sed 's/^# \{0,1\}//'; exit 64; }
C=${CONTENEDOR:-podman}
# Una sola plataforma para todos: en un Mac con chip de Apple, docker la ejecuta emulada y da los mismos bytes.
PLATAFORMA=linux/amd64
RAIZ=$(git -C "$(dirname "$0")" rev-parse --show-toplevel)
CACHE=${ORIGIN_WASM_CACHE:-$HOME/.cache/origin-wasm}
IMAGEN=origin-chain-wasm:1.88.0
SALIDA=$1
mkdir -p "$CACHE/cargo" "$CACHE/target" "$SALIDA"
SALIDA=$(cd "$SALIDA" && pwd)
# En un worktree, .git es un fichero que apunta al directorio git común con una ruta absoluta del anfitrión.
# Se monta ese directorio, de sólo lectura y en la misma ruta, para que git funcione dentro. No entra en el WASM.
GIT_COMUN=$(git -C "$RAIZ" rev-parse --path-format=absolute --git-common-dir)
GIT_EXTRA=()
case "$GIT_COMUN" in
  "$RAIZ"/*) ;;
  *) GIT_EXTRA=(-v "$GIT_COMUN":"$GIT_COMUN":ro) ;;
esac

"$C" build --platform="$PLATAFORMA" -q -t "$IMAGEN" -f "$RAIZ/scripts/testnet/wasm.Containerfile" "$RAIZ/scripts/testnet" >/dev/null
echo "imagen $IMAGEN: $("$C" image inspect "$IMAGEN" --format '{{.Id}}' | cut -c1-19)"

"$C" run --platform="$PLATAFORMA" --rm -e CARGO_NET_OFFLINE=false \
  -v "$RAIZ":/build:ro -v "$CACHE/cargo":/cargo "$IMAGEN" cargo fetch --locked --quiet

"$C" run --platform="$PLATAFORMA" --rm --network=none \
  -v "$RAIZ":/build:ro ${GIT_EXTRA[@]+"${GIT_EXTRA[@]}"} -v "$CACHE/cargo":/cargo -v "$CACHE/target":/target \
  -v "$SALIDA":/salida \
  "$IMAGEN" python3 scripts/testnet/construir_wasm.py /salida
