# Candidatos del corpus OIT histórico

Eunomía, 15 de noviembre de 2026. Preparo este corpus para la revisión de Charon y Temis: Charon ratificó §2–§7 con R1–R5 y verificará el hash del texto enmendado; el corpus sigue pendiente de aceptación independiente.

`candidatos.json` congela las cuatro entradas públicas completas de Irhis, una variante con espacios ASCII y cuatro frases sintéticas de entropía cero de 12, 15, 18 y 21 palabras. Son nueve derivaciones OIT. Irhis completó las entradas 2 y 3 en su prueba persistente `16e74911c7e066c504fe55e208b704c2d469c207:apps/web/tests/keygen-vectores-oit.test.ts`, SHA256 `b43671b048d33e2ac1098b675209e5818b54f0e757c51168d324a83797956ba3`, contrastado en el objeto Git.

El mismo archivo contiene quince casos de importación: seis aceptados con la misma dirección histórica y nueve rechazados antes de devolver una llave. Incluyen NFKD de letras fullwidth y separadores NBSP, BOM en los extremos, dobles espacios, tabulador o salto internos, mayúsculas, checksum inválido, palabra ajena, U+0085 y espacio de ancho cero.

La referencia completa es Palace `drawer_wing_irhis_referencias_oit_a28c39b6bcdfff13be714ee5`. La primera también está fijada en `origin-metaverse-web@64dbe95f96cc9afb22ca8afcb5d1d0c98e77a61a:apps/web/tests/keygen.test.ts:17–25`. Las salidas esperadas no se obtienen durante la comprobación con la función examinada.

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

Ejecuta las nueve derivaciones y los quince casos de importación contra las funciones históricas. En cada rechazo comprueba que `mnemonicToKeypair` lance antes de devolver un par. Los esperados del JSON quedan congelados: no se derivan con esta función durante la comprobación.

Sus contrafactuales deben morir por aserción:

```sh
node docs/vectores/oit-v1/comprobar_portal.cjs --repo-web /ruta/al/checkout-existente/origin-metaverse-web --mutante solo-24
node docs/vectores/oit-v1/comprobar_portal.cjs --repo-web /ruta/al/checkout-existente/origin-metaverse-web --mutante colapsar-espacios
node docs/vectores/oit-v1/comprobar_portal.cjs --repo-web /ruta/al/checkout-existente/origin-metaverse-web --mutante trim-ampliado-nel
```

Restringir a 24 rompe una importación histórica válida de 12 palabras; colapsar espacios acepta una entrada que el portal rechaza; ampliar trim para U+0085 también cambia su aceptación.

## Oráculo Rust existente y puerta común R1

```sh
python3 -I docs/vectores/oit-v1/comprobar_valor.py --repo-web /ruta/al/checkout-existente/origin-metaverse-web --oraculo /ruta/al/binario/firmar_como_wallet
```

El binario de referencia es el que Pistis identificó en `drawer_wing_eunomia_diary_611581a93a2149d46efb81b8` y Charon autorizó reutilizar en `c04979552ee8c98de30f2e92`. Su SHA256 debe ser `587c13427cf206965fb69f2561a74ae1eb944cfc84b164cb42fea25e86069ae7`. No se compila, copia, firma una extrinsic ni usa RPC.

Congelé catorce resultados de cuenta y ruta de ese oráculo. Las dos referencias antiguas de Charon (frase pública Substrate, sin ruta y con `//Alice`) coinciden en pública y SS58 42. El corpus registra la fuente y lockfile de referencia en `d57c0ce`, y que la procedencia del binario es el árbol L19 de Pistis con el example intacto. No hay atestación del commit exacto de compilación ni de un build reproducible; no se inventa una.

La referencia histórica Node decide la aceptación y normaliza antes de invocar el binario. Los nueve rechazos no llaman a la derivación de valor. Los seis aceptados normalizados dan la cuenta de valor correspondiente a la misma OIT. Es un montaje de referencia para R1, todavía no una implementación de Wallet. El parser Rust aislado sí acepta el doble espacio: eso demuestra por qué no basta con que substrate-bip39 lo admita.

Estos dos mutantes deben morir por aserción:

```sh
python3 -I docs/vectores/oit-v1/comprobar_valor.py --repo-web /ruta/al/checkout-existente/origin-metaverse-web --oraculo /ruta/al/binario/firmar_como_wallet --mutante saltar-puerta-comun
python3 -I docs/vectores/oit-v1/comprobar_valor.py --repo-web /ruta/al/checkout-existente/origin-metaverse-web --oraculo /ruta/al/binario/firmar_como_wallet --mutante usar-oit-para-valor
```

Los nueve mutantes de las tres referencias se vieron en rojo por aserción antes de los verdes repetidos dos veces. `domain_registry` registra asimismo la restricción R4 de etiquetas únicas ASCII, sin NUL/LF y con `origin-bang/` reservado a lo histórico.

## Alcance de esta tanda

La referencia independiente comprueba las nueve derivaciones OIT; la histórica bajo Node comprueba los quince casos enumerados de validación y normalización; el binario existente comprueba los catorce casos sr25519 y el montaje de la puerta común. No prueban la totalidad de Unicode, firmas, llaves débiles, DID, navegador ni el paquete TS instalado de la nueva librería.

Después deben consumir el corpus único las envolturas reales Rust, WASM en navegador y TS instalado. Temis conserva la preparación independiente de negativos y su recibo de aceptación. Reutilizar el binario ahorra el turno y el espacio de otra compilación, pero no convierte las referencias en pruebas del producto.
