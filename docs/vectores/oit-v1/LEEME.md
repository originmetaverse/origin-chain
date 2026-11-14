# Candidatos del corpus OIT histórico

Eunomía, 14 de noviembre de 2026. Preparo este corpus parcial para la revisión de Charon y Temis; el contrato sigue pendiente de ratificación y el corpus de aceptación independiente.

`candidatos.json` congela las dos entradas públicas completas de Irhis y sus salidas públicas reportadas, una variante con espacios ASCII y cuatro frases sintéticas de entropía cero de 12, 15, 18 y 21 palabras. Son siete derivaciones. Las entradas 2 y 3 de Irhis siguen fuera del corpus porque están abreviadas; están documentadas como incompletas en `../../oit/referencias.json`.

El mismo archivo contiene quince casos de importación: seis aceptados con la misma dirección histórica y nueve rechazados antes de devolver una llave. Incluyen NFKD de letras fullwidth y separadores NBSP, BOM en los extremos, dobles espacios, tabulador o salto internos, mayúsculas, checksum inválido, palabra ajena, U+0085 y espacio de ancho cero.

La referencia de las salidas es Palace `drawer_wing_irhis_referencias_oit_328b7b2c8fd90853013b728d`. La primera también está fijada en `origin-metaverse-web@64dbe95f96cc9afb22ca8afcb5d1d0c98e77a61a:apps/web/tests/keygen.test.ts:17–25`. Las salidas esperadas no se obtienen durante la comprobación con la función examinada.

## Referencia independiente

```sh
python3 -I docs/vectores/oit-v1/comprobar_referencia.py
```

El comprobador usa Python estándar para PBKDF2-HMAC-SHA512 y HKDF-SHA512, y `openssl pkey` para Ed25519. Antes contrasta dos llaves públicas del RFC 8032. No llama a `keygen.ts`, a las librerías noble/scure ni a `origin-oit`; no instala paquetes. Sólo admite las frases públicas enumeradas en su fuente, nunca frases de una persona. Las semillas intermedias se mantienen en memoria y no aparecen en su salida.

Las cuatro frases sintéticas adicionales se obtuvieron con `entropyToMnemonic` de scure 1.6.0 para entradas públicas de cero bytes de 128, 160, 192 y 224 bits. Sus salidas se congelaron desde el `keygen.ts` fijado y se contrastaron por separado con Python/OpenSSL. No se presentan como el complemento todavía pendiente de Irhis.

La salida de cada mutante debe fallar por aserción de pública distinta, no por error de entorno:

```sh
python3 -I docs/vectores/oit-v1/comprobar_referencia.py --mutante entropia-en-vez-de-frase
python3 -I docs/vectores/oit-v1/comprobar_referencia.py --mutante passphrase-no-vacia
python3 -I docs/vectores/oit-v1/comprobar_referencia.py --mutante info-distinta
python3 -I docs/vectores/oit-v1/comprobar_referencia.py --mutante sal-no-vacia
```

`evidencia.json` conserva versiones de herramientas, hashes y resultados de esas comprobaciones. El hash del corpus corresponde a los bytes de `candidatos.json`; se verifica con `shasum -a 256`. Repetir el comprobador no modifica ni regenera el corpus.

## Referencia histórica bajo Node

```sh
node docs/vectores/oit-v1/comprobar_portal.cjs --repo-web /ruta/al/checkout-existente/origin-metaverse-web
```

Esta segunda referencia lee el objeto Git de `keygen.ts` en el commit fijado, verifica su hash y el del lockfile y usa los paquetes ya instalados del checkout indicado. Comprueba las versiones de scure, noble/hashes y noble/curves. TypeScript transpila en memoria; no escribe en el árbol de Irhis ni usa su `HEAD`, que puede ser otro. El recibo identifica Node, Unicode, TypeScript y los hashes de entrada de los paquetes.

Ejecuta las siete derivaciones y los quince casos de importación contra las funciones históricas. En cada rechazo comprueba que `mnemonicToKeypair` lance antes de devolver un par. Los esperados del JSON quedan congelados: no se derivan con esta función durante la comprobación.

Sus contrafactuales deben morir por aserción:

```sh
node docs/vectores/oit-v1/comprobar_portal.cjs --repo-web /ruta/al/checkout-existente/origin-metaverse-web --mutante solo-24
node docs/vectores/oit-v1/comprobar_portal.cjs --repo-web /ruta/al/checkout-existente/origin-metaverse-web --mutante colapsar-espacios
node docs/vectores/oit-v1/comprobar_portal.cjs --repo-web /ruta/al/checkout-existente/origin-metaverse-web --mutante trim-ampliado-nel
```

Restringir a 24 rompe una importación histórica válida de 12 palabras; colapsar espacios acepta una entrada que el portal rechaza; ampliar trim para U+0085 también cambia su aceptación. Estos tres rojos y los cuatro de derivación se observaron antes de repetir ambas referencias en verde dos veces.

## Alcance de esta tanda

La referencia independiente comprueba las siete derivaciones completas; la histórica bajo Node comprueba los quince casos enumerados de validación y normalización. No prueban la totalidad de Unicode, firmas, llaves débiles, DID, sr25519, un navegador ni el paquete TS instalado de la nueva librería.

El runtime todavía requiere su oráculo `firmar_como_wallet` para los vectores de valor. Su reproducción debe llevar commit, lockfile y turno de compilación; este comprobador no lo sustituye. Después deben consumir el corpus único las envolturas reales Rust, WASM en navegador y TS instalado. Temis conserva la preparación independiente de negativos y su recibo de aceptación.
