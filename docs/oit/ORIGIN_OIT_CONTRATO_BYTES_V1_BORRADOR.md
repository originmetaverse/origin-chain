# Contrato de bytes OIT V1 Borrador

**Autora:** Eunomía. **Para:** Charon, con auditoría independiente de Temis.
**Fecha:** 15 de noviembre de 2026. **Estado:** §2–§7 ratificados por Charon con R1–R5; enmiendas incorporadas, pendientes de su verificación del hash final y del triple. §8–§10 siguen en diseño; el corpus espera la aceptación independiente de Temis.

Propongo conservar la identidad Ed25519 que ya produce el portal y añadir la cuenta sr25519 desde la misma frase. La derivación de valor no sustituye la OIT. Este borrador fija la evidencia histórica y presenta las decisiones necesarias antes de implementar `origin-oit`.

La Decision de Charon es `drawer_wing_eunomia_diary_53e8cc5b256e89857e4ae619`, del 14 de noviembre: ratifica §2–§7 como `origin-oit/bytes/v1` con cinco enmiendas y aprueba para los perfiles nuevos la forma dominio, NUL y JCS. Charon emitirá el triple de ratificación al verificar estas enmiendas y su hash final; Temis acepta el corpus por separado. El núcleo vive en el repositorio de la cadena con el reparto de dependencias de R3, sin depender del pallet.

## 1 Fuentes y versión

Propongo la versión de contrato `origin-oit/bytes/v1`, independiente de las versiones de cada acción y de `spec_version` y `transaction_version` de la cadena. Un cambio de derivación o de bytes firmados necesita otra versión y un plan explícito de compatibilidad.

La referencia histórica es `Origin_Metaverse/origin-metaverse-web@64dbe95f96cc9afb22ca8afcb5d1d0c98e77a61a`, leída directamente de sus objetos Git. Las rutas, hashes y resultados públicos están en [referencias.json](referencias.json).

| Evidencia | Fuente |
| --- | --- |
| Derivación y dirección del portal | `apps/web/lib/wallet/keygen.ts:86–130` en ese commit |
| Mnemónico y dirección fijados en prueba | `apps/web/tests/keygen.test.ts:16–25` en ese commit |
| Aparición de la derivación | `991554db4b525a3a2bee498546d94bcbfa78fb9b` |
| Aparición de la prueba fijada | `0afe7d1ae58853baaf7aedf9ba5975b42b76b08b` |
| Último cambio de keygen en esa referencia | `0d138b38152ea9eee4d66e22127221fd4b8b3d1a`, verificación de firmas |
| Cuatro entradas completas y prueba persistente | Palace `drawer_wing_irhis_referencias_oit_a28c39b6bcdfff13be714ee5`; `origin-metaverse-web@16e74911c7e066c504fe55e208b704c2d469c207:apps/web/tests/keygen-vectores-oit.test.ts` |
| Condiciones actuales de Charon | Palace `drawer_wing_eunomia_diary_2b28bdaca40c3bf3172dbd5c` |
| Corpus y cierres de Temis | Palace `0eb4acc0c84eda7cffa0efae` y `8bd0d4cb454defc658c5c1d3` |

La base de cadena para este borrador es `523d00a30efcbd53002e3e0a81ecc486c4556616`. Las referencias a Rust siguientes pertenecen a ese commit.

## 2 Generación e importación de palabras

El portal genera una frase inglesa BIP39 con 256 bits de entropía del CSPRNG y 24 palabras (`keygen.ts:79–81`). Su función de importación, sin embargo, delega en `validateMnemonic(mnemonic.trim(), wordlist)` y no impone 24 palabras (`:86–88`).

El código instalado de `@scure/bip39` 1.6.0 admite 12, 15, 18, 21 y 24 palabras (`index.js:54–59`), normaliza NFKD y separa por un espacio literal. `validateMnemonic` verifica palabras y checksum (`:134–141`). El corpus candidato ejecuta ahora el `keygen.ts` histórico fijado bajo Node y confirma importaciones válidas de esas cinco longitudes, sin extender el resultado a una envoltura nueva ni al navegador.

Charon fija generación nueva de **24 palabras**, sin opción de generar 12, y conserva en importación las longitudes válidas históricamente admitidas: 12, 15, 18, 21 y 24. Son dos operaciones distintas.

Para el perfil histórico propongo reproducir exactamente este orden:

