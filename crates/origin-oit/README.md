# origin-oit

Núcleo de derivación de la OIT histórica y de la cuenta base sr25519. La importación valida la misma frase antes de las dos derivaciones. El identificador de nacimiento, la dirección histórica y la cuenta de valor tienen tipos distintos. El único método de firma de esta entrega usa el dominio histórico de autenticación del portal. El núcleo usa las dependencias versionadas de la cadena y comparte primitivas de identidad con la futura adaptación de AgentIdentity.

El host suministra 256 bits de su CSPRNG a `new_mnemonic`. En el paquete de navegador, `generateMnemonic()` obtiene esos bytes de Web Crypto y el origen de identidad muestra la frase dentro de su propia ceremonia. El mismo origen invoca `inspectMnemonic` y recibe la dirección OIT, el DID de nacimiento y la cuenta de valor pública. El portal recibe únicamente el recibo público después de la confirmación y las verificaciones del origen de identidad. Al migrar, éste comprueba que la dirección OIT coincide con la identidad ya registrada antes de asociar la cuenta de valor.

La normalización usa la tabla Unicode 15.0 de la dependencia fijada y el conjunto de caracteres para trim de ECMAScript. El corpus comprueba sus casos de compatibilidad. El contrato de los perfiles nuevos, el origen de identidad, el almacenamiento local y los flujos de consentimiento y propiedad del Avatar Creator se coordinan en [la propuesta para Charon](../../docs/oit/CIERRE_SECCIONES_8_A_10_PROPUESTA.md).

La prueba de firma histórica usa el reto público de 32 bytes `5a` repetido y la primera frase del corpus. El valor esperado procede de `signAuthChallenge` del `keygen.ts` histórico fijado en `64dbe95f96cc9afb22ca8afcb5d1d0c98e77a61a`, transpilado en memoria con TypeScript. El resto de las pruebas lee directamente el corpus aceptado y el vector de DID del pallet.

La [construcción del paquete](js/README.md) fija la puerta C ABI y el WASM que consume JavaScript. El feature `wasm` de wasm-bindgen queda como interfaz experimental para consumidores Rust.
