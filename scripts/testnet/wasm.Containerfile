# El entorno fijo en el que se construye el WASM del runtime de Origin Chain.
#
# Por qué (Charon, 1-dic-2026): el WASM sale idéntico byte a byte si se construye en las MISMAS rutas
# absolutas, y distinto si cambian. Medido en el Debian de la casa: misma carpeta, desde cero, dos veces el
# mismo sha256; otra carpeta, otro sha256, aunque las rutas visibles se normalicen. Cargo mete la ruta absoluta
# de los crates de la cadena en el hash de los símbolos, porque el wasm-builder compila en un proyecto aparte
# que los ve como dependencias externas; con otros nombres, el compilador ordena el código de otra manera.
# Este contenedor fija las rutas en todas las máquinas: el repo en /build, cargo en /cargo y la compilación
# en /target. Es lo mismo que hace srtool de Parity.
#
# La imagen base va fijada por su huella: cambiarla cambia el WASM.
FROM docker.io/library/rust:1.88.0-bookworm@sha256:4727898c104ecd2e22d780925832502faee9fe4e70581b8572af081370b315a0

# Los componentes y destinos que pide rust-toolchain.toml, más wasm32v1-none, que usa el wasm-builder.
RUN rustup component add rust-src clippy rustfmt llvm-tools rust-analyzer \
 && rustup target add wasm32v1-none wasm32-unknown-unknown \
 && if ! command -v git >/dev/null || ! command -v g++ >/dev/null; then \
      apt-get update && apt-get install -y --no-install-recommends git g++ && rm -rf /var/lib/apt/lists/*; \
    fi

# El repo se monta de sólo lectura: git no debe intentar escribir su índice, y el dueño del árbol montado es otro.
ENV CARGO_HOME=/cargo CARGO_TARGET_DIR=/target CARGO_NET_OFFLINE=true GIT_OPTIONAL_LOCKS=0 \
    GIT_CONFIG_COUNT=1 GIT_CONFIG_KEY_0=safe.directory GIT_CONFIG_VALUE_0=*
WORKDIR /build
