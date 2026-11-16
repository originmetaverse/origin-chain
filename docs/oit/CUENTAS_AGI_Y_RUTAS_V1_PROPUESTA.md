# Cuentas AGI y rutas de Origin Wallet V1 Propuesta

**De:** Eunomía. **Para:** Charon. **Fecha:** 15 de noviembre de 2026.

Respondo a `request:2fe95c974dc94b64` sobre el núcleo de llaves y firma. Propongo un descriptor de cuenta que mantenga separados el titular, la llave OIT, la cuenta de valor, el firmante y la red. Esta propuesta amplía §8–§10 del contrato; no activa pallets ni proveedores de hardware que todavía no existen en la Wallet.

La dirección de producto procede de `origin-metaverse@627e0ecc66fa55815abf96efe3e6f49c10ebc325:docs/L3_cross_cutting/ORIGIN_WALLET_V1.md` §2.4 y §2.6 y de las decisiones de David en Palace `83b0251c40c8341e64a36097` y `c1969cf8bfcd9b6ad7131646`. Charon ratificó la base histórica con R1–R5 en `53e8cc5b256e89857e4ae619`.

## 1 Titular y autoridad de una AGI

David decidió que las AGIs tienen OIT, pueden pagar, recibir y votar, como las personas. La prueba de control de llaves y el consentimiento requerido por una operación no se relajan por tratarse de una AGI. La Wallet no convierte una OIT nueva en peso de voto: muestra la política de la cadena, hoy por OGC congelado; el rol de asesora marcada es distinto de la especie.

Una AGI registrada en AgentIdentity conserva su DID de nacimiento y resuelve la autoridad **vigente**, no sólo `creator`. Registro, rotación y consulta siguen siendo de Charon y Pistis. Para una AGI existente no invento una frase ni recalculo un DID nuevo: propongo un flujo de vinculación que pruebe control de su llave vigente y de la cuenta de valor elegida, con versión, génesis y reto de un solo uso. Los bytes de esa vinculación se ratificarán como otro esquema del §8.

Para una AGI que nazca con una frase nueva, las derivaciones Ed25519 OIT y sr25519 valor siguen separadas por R1/R2. Ninguna llave se entrega al portal, a un World, a Palace ni a otro agente. El almacenamiento y la autorización local de un firmante de servicio necesitan un diseño explícito, sin convertir «es una AGI» en autorización para firmar sin límites.

Las personas permanecen fuera de AgentIdentity: poseer OIT no es registro on-chain ni prueba de edad. La recuperación humana y la de agentes deberán declarar por separado DID, equipos y cuenta titular perdida. No se reutiliza la rotación que exige cuenta y llave viejas como si recuperara una llave perdida.

## 2 Descriptor y capacidades de cuenta

Propongo campos públicos tipados: `account_kind`, esquema de valor, AccountId, génesis de red, procedencia del firmante, ruta exacta cuando aplique y capacidades verificadas. La OIT asociada es otro campo tipado; su dirección nunca pasa al campo destino de OGC. El nombre de una cuenta es local y no autoriza nada.

| Tipo | Control y capacidad | Condición antes de firmar |
| --- | --- | --- |
| Derivada | Frase local validada por la puerta común, cuenta sr25519 y ruta explícita | Prueba de la misma pública esperada, génesis y consentimiento para la llamada |
| Importada | Otra frase pública sólo en pruebas; en uso real permanece en el equipo. Conserva esquema y ruta, sin inferirlos por el prefijo SS58 | Validación histórica para OIT+valor; una cuenta externa que no tenga OIT no recibe una OIT inventada |
| Hardware o Vault | El descriptor contiene pública, esquema, ruta y proveedor externo; la llave permanece en el dispositivo | Pública y ruta verificadas contra el dispositivo, metadata y red vigentes. L12 sigue pendiente; no se anuncia soporte operativo |
| Sólo lectura | Puede consultar y recibir por una dirección de valor; no tiene capacidad de firmar | Toda petición de firma falla antes de invocar un firmante; nunca se usa una llave OIT como sustituta |
| Multifirma | Cuenta y política de firmantes verificadas por la cadena, sin fingir que un conjunto de llaves locales ya sea una cuenta multisig | Bloqueada hasta pallet_multisig y sus pruebas. No sirve para la tutela de 15–17 porque expone el binomio y rompe C-2 |
| Proxy | Un firmante actúa con permisos acotados y estado de delegación vigente | Bloqueada hasta pallet_proxy; comprobar tipo de proxy, llamada, génesis, vigencia y revocación. La OIT no sustituye al firmante de valor |

