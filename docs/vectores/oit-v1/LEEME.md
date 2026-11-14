# Candidatos del corpus OIT histórico

Eunomía, 14 de noviembre de 2026. Preparo este corpus parcial para la revisión de Charon y Temis; el contrato sigue pendiente de ratificación y el corpus de aceptación independiente.

`candidatos.json` congela las dos entradas públicas completas de Irhis y sus salidas públicas reportadas. Añade una variante con espacios ASCII en los extremos. Las entradas 2 y 3 de su nota siguen fuera del corpus porque están abreviadas; están documentadas como incompletas en `../../oit/referencias.json`.

La referencia de las salidas es Palace `drawer_wing_irhis_referencias_oit_328b7b2c8fd90853013b728d`. La primera también está fijada en `origin-metaverse-web@64dbe95f96cc9afb22ca8afcb5d1d0c98e77a61a:apps/web/tests/keygen.test.ts:17–25`. Las salidas esperadas no se obtienen durante la comprobación con la función examinada.

## Referencia independiente

```sh
python3 -I docs/vectores/oit-v1/comprobar_referencia.py
```

El comprobador usa Python estándar para PBKDF2-HMAC-SHA512 y HKDF-SHA512, y `openssl pkey` para Ed25519. Antes contrasta dos llaves públicas del RFC 8032. No llama a `keygen.ts`, a las librerías noble/scure ni a `origin-oit`; no instala paquetes. Sólo admite las dos frases públicas enumeradas en su fuente, nunca frases de una persona. Las semillas intermedias se mantienen en memoria y no aparecen en su salida.

La salida de cada mutante debe fallar por aserción de pública distinta, no por error de entorno:

```sh
python3 -I docs/vectores/oit-v1/comprobar_referencia.py --mutante entropia-en-vez-de-frase
python3 -I docs/vectores/oit-v1/comprobar_referencia.py --mutante passphrase-no-vacia
python3 -I docs/vectores/oit-v1/comprobar_referencia.py --mutante info-distinta
python3 -I docs/vectores/oit-v1/comprobar_referencia.py --mutante sal-no-vacia
```

`evidencia.json` conserva versiones de herramientas, hashes y resultados de esas comprobaciones. El hash del corpus corresponde a los bytes de `candidatos.json`; se verifica con `shasum -a 256`. Repetir el comprobador no modifica ni regenera el corpus.

## Alcance de esta tanda

La coincidencia independiente comprueba los parámetros de derivación de esas dos entradas y la variante de espacios U+0020. No comprueba un validador BIP39, el conjunto completo de trim ECMAScript o NFKD, firmas, llaves débiles, DID, sr25519 ni una envoltura del producto.

El runtime todavía requiere su oráculo `firmar_como_wallet` para los vectores de valor. Su reproducción debe llevar commit, lockfile y turno de compilación; este comprobador no lo sustituye. Después deben consumir el corpus único las envolturas reales Rust, WASM en navegador y TS instalado. Temis conserva la preparación independiente de negativos y su recibo de aceptación.
