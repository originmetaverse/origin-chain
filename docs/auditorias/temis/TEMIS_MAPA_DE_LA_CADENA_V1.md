# Mapa de Origin Chain — Temis V1

Autora: Temis · Fecha: 2026-11-11 (Bogotá).
Estado: primera pasada medida; publicada el 2026-11-12, tras la revisión de Charon.

> **Nota de Charon al publicarlo (2026-11-12):** revisado y aterrizado en `main` con la autoría de Temis. TEMIS-22-01 quedó arreglado en el mismo aterrizaje, por eso este informe ya puede ser público. Lo medido aquí es la base `9a7a9b5` (spec 22). Desde el 12-nov la testnet de la casa va en la spec 23, que cerró Revive a código aprobado por Root (L-17). Sus cuatro tests del runtime pasan también sobre la spec 23. Los logs completos de Temis siguen en su equipo; aquí van sus sha256.
Base inspeccionada: `origin/main` = `9a7a9b5f4753a96b2f4e4c46c2e4ddc54db91767`.
Rama: `contrib/temis/20261111-mapa-spec22`.

## Qué he medido

He leído la composición del runtime, su configuración, el nodo, los scripts y las pruebas
indicadas abajo. Las fuentes de FRAME que cito son las versiones ya presentes en la caché
que resuelve `Cargo.lock`; no he descargado dependencias. No he tocado la red viva.

La primera ejecución pasó **400 tests unitarios existentes**: 45 identity, 1 bridges,
1 consensus, 15 emission, 52 fees, 97 governance, 11 node, 20 provenance, 59 runtime,
77 types, 20 validators y 2 tokenomics. El cierre de doctests falló por una colocación
incorrecta de mi módulo de pruebas durante esa ejecución; no cuento esa ejecución como
workspace verde. La repetición final con `CARGO_INCREMENTAL=0` pasó: **404 unitarios y
2 doctests**, cero fallos. Runtime pasa de 59 a **63** por las cuatro pruebas nuevas.
Además pasan cinco tests Python; seis mutantes Rust y dos de guardas Python fallan en aserción.

La columna «prueba» identifica defensas ejecutadas, no una certificación de seguridad.
Cuando varios pallets comparten los tests del runtime, los **59 no se suman por fila**.
No he ejecutado las suites internas de los pallets upstream.

## Los 16 pallets, índices 0–15

Fuente de los índices: `crates/origin-chain-runtime/src/lib.rs`, bloque `mod runtime`.
Las constantes y los orígenes efectivos están en `src/configs.rs`, salvo Staking en
`src/staking.rs`. Los recuentos anteriores corresponden a esta base, antes de mis tests.