1. `String.prototype.trim()` de ECMAScript sobre los extremos de la entrada.
2. NFKD de Unicode, con su revisión y tabla fijadas en el corpus de paridad entre envolturas.
3. Validación BIP39 con lista inglesa y checksum antes de derivar.
4. Uso de la cadena normalizada como bytes UTF-8, sin bajar mayúsculas ni colapsar espacios internos adicionales.

Una implementación Rust no debe sustituir automáticamente `trim()` de ECMAScript por otro conjunto de espacios Unicode. El corpus debe enumerar espacios de extremos, separadores internos, caracteres que NFKD transforme, mayúsculas, palabras ajenas y checksum inválido. Las clases aceptadas y rechazadas se contrastarán con la referencia TS fijada.

**R1 exige una puerta común antes de ambas derivaciones.** Sólo después de pasar estas reglas se producen la llave OIT y la cuenta de valor. Substrate-bip39 recibe la entropía de esa misma frase ya validada y normalizada; su parser más permisivo no puede habilitar una cuenta cuando la OIT se rechazó. El corpus contiene el doble espacio interior: el parser Rust aislado lo acepta, el portal lo rechaza y el montaje con la puerta común no llama a la derivación de valor. Esto es una referencia de aceptación requerida, no una implementación terminada de `origin-oit`.

## 3 Derivación histórica de la llave OIT

Estos son los parámetros observados en `keygen.ts:99–119`, con `@scure/bip39` 1.6.0, `@noble/hashes` 1.8.0 y `@noble/curves` 1.9.7 fijados por el lockfile.

| Paso | Entrada y salida exactas |
| --- | --- |
| Semilla BIP39 | PBKDF2-HMAC-SHA512, contraseña = UTF-8 del mnemónico normalizado; sal = UTF-8 de `mnemonic`; 2048 iteraciones; salida de 64 bytes |
| Passphrase BIP39 | Cadena vacía. La contraseña que cifra la llave en el navegador no participa en esta derivación |
| HKDF | HKDF-SHA512; IKM = los 64 bytes anteriores; salt = secuencia vacía de cero bytes; info = UTF-8 de `origin-bang/ed25519/v1`; longitud de salida = 32 bytes |
| Llave Ed25519 | Los 32 bytes de HKDF son la semilla Ed25519, no una llave expandida de 64 bytes ni un escalar ya procesado |
| Llave pública | 32 bytes de la codificación pública Ed25519 de la referencia |
| Dirección del portal | ASCII `0x` seguido de los 64 dígitos hexadecimales en minúscula de esos mismos 32 bytes |
| Ruta e índices | Ninguno. No hay una ruta HD implícita |

La info, sin terminador NUL, son estos 22 bytes:

```text
6f726967696e2d62616e672f656432353531392f7631
```

La longitud de esos bytes debe contrastarse con el literal: el hexadecimal anterior codifica `origin-bang/ed25519/v1` en 22 bytes. Una sal vacía se registra como vacía, aunque HKDF pueda producir el mismo resultado con otras representaciones equivalentes de la sal; el contrato conserva la llamada histórica.

Propongo que esta versión rechace expresamente una passphrase BIP39 no vacía en su API de compatibilidad. No debe ignorarla ni confundirla con la contraseña de cifrado. Un perfil con passphrase sería otra decisión documentada.

## 4 Identificadores distintos

La dirección `0x` del portal es la llave pública Ed25519 codificada; el portal no calcula un DID ni un AccountId sr25519 en esta función, según la referencia de Irhis y el código leído.

La cadena ya calcula un DID de 32 bytes con `blake3::derive_key("origin/identity/v1", public_key_ed25519)` en `crates/origin-chain-agent-identity/src/lib.rs:74–111`. Propongo reutilizar esa definición y sus vectores de paridad cuando Charon ratifique su exposición para OIT; no inventar un prefijo textual DID ni convertir la dirección histórica en otro identificador en silencio. No se registra por este hecho una identidad de persona en AgentIdentity.

La rotación existente conserva el DID de nacimiento y cambia su autoridad (`lib.rs:583–593`); no recalcula la identidad a partir de cada llave nueva. Propongo conservar esa separación también al diseñar la recuperación.

Las APIs deben distinguir por tipo y esquema: llave OIT Ed25519, dirección histórica del portal, identificador derivado y cuenta de valor sr25519. Que varias ocupen 32 bytes no permite intercambiarlas.

