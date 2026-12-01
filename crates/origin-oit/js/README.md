# @origin/oit

Paquete ESM con tipos TypeScript para crear una frase de 24 palabras y derivar los tres identificadores públicos de una OIT. El paquete obtiene la entropía del Web Crypto local y llama al núcleo Rust compilado a WASM.

```js
import { loadOit, OitError } from "@origin/oit";

const oit = await loadOit();
try {
  const mnemonic = oit.generateMnemonic();
  // La ceremonia local gestiona la frase, su respaldo y el consentimiento.
  const { portalAddress, birthDid, valueAccount } = oit.inspectMnemonic(mnemonic);
} catch (error) {
  if (error instanceof OitError && error.code === "entropy_unavailable") {
    // Mostrar el fallo. La persona puede volver a intentar la operación.
  } else {
    throw error;
  }
}
```

Desde alfa.2, llama a `generateMnemonic()` sin argumentos. Si Web Crypto falla o entrega sólo ceros, la generación termina con `entropy_unavailable`. Sirve `origin_oit.wasm` al lado del ESM para conservar su URL. `loadOit({ wasm })` admite los bytes de la misma compilación para hosts que gestionen el recurso de forma explícita.

El llamador decide cuánto vive la frase y evita registrarla, persistirla en claro o transmitirla. La biblioteca limpia los búferes temporales. Las cadenas JavaScript son inmutables y su vida depende del llamador y del recolector. La cuenta de valor corresponde al perfil base sin ruta.

## Firma de autoría

La ceremonia obtiene el informe canónico de Galatea, comprueba el origen real
del solicitante, resuelve la autoridad OIT vigente y pide confirmación del
informe exacto. Tras desbloquear localmente la frase, llama a
signAvatarAuthorship(mnemonic, challenge, reportBytes, context). El reto es
el cuerpo del perfil origin-oit/avatar-autoria/v1. El contexto aporta el
origen aprobado, el reloj en segundos y el DID, llave y generación vigentes
obtenidos de forma independiente del reto. Se devuelve una firma Ed25519 de
64 bytes. La API puede firmar si la frase aún deriva la autoridad vigente.
El portal vuelve a comprobar la actualidad, verifica la firma y consume el
reto en la transacción que registra la declaración.

## Construcción y empaquetado

Desde la raíz del repositorio, con Rust 1.88.0, el target de Rust `wasm32-unknown-unknown` y la caché Cargo del lock. Elige dos directorios nuevos en el disco de compilación.

```sh
node crates/origin-oit/js/build-wasm.mjs "$TARGET_A"
node crates/origin-oit/js/build-wasm.mjs "$TARGET_B"
wasm_a="$TARGET_A/wasm32-unknown-unknown/release/origin_oit.wasm"
wasm_b="$TARGET_B/wasm32-unknown-unknown/release/origin_oit.wasm"
cmp "$wasm_a" "$wasm_b"
node crates/origin-oit/js/pack.mjs "$wasm_a" "$ENTREGAS"
npm install --offline --ignore-scripts "$ENTREGAS/origin-oit-0.1.0-alpha.4.tgz"
```

Para fijar una versión nueva, registra en `provenance.json` el tamaño y SHA-256 después de comparar las dos construcciones. El empaquetador coteja ambos valores con `provenance.json`. La única ABI del paquete es `cabi` en `crates/origin-oit/src/cabi.rs`. El feature Rust `wasm` conserva la interfaz de wasm-bindgen para experimentos fuera del paquete.

## Verificación de la puerta, sin navegador

```sh
node crates/origin-oit/js/tests/node.mjs "$wasm_a" "$CONSUMIDOR/node_modules/@origin/oit"
```

Comprueba que el módulo no importa nada y exporta sólo la C ABI, que el binario no lleva rutas de la máquina que lo compiló, el corpus histórico a través de `index.js`, los códigos de error de la puerta, los fallos de entropía, y que después de cada llamada no queda ni la frase ni la entropía en la memoria lineal. Es la única prueba que ve `cabi.rs`: la suite nativa no lo compila. Para comprobar que sabe fallar, altera `cabi.rs` (por ejemplo, vacía `oit_clear`), reconstruye en un directorio aparte y ejecútala con `OIT_MUTANTE=1`.

Desde alfa.3, `build-wasm.mjs` sustituye también la ruta local del toolchain por `/rustc/<commit>`. El WASM de alfa.2 llevaba siete veces el directorio personal de quien lo compiló.

## Verificación en navegador

Instala el tarball en un consumidor vacío y ejecuta la prueba con una copia local del prototipo de Irhis. Playwright, Chromium y el oráculo BLAKE3 son herramientas de prueba.

```sh
node crates/origin-oit/js/tests/browser.mjs "$IRHIS_LAB" "$CONSUMIDOR/node_modules/@origin/oit" \
  "$PLAYWRIGHT_ESM" "$BROWSER" "$NOBLE_BLAKE3"
```

La suite coteja el corpus dorado y reproduce los dos recorridos de alta y los fallos de Web Crypto. Con `OIT_MUTATE_PORTAL=1` debe fallar en el vector de Irhis-1.