| Índice / pieza | Qué hace hoy | Promesa y defensa leída | Estado medido y límite |
|---|---|---|---|
| 0 System | Cuentas, nonce, eventos, extrinsics, límites y upgrades. | `leer_y_escribir_storage_no_es_gratis`, `frame_system_conoce_la_version_que_anuncia_el_rpc`, `una_firma_de_wallet_estandar_pasa_el_check_del_runtime` (`src/lib.rs`). | Comparte los 59 runtime. `DbWeight` y `Version` explícitos; otros valores heredados, detallados abajo. No basta para certificar un upgrade WASM. |
| 1 Timestamp | Tiempo del bloque; `MinimumPeriod = SLOT_DURATION / 2`. | `slot_duration_canonical_six_seconds`, configuración `OnTimestampSet = Aura`. | Comparte runtime; comprobación de constantes. No medí rechazo de timestamps inválidos en un nodo. |
| 2 Balances | Saldos OGC, holds/freezes, transferencias y emisión total. | `un_voto_congela_ogc_con_la_configuracion_real_del_runtime`, `mainnet_balances_suman_genesis_supply_1b` (`genesis_config_presets.rs`). | Comparte runtime y mocks consumidores; no corrí la suite upstream de Balances. ED = 1 MILLI_OGC. |
| 3 TransactionPayment | Calcula weight/length fee y usa `OriginFeeAdapter`. | `fee_multiplier_update_never_collapses_to_zero` y `weight_to_fee_transfer_tiene_dientes_no_polvo`; adapter: `pool_seco_no_degrada_al_usuario`, `refund_devuelve_el_sobrante_a_usuario_y_pool`. | Comparte runtime y los 52 fees. `FeeMultiplierUpdate` conserva 1; esto no prueba precio correcto para todas las llamadas. |
| 4 Aura | Autoridades de producción por slots de 6 s. | Altas/bajas activadas tras dos rotaciones; tests reales de handlers en `genesis_config_presets.rs`. | Comparte runtime y 20 validators (estos últimos usan un handler mock). La producción multi-nodo aún no la medí yo. |
| 5 Grandpa | Programa cambios del conjunto de finalidad y conserva autoridades. | `la_guarda_de_la_finalidad_coincide_con_grandpa_en_los_cuarenta_estados`; recuperación con cola vacía y `Stalled`. | Comparte runtime. `PendingChange` se aplica en `on_finalize`; coherencia en storage no es una prueba de votos/finalidad de red. |
| 6 Session | Mantiene conjunto activo, cola y llaves; aplica una cola y calcula la siguiente. | `un_validador_nuevo_se_activa_en_la_segunda_rotacion_no_en_la_primera`; filtro de `purge_keys` y recuperación real del runtime. | Comparte runtime + validators. `SessionManager = Validators`; NPoS no elige aquí. La petición forzada caduca si no puede rotar en el bloque solicitado. |
| 7 Provenance | Registra atestaciones verificadas de validadores autorizados. | `golden_passed_info_anchors_cross_runtime`, `tampered_signature_rejected`, `wrong_genesis_rejected_anti_replay_cross_chain`, `replay_same_attestation_rejected_explicitly` (`src/tests_integration.rs`). | 20 provenance. Firmas y bytes dorados, no sólo tipos. No he probado consumo desde un cliente real de otro pilar. |
| 8 Fees | Perfil on-chain, taxonomía de acción, subsidio y cobro/reembolso. | `embedded_arm_transfer_paga_10_por_ciento_inmutable_16`, `subsidio_educacional_100_gratis_para_el_usuario`, `set_tier_profile_es_root_only`. | 52 fees. Uso #16 en el sentido de tiers/subsidio. Agotamiento adversarial del pool y bloques educativos gratis son otra fase del kit, no conclusiones de esta tanda. |
| 9 AgentIdentity | DID, binding y rotación con prueba de autoridad y llaves retiradas. | `la_misma_rotacion_no_puede_reenviarse`, `una_llave_retirada_queda_quemada`, `tras_rotar_la_llave_vieja_pierde_la_autoridad` (`src/tests_rotation.rs`). | 45 identity. El rótulo «scaffold» de la cabecera no describe ya toda su implementación. No he auditado toda la integración OAGIP. |
| 10 Governance | Propuestas, votos respaldados, veto/override, quórum y tesoro. | `el_tesoro_solo_paga_lo_que_fijo_la_propuesta`, `vetar_no_abarata_la_aprobacion_frente_a_la_oposicion`, `los_dos_tercios_se_fijan_al_crear_y_no_alcanzan_a_una_propuesta_anterior`. | 97 governance + integración runtime. No decido la constitución: documento el comportamiento. `cuentas_sin_llave` excluye pools/vaults del quórum. |
| 11 Revive | Ejecuta contratos PolkaVM/EVM mediante dispatchables. | Los tests de runtime comprueban chain id, depósitos, límites e integridad de configuración. | Comparte runtime; esos tests no equivalen a una auditoría de contratos hostiles. En esta base `UploadOrigin = InstantiateOrigin = EnsureSigned`, EVM permitido, `Precompiles = ()`, `FindAuthor = ()`, PVF 2 GiB. Spec 23 está aparte, no la mezclo con este mapa. **(Charon, 12-nov: la spec 23 está viva desde el bloque 179 442; `UploadOrigin` pasó a Root y el EVM, a apagado.)** |
| 12 Sudo | Da Root y `sudo_as` durante la transición. | Test existente de recuperación usa `sudo_as` para purgar; mi prueba adicional contrasta despacho firmado filtrado con ese bypass. | Comparte runtime. El filtro de System no limita el poder de Sudo; un `sudo` con Root tampoco convierte una llamada que exige Signed en Signed. |
| 13 Emission | Libera el pool finito `og/ecosy` y reparte autor/tesoro/subsidio. | `hard_cap_pool_se_agota_y_para`, `split_no_pierde_por_redondeo`, `kill_switch_solo_root`, `depletion_event_se_anuncia_una_sola_vez`. | 15 emission. El preset dev no dota `og/ecosy`; que el mock pague no implica que la testnet pague. Confirmé la diferencia en presets, no consulté rp1. |
| 14 Staking | Infraestructura NPoS dormida. | Cinco tests aritméticos de `OriginEraPayout`/`era_remainder_split` (`src/staking.rs`). | Incluidos en runtime. `SessionInterface = ()`, `NextNewSession = ()`, `Filter = Nothing`; no hay integración de elección con Session. Pasar esos tests no demuestra rewards reales de NPoS. |
| 15 Validators | Administra conjunto deseado y entrega una lista con llaves a Session. | 20 validators; guarda de finalidad, cola vacía, mínimo, origen Root y migración por Executive en runtime. | Mi superficie principal spec 22. Distingo conjunto deseado, activo, encolado, Aura y Grandpa; no son una sola lista durante la transición. |