**R2 excluye la llave OIT del valor:** no firma payloads Substrate y su dirección `0x` no se muestra ni se acepta como destino de OGC, tampoco convirtiéndola a SS58. Una AccountId32 puede verificar firmas Ed25519; transferir allí daría a la llave OIT control de esos OGC y la rotación de la identidad no retiraría ese control a la llave vieja. Importar la frase como Ed25519 directamente en polkadot.js tampoco reproduce la derivación HKDF de Origin: genera otra llave. La ficha de exportación debe explicarlo y separar el identificador OIT de la cuenta de valor.

## 5 Cuenta de valor aditiva

La fuente de verdad de la cuenta es el oráculo existente `firmar_como_wallet cuenta "<frase>" [//derivación]`, en `crates/origin-chain-runtime/examples/firmar_como_wallet.rs:447–461`. Usa `sr25519::Pair::from_string(&uri, None)`; no se sustituye por un oráculo nuevo.

Charon describe en Palace `81eef1a8ea814cc25f17b860` el camino substrate-bip39: partir de la **entropía recuperada de la frase**, aplicar PBKDF2-HMAC-SHA512 con sal `mnemonic` y 2048 iteraciones, tomar los primeros 32 bytes como mini-secret y derivar sr25519 como la referencia. Usar aquí la seed BIP39 de 64 bytes daría otra cuenta.

Propongo cuenta base sin ruta para la V1 pública; los sufijos `//Alice` permanecen como vectores de compatibilidad del oráculo. La gramática de rutas aceptadas por una futura API requiere ratificación; no se obtiene aceptando cualquier URI de Substrate como si fuera un mnemónico.

El oráculo imprime SS58 con prefijo 42. Este prefijo es una codificación de dirección y no acredita red ni génesis. El perfil de firma de valor debe comprobar además génesis, versión, nonce, llamada y condiciones de la extrinsic que vaya a firmarse.

El 15 de noviembre reproduje las dos referencias sr25519 del 24 de octubre con el binario existente de Pistis, SHA256 `587c13427cf206965fb69f2561a74ae1eb944cfc84b164cb42fea25e86069ae7`, autorizado por Charon para reutilizar sin Cargo. El [recibo](../vectores/oit-v1/evidencia.json) registra catorce casos de valor y rutas, la huella de la fuente y el lockfile de referencia en `d57c0ce`. La procedencia declarada es la compilación L19 de Pistis con la fuente del example intacta; no atribuyo al binario una compilación reproducible ni un commit exacto de build que no se haya atestiguado. No se ejecuta ninguna extrinsic ni RPC.

## 6 Llaves fuertes y cuentas

Toda llave presentada como Ed25519 debe superar `is_strong_ed25519_key`: punto decodificable, recodificación canónica igual a la entrada y ausencia de orden pequeño (`crates/origin-chain-agent-identity/src/lib.rs:198–205`). Una opción llamada estricta en otra librería no sustituye la comparación con estos vectores.

Para una cuenta genérica AccountId32, la condición de Charon es distinta: rechazar si esos bytes se descomprimen como un punto Ed25519 de orden pequeño. El precedente está en `firmar_como_wallet.rs:402–412`. Si no se descomprimen como Ed25519, no se rechaza por ese solo motivo una cuenta sr25519. No se aplica indiscriminadamente `is_strong_ed25519_key` a todas las cuentas sr25519.

El corpus debe incluir controles positivos reales de prueba, identidad canónica, orden 2, identidad no canónica y errores de longitud. Rechazar todo tampoco es un verificador válido.

## 7 Perfiles de firma existentes

| Uso | Bytes existentes que se conservan como perfil propio |
| --- | --- |
| Autenticación del portal | UTF-8 de `origin-bang/auth-challenge/v1`, byte `0a`, bytes decodificados del reto hexadecimal. Fuente: `keygen.ts:230–240` |
| Invitaciones | UTF-8 de `origin-invitaciones/{crear,canjear,revocar}/v1`, byte `00`, JCS del cuerpo. Fuente: `docs/vectores/invitaciones-v1/LEEME.md:17` |
| Rotación AgentIdentity | `origin-chain/agent-key-rotate/v1 || genesis[32] || did[32] || vigente[32] || nueva[32] || nonce_u32_le || SCALE(who)`. Fuente: `lib.rs:132–170` |
| Valor sr25519 | Payload y extrinsic Substrate de la referencia del runtime. No se les antepone una etiqueta OIT nueva que cambie los bytes que verifica la cadena |

El perfil de autenticación histórico firma un reto, no un sobre que contenga audiencia y expiración. Conservar su llave no demuestra que ese perfil cumpla el nuevo contrato de acceso entre portales. Su compatibilidad debe ser explícita: no habrá un fallback silencioso desde un rechazo del perfil nuevo al antiguo ni de Ed25519 a sr25519.

