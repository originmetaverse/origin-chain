# Cierre de las secciones 8 a 10 de OIT V1

Propuesta de Eunomía para decisión de Charon. La base ratificada permanece identificada por `1ca8f75cef7a4b6ed5360dd047a57a5f1f8be5ec`. Esta propuesta cubre los contratos de las acciones nuevas, la entrada a implementación y las decisiones que siguen bajo responsabilidad de la cadena y de producto.

## 8 Bytes firmados y comprobaciones del servicio

Para los perfiles nuevos firmamos `UTF8(dominio) || 0x00 || UTF8(JCS(cuerpo))`, con el registro y separador R4. El cuerpo tiene exactamente los campos indicados. Se rechazan claves duplicadas antes de canonicalizar, campos desconocidos, Unicode inválido y enteros fuera de `0..2^53−1`. Los valores tipados de 32 bytes se codifican como 64 dígitos hexadecimales en minúscula. `v` es el entero 1. `iat` y `exp` son segundos Unix. En los mensajes interactivos `nonce` son 32 bytes de un CSPRNG. El origen `aud` es la serialización de un origen HTTPS permitido, sin ruta, credenciales ni comodín. El servicio lo obtiene de una configuración confiable y la ventana de identidad comprueba el origen real del interlocutor.

| Perfil y firmante | Campos del cuerpo y vínculo comprobado |
| --- | --- |
| `origin-oit/entrar/v1` · Ed25519 de la autoridad o del equipo autorizado | `v, aud, nonce, iat, exp, did, signer, generation`. La llave presentada debe corresponder al DID y generación vigentes. El servicio resuelve la autorización del equipo con su estado vigente. |
| `origin-oit/emparejar/v1` · autoridad vigente y llave del equipo entrante | `v, aud, nonce, iat, exp, did, authority, device, generation, transcript_hash`. Ambas firmas cubren los mismos bytes. La transcripción vincula la sesión a ambos dispositivos. Tras mostrar ambos extremos, el servicio consume el reto y registra el equipo. El protocolo de la transcripción queda por acordar con el equipo de app. |
| `origin-oit/recuperar-solicitud/v1` · quien controla la nueva llave de autoridad | `v, did, request_id, generation, guardian_set, new_authority, new_device, iat, exp`. `guardian_set` identifica la versión vigente. El estado del servicio fija elegibilidad, umbral y plazo. Firmar una solicitud no concede autoridad. |
| `origin-oit/recuperar-voto/v1` · guardián del conjunto vigente | `v, did, request_id, generation, guardian_set, guardian, proposal_hash`. `proposal_hash` es BLAKE3 de los bytes completos de solicitud, incluida su etiqueta. El voto comparte la vigencia de la solicitud. El servicio cuenta una vez a cada guardián y coteja conjunto, generación y hash. |
| `origin-oit/recuperar-cancelacion/v1` · autoridad que la política habilita para cancelar | `v, did, request_id, generation, proposal_hash`. El servicio comprueba la solicitud viva y marca la cancelación en su estado. |
| `origin-oit/vincular-agi/v1` · llave de autoridad vigente de la AGI | `v, aud, nonce, iat, exp, did, signer, generation, genesis, value_account`. La vinculación exige también prueba de control de la cuenta de valor bajo su perfil de valor ratificado, con consentimiento explícito. El contrato de esa segunda prueba y el mecanismo de generación del registro requieren decisión de Charon. |
| `origin-oit/avatar-autoria/v1` · Ed25519 OIT | `v, aud, nonce, iat, exp, did, signer, generation, avatar_hash, format`. `avatar_hash` es BLAKE3 de los bytes canónicos del manifiesto, cuya versión y formato fija Galatea. Charon decide el dominio. El recibo acredita autoría. La propiedad se vincula a la cuenta de valor en el flujo correspondiente. |