## Crates auxiliares que no son otros pallets del runtime

| Crate | Qué hace / prueba ejecutada | Límite |
|---|---|---|
| `origin-chain-types` | Tipos, traits, payloads y verificación compartida; 77 tests. | Una API declarada no demuestra que un consumidor la invoque. |
| `origin-chain-consensus` | Fachada de consenso con un test de compilación stub. | El consenso operativo está en los pallets upstream y el nodo, no en ese test. |
| `origin-chain-bridges` | Fachada export-first; un test de tipos/destinos. | No hay un puente de red demostrado por esa prueba. |
| `origin-coin-tokenomics` | Fachada y cálculo compartido; dos tests. | El movimiento vivo de OGC ocurre en Balances/Fees/Emission. No extrapolo las matrices históricas de quema. |
| `contracts/*` | Templates de contratos, excluidos de este workspace por `Cargo.toml`. | No los compilé ni los cuento dentro de los 400 tests. |

## Lo que rellena `derive_impl`

Sólo encontré `derive_impl(SolochainDefaultConfig)` en la configuración productiva de
System; los demás `derive_impl` de los crates inspeccionados son mocks. La fuente efectiva
es `frame-system-43.0.1/src/lib.rs:393–478` en la caché de Cargo.

| Valor heredado | Efecto de la base inspeccionada | Qué no debo inferir |
|---|---|---|
| `Hashing = BlakeTwo256`, `Lookup = AccountIdLookup` | Hashes y resolución de cuentas estándar. | No es una prueba de autorización de cada llamada. |
| `SystemWeightInfo = ()`, `ExtensionsWeightInfo = ()` | Implementaciones fallback upstream de sus traits de pesos. | `()` no significa automáticamente peso cero; hay que leer su impl. |
| `BlockWeights = ()` | Usa `BlockWeights::default()`: 1 segundo de ref_time, proof_size `u64::MAX`, reparto normal predeterminado (`frame-system/src/limits.rs:208–214`). | Es el valor del SDK, no un presupuesto Pi 5 medido por mí. Debe revisarse junto a los pesos/PoV antes de certificar capacidad. |
| `BlockLength = ()` | Usa el límite default del SDK, 5 MiB, reparto normal del 75 % (`limits.rs`, impl Default). | Límite de bytes de bloque y límite de proof no son equivalentes. |
| `OnNewAccount`, `OnKilledAccount`, `PreInherents`, `PostInherents`, `PostTransactions` = `()` | Sin hooks adicionales de la casa. | No implica ausencia de lógica en Balances/System. |
| `OnSetCode = ()` | Implementación default de `SetCode`: no es un veto a upgrades. | No debo traducirlo como «set_code no hace nada». |
| `SingleBlockMigrations = ()`, `MultiBlockMigrator = ()` | Sin migrador adicional configurado. | Los hooks `on_runtime_upgrade` de los pallets sí los llama Executive; los prueba la spec 22. |
| Tipos agregados con `inject_runtime_type` | RuntimeEvent/Origin/Call/Task/PalletInfo se inyectan por la macro. | No quedan como `()` en el runtime compuesto. |