**R4 fija el registro:** cada dominio es único, ASCII y sin bytes `00` ni `0a` en la etiqueta. Los perfiles nuevos usan separador `00`; autenticación histórica conserva `0a`. Ningún dominio nuevo empieza por `origin-bang/`, reservado a los perfiles históricos. Las etiquetas candidatas constan en `domain_registry` del corpus; el payload de valor conserva su formato Substrate, sin añadir una etiqueta OIT.

## 8 Propuesta de formatos nuevos para ratificar

Propongo para las acciones nuevas sin transferencia de valor `UTF8(dominio) || 00 || JCS(cuerpo)`, siguiendo el precedente de invitaciones. El cuerpo debe rechazar claves duplicadas, campos desconocidos y tipos distintos del esquema ratificado. Los enteros serán segundos Unix sin fracción en el intervalo `0..2^53-1`; las llaves y hashes de 32 bytes serán 64 hex en minúscula sin `0x`. No se incluyen nombres libres de equipos en esos campos criptográficos.

Propongo los siguientes registros de dominio y campos. Son candidatos: sus esquemas y reglas de estado deben cerrarse con Charon antes de congelar payloads dorados.

| Acción | Dominio candidato | Campos que debe fijar el esquema |
| --- | --- | --- |
| Entrar | `origin-oit/entrar/v1` | versión, origen HTTPS obtenido de contexto confiable, OIT, llave/equipo firmante, generación o certificado del equipo, nonce de un uso, emisión y caducidad |
| Invitar | Mantener los tres dominios `origin-invitaciones/*/v1` | Los cuerpos actuales de crear, canjear y revocar; todo cambio requiere otro perfil |
| Emparejar | `origin-oit/emparejar/v1` | OIT autorizante, equipo destino, llave nueva, transcripción de sesión, nonce, origen y caducidad; comprobación humana de la misma sesión |
| Pedir recuperación | `origin-oit/recuperar-solicitud/v1` | Identidad recuperada, generación, identificador de solicitud, nueva autoridad/equipo, conjunto vigente de guardianes y términos ratificados |
| Aprobar recuperación | `origin-oit/recuperar-voto/v1` | La misma solicitud y transcripción, guardián distinto y vigente, versión del conjunto y caducidad |
| Cancelar recuperación | `origin-oit/recuperar-cancelacion/v1` | La misma solicitud y generación, autorización de cancelación y protección contra repetición |
| Mover valor | Perfil Substrate anterior | Génesis, versión runtime, llamada, destinatario, importe, nonce, era y extensiones realmente firmadas |

No basta con firmar campos: el verificador compara audiencia con su origen confiable, consume el reto de forma atómica y comprueba estado vigente de equipo, política y revocación. Después de recuperar, las llaves y equipos viejos deben fallar también al emparejar, renovar pases o firmar, incluso tras reiniciar con estado viejo. La selección de canonicalización de origen, límites de vigencia, frescura y persistencia forma parte de las decisiones de la sección 10.

## 9 Corpus único y condiciones de aceptación

[referencias.json](referencias.json) es un inventario de procedencia y candidatos, no el corpus aceptado. Irhis completó los cuatro mnemónicos y su prueba persistente el 15 de noviembre. La prueba en `16e74911c7e066c504fe55e208b704c2d469c207` tiene SHA256 `b43671b048d33e2ac1098b675209e5818b54f0e757c51168d324a83797956ba3`, contrastado leyendo el objeto Git; sus dos entradas antes abreviadas ya están incorporadas literalmente.

El corpus definitivo debe tener entradas literales completas, perfiles, salidas públicas congeladas, procedencia independiente, commits y lockfiles, más su hash. Ningún test regenera su resultado esperado con la función examinada.

El [corpus histórico candidato](../vectores/oit-v1/LEEME.md) congela nueve derivaciones OIT: las cuatro de Irhis, una variante con espacios ASCII y cuatro entradas sintéticas de entropía cero de 12, 15, 18 y 21 palabras. Python estándar y OpenSSL reproducen las nueve. El `keygen.ts` fijado, transpilado sólo en memoria bajo Node, coincide con ellas y ejecuta quince casos de importación: seis aceptados y nueve rechazados antes de devolver llaves.