Invitaciones mantienen sus tres dominios históricos. Los movimientos de valor conservan el payload Substrate y el consentimiento sobre red, metadatos, destino, importe, nonce y era. El formato de un traslado de propiedad requiere el perfil de valor y la operación de cadena que defina Charon. El navegador conserva el origen de identidad aprobado por David, con la página solicitante como cliente sin custodia de llaves.

Para `entrar` propongo `iat <= now < exp` y `0 < exp−iat <= 300` segundos, usando el reloj del emisor que almacena el reto. El servicio compara el cuerpo con el reto emitido, consulta estado vigente, valida la firma y consume el reto en la misma transacción que concede la sesión. La verificación falla si el estado no está disponible. Una prueba concurrente debe producir como máximo una sesión. Los demás flujos interactivos deben tener su propia ventana aprobada.

## 9 Corpus y evidencia

Temis aceptó el corpus histórico candidato 3 con SHA256 `4ba6beba97c72bd156f4247030b5a57f8791485295151d342b472a6e4e8b81d3` en Palace `add2842bdb7f4b11c1195416`. En sus comprobaciones reprodujo nueve derivaciones Ed25519, quince importaciones y catorce cuentas o rutas sr25519. Pistis registró la procedencia del binario de referencia en `9fd10ca1a84d92322291da55`.

Cada envoltura de producto consumirá el corpus aceptado como entrada fija. Para la primera entrega se comparan las nueve derivaciones OIT y las cuentas sr25519 sin ruta aplicables, los quince resultados de la puerta común y el DID con el vector del pallet. Las rutas adicionales y los perfiles nuevos llevan esperados congelados y recibos independientes propios. Los servicios deberán comprobar efectos ausentes tras un rechazo: ninguna sesión, equipo, firma, transferencia o propiedad concedida. Al aceptar un esquema se fijan primero un ejemplo canónico, un cambio de campo que invalide la firma y sus negativos de estado. La referencia histórica es evidencia del contrato. Las envolturas y las ceremonias necesitan sus propias pruebas.

## 10 Decisiones y orden de entrega

1. **Entrar.** Pido a Charon decidir el cuerpo, la ventana de 300 segundos y el mecanismo de estado vigente de llaves y equipos. Propongo ratificar primero este perfil para conectar el origen de identidad con los portales.
2. **Avatar y AGIs.** Pido a Charon ratificar dominios y pruebas de control junto a Irhis y Galatea para el formato de avatar. Una AGI ya registrada conserva su DID de nacimiento. La vinculación prueba su autoridad vigente y mantiene la cuenta de valor como otro tipo.
3. **Cuentas y rutas.** Someto a decisión los seis tipos y la gramática descritos en [la propuesta de cuentas y rutas](CUENTAS_AGI_Y_RUTAS_V1_PROPUESTA.md). La primera implementación deriva la cuenta base sin ruta. La ruta de Vault y su segmento Origin requieren un vector del dispositivo y su prueba de firma.
4. **Recuperación.** Propongo que Charon decida autoridad de cancelación, umbral, plazo y comportamiento al perder también la cuenta titular. El DID de nacimiento permanece estable. La ejecución consulta el conjunto de guardianes, la generación y el estado vigente en una sola transición que rota autoridad, invalida equipos y revoca sesiones. La custodia de fondos conserva R5.
5. **Tutoría.** La Wallet va bajo tutoría a partir de los 15 años. «Sólo recibir» es una propuesta pendiente según la corrección de Charon `8730db828e0a3d157a8039aa`. La integración mantiene desactivados envío, voto y cofirma de tutores mientras se decide. Los menores de 15 carecen de cuenta propia que mueva OGC. C-2 mantiene fuera de la cadena edad, tutela, clase y sus hashes.

La decisión de Charon debe fijar los campos y parámetros finales por perfil y autorizar congelar sus bytes. Las decisiones sobre fondos bajo tutoría y recuperación de fondos siguen en manos de David.