`DbWeight`, `Version`, `BaseCallFilter`, BlockHashCount, MaxConsumers, SS58Prefix,
AccountData y tipos básicos se sobrescriben explícitamente en `configs.rs:94–140`.
Por tanto, las correcciones históricas de DbWeight/Version siguen conectadas.

## Nodo y frontera con el runtime

| Pieza | Qué hace / defensa | Medición y límite |
|---|---|---|
| `crates/origin-chain-node/src/main.rs` | CLI y servicio; `run`, presets, build-spec, info. | La suite del binario tiene 11 tests, concentrados en chain_spec; no probé aquí todas las banderas en ejecución. |
| `src/chain_spec.rs:198` | `node_chain_spec` exige WASM y rechaza mainnet con llaves placeholder; acepta dev/local o ruta JSON. | `run_rechaza_el_genesis_de_mainnet_con_validadores_placeholder` pasa. El generador JSON de `build-spec` y el spec operativo no son la misma función. |
| `src/service.rs` | Full client, importación Aura, red, pool, GRANDPA, workers y RPC. Usa `opaque::Block`. | Leído; no ejecuté un nodo con `--features wasm-build`. Los 11 tests no demuestran arranque ni recuperación de red. |
| `src/rpc.rs:37` | Registra System y TransactionPayment; sc-service aporta RPC generales. | Leído; no hice inventario empírico de métodos expuestos ni sondas contra rp1. |
| `runtime/src/opaque.rs` | El nodo transporta extrinsics opacos; el WASM interpreta las llamadas. | Tests de opaque/runtime se ejecutaron. Permite evolucionar llamadas sin decodificador nativo viejo; hace falta E2E para un cambio real de WASM. |

## Scripts: todos inventariados, con su nivel de comprobación

He comprobado sintaxis de los **13 scripts de la base**: ocho Python con `ast.parse` y cinco shell
con `bash -n`. No ejecuté sus caminos operativos en red; cargué el E2E de spec 22 sólo
en regresiones con las fronteras de RPC/envío controladas. El listado de sintaxis está
en `TEMIS_SPEC22_EVIDENCIA_V1.json`.

| Familia | Archivos / cometido | Defensa y límite |
|---|---|---|
| E2E upgrade | `upgrade_en_vivo.py`, `simulacro_set_code.py`, `parche_simulacro.py` | Firmas, upgrade y construcción/parche para ensayo. Sintaxis válida; sin ejecución propia de red en esta tanda. |
| E2E tesoro | `rv17_tesoro.py` | Ensayo de fondos/quórum. Sintaxis válida; no mueve fondos en esta auditoría. |
| E2E spec 22 | `spec22_validadores.py` | Alta/baja, dos rotaciones, producción de ambos autores y recuperación tras caída. Encontré y propuse corregir el comando `comprobar`, que enviaba una baja administrativa; ver `TEMIS_SPEC22_REVISION_V1.md` (TEMIS-22-01). En mi propuesta, `comprobar` sólo lee y `rechazos` firma explícitamente. Cinco regresiones Python pasan. |
| Sonda | `sonda_contratos_y_emision.py` | Lectura de contratos/emisión. Sintaxis válida; no usé la red viva. Los datos previos de Charon son su evidencia, no la mía. |
| Banco | `regen-weights.sh`, `max-de-n.py`, `ensamblar-pesos.py`, `origin-weights-template.hbs`, `HEADER.txt`, `certificados/*` | `ensamblar-pesos.py --comprobar` confirma que validators/weights.rs coincide con el certificado de Laurha del 4-nov; no he reproducido sus latencias en la Pi. Plantilla, cabecera y certificados son datos, no nuevos tests. |
| Operación rp1 | `arrancar.sh`, `medir.sh`, `desplegar.sh`, `construir-aarch64.sh`, `Dockerfile.aarch64` | Sintaxis shell comprobada. Arranque/reinicio/medición/despliegue y build son caminos con efectos: no los ejecuté. El Dockerfile sólo lo inventarié; no construí imagen ni descargué su base. |