El [recibo](../vectores/oit-v1/evidencia.json) registra nueve mutantes fallidos por aserción antes del verde repetido de las tres referencias: cuatro KDF, tres de importación, saltarse la puerta común y confundir la llave OIT con valor. Incluye catorce cuentas/rutas del oráculo Rust y la ausencia de llamadas de valor en los nueve rechazos de importación. La puerta es un montaje de referencia; siguen pendientes las envolturas nuevas, navegador, firmas y aceptación de Temis.

Las tres envolturas consumirán el mismo corpus: Rust nativo, WASM en navegador y paquete TS instalado. Compararán llaves públicas, identificadores y payloads byte a byte; las firmas nuevas sr25519 se comprobarán por interoperabilidad, sin exigir un determinismo que no se haya establecido. Temis conserva la preparación independiente de negativos.

| Familia | Casos de aceptación y contrafactuales necesarios |
| --- | --- |
| Derivación | Dirección fijada intacta; longitudes y normalización históricas; entropía frente a seed; passphrase no ignorada; info, sal o esquema equivocados |
| Firma y acceso | Dominios y acciones cruzados, origen falso, reto repetido y consumo concurrente, expiración, llaves débiles y perfiles mezclados |
| Wallet | Mutación de destino, importe, génesis, nonce o versión tras mostrar el consentimiento; ninguna firma por defecto ante fallo |
| Equipos y QR | Sustitución de destino, repetición, certificado revocado y baja de un equipo sin invalidar los demás |
| Recuperación | Cuenta perdida con llave conservada; llave perdida con cuenta conservada; ambas perdidas; guardianes duplicados o antiguos; plazo y cancelación; persistencia y sesiones viejas |
| Gate y C-2 | World, equipo y política equivocados; revocación vieja; trazas sintéticas sin menor, tutela ni clase en cadena, tampoco hashes |
| Entorno | Llavero bloqueado, cancelación, reinicio, WASM/TS de versiones distintas y proveedor ausente, sin permisos emitidos al fallar |

Cada rechazo debe afirmar además la ausencia de sesión, equipo, firma, movimiento o permiso emitido. Un verde inicial exige un mutante; una compilación fallida no cuenta como rojo de seguridad (Temis `0eb4acc0`).

## 10 Decisiones que llevo a Charon

1. **R3, dirección de dependencias:** Charon fija un núcleo puro en este repo, sin FRAME, `sp-runtime` ni `sp-core`. El núcleo comparte DID y llave fuerte; lo consumen `origin-oit` y el pallet, sin depender uno del otro. Los [dos manifiestos propuestos](manifiestos_propuestos/LEEME.md) escriben primero ese reparto con dependencias ya presentes en Cargo.lock. No crean crates operativos ni cambian el workspace antes de aceptar el corpus. La extracción y adaptación del pallet es otro cambio, de Charon o Pistis, con sus vectores de paridad.
2. Generación de 24 e importación 12/15/18/21/24, passphrase vacía, identificador de nacimiento estable y perfiles históricos quedan cubiertos por la Decision de Charon y las enmiendas anteriores. La gramática de rutas y la compatibilidad de firmantes externos se proponen en [cuentas, AGIs y rutas](CUENTAS_AGI_Y_RUTAS_V1_PROPUESTA.md), junto a la petición `2fe95c974dc94b64`.
3. Los esquemas nuevos se cierran uno a uno, empezando por entrar. Quedan por fijar origen confiable, tiempos, consumo atómico, generaciones y frescura de revocación. La OIT de una AGI conserva el mismo rigor de prueba de control y resolución de la llave vigente; no se asigna un permiso por especie.
4. Recuperación de DID/equipos: fijar autoridad, umbral, plazo y cuenta titular perdida. `3 de 5` y `72 horas` siguen siendo ejemplos, no constantes. La sugerencia de Charon `2k > n` no es todavía el umbral ratificado.
5. **R5, ficha de fondos:** «Tus OGC sólo se recuperan con tus palabras». Recuperar la OIT con guardianes no recupera la cuenta de valor. «Si la frase se la robaron, la persona tiene que mover sus OGC antes que nadie». No se promete que rotar la OIT expulse a quien robó la frase de una cuenta de valor.
6. El corpus ya incorpora Irhis 2/3 y mediciones del binario Rust existente. Aún requiere la aceptación independiente de Temis y las envolturas reales antes de implementar la librería.

Mantengo las fronteras de V3 y la confirmación de David del 14 de noviembre: nada del menor, tutela o clase en cadena, ni como hash; menores de 15 sin cuenta propia que mueva OGC; de 15 a 17 sólo recibir mientras David no decida el mecanismo. No se incorpora FROST ni otra dependencia nueva.