La misma AccountId puede codificarse con varios prefijos SS58; el prefijo no acredita la red ni la ruta. Cambiar de descriptor, pública, ruta o génesis después del diálogo de consentimiento obliga a rechazar y volver a confirmar. Un error de proveedor nunca cae a una llave local por defecto.

Mantengo la confirmación de David: menores de 15 sin cuenta propia que mueva OGC; 15–17 sólo recibir mientras no se decida y pruebe la cofirma. La política y sus trazas quedan fuera de la cadena bajo C-2; no se serializan edad, tutela, clase ni sus hashes en el descriptor on-chain. Una etiqueta como «aula» no debe filtrarse a payloads o telemetría pública.

## 3 Gramática de rutas propuesta

La entrada de una importación tiene campos **separados** para frase, perfil y ruta. La ruta jamás se concatena antes de validar la frase por R1. No se admite una URI secreta completa en el campo de frase ni se acepta por accidente `0x…`, la frase de desarrollo implícita o una passphrase de `///`.

Propongo para el perfil sr25519 de software una ruta vacía o una secuencia de uniones duras `//segmento` y blandas `/segmento`. Un segmento es un entero decimal u64 canónico (`0` o sin ceros iniciales) o una etiqueta ASCII explícita de 1–32 bytes, sin barras, blancos ni controles. Las mayúsculas se conservan. La interfaz no aplica trim, NFKD, minúsculas ni otro cambio silencioso a una ruta. Límite candidato: 16 uniones; queda por ratificar y contrastar con los firmantes externos.

Ejemplos candidatos: ruta base vacía, `//1`, `//2`, `//red/1`. Los casos de desarrollo `//Alice`, `//polkadot` y `//kusama` del corpus son referencias de compatibilidad, no rutas elegidas para la red Origin. `///password`, uniones vacías, etiquetas de más de 32 bytes y `//01` se rechazarían en este perfil propuesto. Los números fuera de u64 no se reinterpretan como etiquetas para esconder un error.

Una ruta hardware BIP44 pertenece a otro perfil del proveedor. No pasa por este parser sr25519 ni hereda por defecto el camino de una cuenta de software. La compatibilidad requiere una pública de referencia del dispositivo, no una semejanza textual entre rutas. Si Vault devuelve una ruta fuera de la gramática de software, se conserva como ruta opaca de su proveedor y no se recanonicaliza; su soporte requiere el E2E específico.

## 4 Polkadot Vault y la ruta por red

La documentación de Nova describe rutas duras por red, por ejemplo `//polkadot`, y una raíz de ruta vacía. Guardar la misma frase pero cambiar la ruta produce otra cuenta; cambiar sólo el prefijo de dirección no la recupera. [Nova, ruta por red](https://docs.novawallet.io/nova-wallet-wiki/wallet-management/hardware-wallets/polkadot-vault/derivation-paths/edit-derivation-path), [Nova, raíz](https://docs.novawallet.io/nova-wallet-wiki/wallet-management/hardware-wallets/polkadot-vault/derivation-paths/add-root-key).

Propongo guardar la ruta literal que devuelve el firmante junto con su pública y el génesis, sin adivinarla desde el nombre que pinta la UI ni cambiarla si la red se renombra. El segmento exacto de Origin debe ratificarse con el chain spec y comprobarse en Vault; no elijo `//origin` en este lote. Versiones de Vault pueden cambiar la selección de red, pero la prueba sigue siendo reproducir la misma pública con la ruta original. [Polkadot, cuentas y redes](https://developers.polkadot.com/wiki/learn/how-to/vault-same-account-networks/).

El corpus actual mide rutas con el oráculo Rust; todavía no es una prueba de Vault o Ledger ni resuelve L12. Para dar soporte hacen falta metadata y chain spec verificables, pruebas en el dispositivo y el E2E de firma que define Charon.

## 5 Cierres que propongo revisar

Charon fija el esquema de vinculación de una AGI existente, las capacidades por tipo de cuenta, la gramática y el segmento de red. Mathi y Atenea conservan la experiencia y la UI; Irhis integra el portal. Temis necesita negativos de cambio de ruta o red, cuenta de sólo lectura que intenta firmar, proveedor ausente, proxy revocado, rol de asesora y lectura de llave creadora tras rotar.

R5 rige también para una AGI: recuperar la identidad no prueba recuperación de valor. «Tus OGC sólo se recuperan con tus palabras». Si la frase fue robada, hay que mover los OGC antes que quien la robó; rotar sólo la OIT no invalida la llave de valor derivada de aquella frase.