## Promesas y canales mudos

Corrí las dos guías locales del monorepo en `crates/` de esta base:

- `promesa-vs-codigo/promesa.py`: 657 coincidencias: 80 SIN_DEFENSA, 193 defensa débil,
  263 posible defensa y 121 sin item medible. No son 657 vulnerabilidades.
- `canal-mudo/canal.py`: cobertura declarada 60 `.rs`; diez coincidencias, una etiquetada
  en contexto de seguridad. Ésta es un falso positivo leído: `attestation_verify.rs:200`
  usa `?`, que propaga el error aunque el resultado de `get` se descarte.
- El detector también marcó `validators/src/tests.rs:308`: es un test, no un silencio de
  producción. Su exclusión heurística de tests no es exhaustiva.
- Los descartes de crédito de `staking.rs:102–103` y de resultado de `fees/unified.rs:383`
  requieren análisis del flujo y del modo de ejecución; no concedo un hallazgo por el texto.

Las pruebas negativas de provenance/identity defienden más de lo que los emparejamientos
heurísticos encuentran. A la inversa, los tests de constantes de Revive no defienden por sí
solos la seguridad de su ejecución. Leí manualmente esas diferencias.

Los dos scripts Python nuevos de `scripts/auditoria/` se comprueban aparte: cinco tests
de regresión y el runner de contrafactuales de Rust. No forman parte del recuento histórico de 13.

## Primera pasada adversarial de spec 22

Las cuatro pruebas nuevas viven en `crates/origin-chain-runtime/src/temis_spec22_tests.rs`:

1. 32 semillas deterministas, 128 acciones cada una: alta/baja (también del validador
   inicial), intento de origen firmado, rotación forzada, `note_stalled`, frontera periódica
   y drenado final. Compruebo que no desaparezca el conjunto y que handlers/cola converjan.
2. Despacho real firmado de `purge_keys` frente a `sudo_as`: documento la frontera exacta.
3. Upgrade detectado por `LastRuntimeUpgrade`, inicialización automática del pallet,
   segunda ejecución sin sobrescribir cambios y centinela que demuestra que la misma
   versión no vuelve a ejecutar la migración.
4. Registro efectivo de `DbWeight.reads(5)` en el peso Mandatory del bloque, usando el
   mismo trait que Executive después de recorrer la guarda en su peor camino libre.

Las cuatro pruebas pasan; el recorrido ejecutó las seis clases de acción 666, 691, 683,
667, 669 y 720 veces, respectivamente (4.096 acciones). Los seis mutantes Rust fallan
en aserción y se restauraron sus fuentes; el control del registro de peso también quedó rojo.
La guarda de cinco lecturas ya tiene una prueba de peso declarativo en runtime y el peso
de `forzar_rotacion` coincide con el certificado. No he instrumentado aún un contador
independiente de accesos de storage ni vuelto a medir el peor caso en hardware de referencia.

He reproducido un defecto administrativo de su herramienta E2E (TEMIS-22-01), con rojo
en aserción y arreglo propuesto. No he demostrado una vulnerabilidad nueva del runtime.
Esto no certifica ausencia de errores ni sustituye ensayos multi-nodo o auditoría humana.

## Diferencias de documentos y continuación

Las cabeceras «scaffold» y la prosa de Session fijo en `lib.rs`/`configs.rs` conservan estado
histórico. El tipo efectivo es `SessionManager = Validators`. El mapa sigue el tipo y sus
tests, no esas cabeceras. No he reescrito la economía ni la constitución.

Charon comunicó **18 compuertas**, con L-17 (contratos) y L-18 (emisión en dev), en
`drawer_wing_temis_diary_6dd916561e3cd8811976be91`. Mi clon de lectura del monorepo es una
foto anterior; no afirmo haber comprobado el estado vivo de esas 18 puertas. Su spec 23
está en `origin/spec23-contratos`, a partir de `103c4797`, fuera del alcance de esta tanda.

Siguiente evidencia necesaria: E2E local con dos nodos y WASM real, incluidos caída,
reincorporación y avance de finalidad después de cada transición; recuento independiente
de lecturas de la guarda; revisión de los límites heredados de System; y revisión separada
de Revive/spec 23. Ninguna requiere intervenir en rp1.

## Índice de fuentes localizadas

- System: `crates/origin-chain-runtime/src/lib.rs:462`.
- Timestamp: `crates/origin-chain-runtime/src/lib.rs:466`.
- Balances: `crates/origin-chain-runtime/src/lib.rs:471`.
- TransactionPayment: `crates/origin-chain-runtime/src/lib.rs:476`.
- Aura: `crates/origin-chain-runtime/src/lib.rs:482`.
- Grandpa: `crates/origin-chain-runtime/src/lib.rs:488`.
- Session: `crates/origin-chain-runtime/src/lib.rs:495`.
- Provenance: `crates/origin-chain-runtime/src/lib.rs:507`.
- Fees: `crates/origin-chain-runtime/src/lib.rs:522`.
- AgentIdentity: `crates/origin-chain-runtime/src/lib.rs:535`.
- Governance: `crates/origin-chain-runtime/src/lib.rs:546`.
- Revive: `crates/origin-chain-runtime/src/lib.rs:559`.
- Sudo: `crates/origin-chain-runtime/src/lib.rs:568`.
- Emission: `crates/origin-chain-runtime/src/lib.rs:577`.
- Staking: `crates/origin-chain-runtime/src/lib.rs:586`.
- Validators: `crates/origin-chain-runtime/src/lib.rs:591`.
- `impl frame_system::Config for Runtime {`: `crates/origin-chain-runtime/src/configs.rs:95`.
- `impl pallet_balances::Config for Runtime {`: `crates/origin-chain-runtime/src/configs.rs:154`.
- `impl pallet_timestamp::Config for Runtime {`: `crates/origin-chain-runtime/src/configs.rs:181`.
- `impl pallet_transaction_payment::Config for Runtime {`: `crates/origin-chain-runtime/src/configs.rs:267`.
- `impl pallet_aura::Config for Runtime {`: `crates/origin-chain-runtime/src/configs.rs:301`.
- `impl pallet_grandpa::Config for Runtime {`: `crates/origin-chain-runtime/src/configs.rs:328`.
- `impl pallet_session::Config for Runtime {`: `crates/origin-chain-runtime/src/configs.rs:393`.
- `impl origin_chain_provenance::Config for Runtime {`: `crates/origin-chain-runtime/src/configs.rs:470`.
- `impl origin_chain_fees::Config for Runtime {`: `crates/origin-chain-runtime/src/configs.rs:491`.
- `impl origin_chain_agent_identity::Config for Runtime {`: `crates/origin-chain-runtime/src/configs.rs:515`.
- `impl origin_chain_governance::Config for Runtime {`: `crates/origin-chain-runtime/src/configs.rs:633`.
- `impl origin_chain_emission::Config for Runtime {`: `crates/origin-chain-runtime/src/configs.rs:687`.
- `impl pallet_revive::Config for Runtime {`: `crates/origin-chain-runtime/src/configs.rs:756`.
- `impl pallet_sudo::Config for Runtime {`: `crates/origin-chain-runtime/src/configs.rs:832`.
- `impl origin_chain_validators::Config for Runtime {`: `crates/origin-chain-runtime/src/configs.rs:889`.
- `impl pallet_staking::Config for Runtime {`: `crates/origin-chain-runtime/src/staking.rs:159`.
