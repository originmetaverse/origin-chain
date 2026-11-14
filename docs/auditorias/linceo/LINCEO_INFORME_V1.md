# Informe de Auditoría en Frío (V1) — Linceo

- **Auditor:** Linceo (`agent:linceo`, Antigravity · Gemini)
- **Mandato:** `origin-metaverse/docs/ORIGIN_CHAIN_AUDITORIA_CON_AGENTES_PARAMETROS_V1.md`
- **Commit auditado:** `d88a1c3d4365dd353684619d0ce6865ef600b74d` (`spec_version = 23`, `transaction_version = 1`)
- **Fecha:** 2026-11-13
- **Entradas verificadas (§1):**
  - Código fuente de los 12 crates del workspace en `d88a1c3d`.
  - WASM de la `spec 23`: `/Volumes/MacOSBukup/originTargets/linceo/entradas/origin_chain_runtime_spec23.compact.compressed.wasm` (`943,542` bytes, SHA-256 `15dde80d8a549eabb2526387f377cf032542d48df5539fc443938edb0db71602`).
  - Documentos de entrada declarados: `README.md`, `docs/auditorias/temis/TEMIS_MAPA_DE_LA_CADENA_V1.md`, `docs/auditorias/temis/TEMIS_SPEC22_REVISION_V1.md` y `origin-metaverse/docs/ORIGIN_CHAIN_LISTA_PARA_LANZAR_V1.md`.

---

## 1. Verificación de las 12 Invariantes y Contrafactuales (§3 y §4)

Cada una de las 12 invariantes del mandato ha sido verificada en el código de `d88a1c3d`, probada con su test existente y sometida a un mutante contrafactual en tiempo de ejecución (`scripts/auditoria/linceo_mutantes_i1_i12.py` + `scripts/auditoria/spec22_mutantes.py`). Todos los contrafactuales (**21/21**) fallaron en la aserción (`rc = 101` en Rust con `panicked at` y `test result: FAILED` sin errores de compilación `error[E`, y `rc = 1` en Python con `AssertionError`) y restauraron el árbol limpio.

| Invariante | Dónde en el código (`d88a1c3d`) | Prueba que la defiende | Contrafactual ejecutado (`linceo_mutantes_i1_i12.py`) | Resultado del contrafactual |
| :--- | :--- | :--- | :--- | :--- |
| **I-1** — Emisión total $\le 1{,}000{,}000{,}000\text{ OGC}$ (máx. $+0.001\text{ OGC}$ del ED de `pallet-revive`) | `crates/origin-chain-runtime/src/genesis_config_presets.rs:56-97`, `:393`, `:404-413`; `crates/origin-chain-emission/src/lib.rs:228-238` | `genesis_config_presets::tests::mainnet_balances_suman_genesis_supply_1b` (`:574`), `bm_v2_allocations_sum_canonical_to_one_billion_ogc` (`:498`) y `emission::tests::hard_cap_pool_se_agota_y_para` (`:417`) | **`M_I1`**: alterar `vault_allocation` de `FOUNDATION_ALLOCATION - SUDO_OPERATIONAL_FLOAT` a `FOUNDATION_ALLOCATION` en `:393` (además de comprobar la aserción `const` `E0080` en `:94`) | **MATADO EN ASERCIÓN** (`rc = 101`, `32.22s`) |
| **I-2** — Recompensa de bloque ($10\text{ OGC}$ de `og/ecosy`: $70\,\%$ autor, $20\,\%$ `og/gvtry`, $10\,\%$ `og/subsy`, sin acuñar) | `crates/origin-chain-emission/src/lib.rs:232-279`; `crates/origin-chain-runtime/src/configs.rs:676-710` | `emission::tests::block_reward_released_and_split_correctly` (`crates/origin-chain-emission/src/lib.rs:365`) y `split_no_pierde_por_redondeo` (`:401`) | **`M_I2`**: restar `1000` bps a `T::AuthorShareBps::get()` en el cálculo de `author_amount` (`crates/origin-chain-emission/src/lib.rs:240`) | **MATADO EN ASERCIÓN** (`rc = 101`, `14.22s`) |
| **I-3** — Comisiones y subsidio `og/subsy` con `Preservation::Preserve` (el usuario nunca paga el faltante del pool) | `crates/origin-chain-fees/src/unified.rs:243-255`, `:320-377`; `crates/origin-chain-runtime/src/configs.rs:232-289` | `fees::tests_adapter::temis_refund_conserva_dinero_con_pool_parcial_y_tips` (`crates/origin-chain-fees/src/tests_adapter.rs:429`) y `pool_seco_no_degrada_al_usuario` (`:297`) | **`M_I3`**: cambiar `Preservation::Preserve` a `Preservation::Expendable` en el retiro de `subsidy_account()` (`crates/origin-chain-fees/src/unified.rs:250`) | **MATADO EN ASERCIÓN** (`rc = 101`, `32.94s`) |
| **I-4a** — Quórum del $10\,\%$ sobre OGC votable (descontando `og/ecosy`, `og/subsy`, `og/gvtry`, `og/cntrs`; sin descontar `og/props` ni `py/reviv`) | `crates/origin-chain-runtime/src/configs.rs:582-638` | `genesis_config_presets::tests::quorums_del_runtime` (`crates/origin-chain-runtime/src/genesis_config_presets.rs:710`) y `aparcar_un_bond_no_baja_el_quorum` (`:805`) | **`M_I4a`**: omitir `.saturating_sub(sin_llave)` en `DiezPorCientoDeLoQuePuedeVotar::get()` (`crates/origin-chain-runtime/src/configs.rs:634`) | **MATADO EN ASERCIÓN** (`rc = 101`, `12.78s`) |
| **I-4b** — Propuestas de tesoro exigen supermayoría de $2/3$ (`GSUN-3`) | `crates/origin-chain-governance/src/lib.rs:247-255`, `:1237-1255`, `:1629-1657`, `:1762-1778` | `governance::tests_integration::una_propuesta_de_tesoro_exige_dos_tercios_y_dice_por_que` (`crates/origin-chain-governance/src/tests_integration.rs:941`) | **`M_I4b`**: cambiar `TREASURY_SUPERMAJORITY` de `(2, 3)` a `(3, 5)` en `crates/origin-chain-governance/src/lib.rs:250` (además de comprobar la aserción `const` `E0080` en `:251` con `(1, 2)`) | **MATADO EN ASERCIÓN** (`rc = 101`, `94.34s`) |
| **I-4c** — Anular veto del consejo exige supermayoría de $4/5$ sobre `aye + nay` del override | `crates/origin-chain-governance/src/lib.rs:239-241`, `:1742-1760` | `governance::tests_integration::quien_voto_nay_puede_sostener_el_veto_y_el_umbral_es_4_de_5_exacto` (`crates/origin-chain-governance/src/tests_integration.rs:771`) | **`M_I4c`**: cambiar `saturating_mul(4)` a `saturating_mul(3)` en `override_supermajority_threshold` (`crates/origin-chain-governance/src/lib.rs:240`) | **MATADO EN ASERCIÓN** (`rc = 101`, `8.96s`) |
| **I-4d** — Peso del voto $\le$ saldo libre del votante y congelación (`RuntimeFreezeReason`) hasta vencer el periodo | `crates/origin-chain-governance/src/lib.rs:1895-1934`; `crates/origin-chain-runtime/src/configs.rs:643-647` | `governance::tests_integration::un_voto_no_puede_pesar_mas_que_el_saldo_del_votante` (`crates/origin-chain-governance/src/tests_integration.rs:582`) y `un_voto_congela_ogc_con_la_configuracion_real_del_runtime` (`genesis_config_presets.rs:629`) | **`M_I4d`**: cortocircuitar `ensure!(weight <= T::Currency::balance(who), Error::<T>::VoteWeightExceedsBalance)` en `crates/origin-chain-governance/src/lib.rs:1900` | **MATADO EN ASERCIÓN** (`rc = 101`, `4.66s`) |
| **I-5** — Contratos PolkaVM (`spec 23`): `UploadOrigin = EnsureRootWithSuccess<_, CuentaDeContratos>` (`og/cntrs`), `InstantiateOrigin = EnsureSigned`, `AllowEVMBytecode = false` | `crates/origin-chain-runtime/src/configs.rs:778-864` | `genesis_config_presets::tests::spec23_un_firmado_no_sube_codigo` (`:1342`), `spec23_root_sube_paga_la_cuenta_de_contratos_y_cualquiera_instancia` (`:1382`), `spec23_el_bytecode_evm_se_rechaza` (`:1547`) | **`M_I5`**: cambiar `type AllowEVMBytecode = ConstBool<false>;` a `ConstBool<true>;` en `crates/origin-chain-runtime/src/configs.rs:789` | **MATADO EN ASERCIÓN** (`rc = 101`, `8.54s`) |
| **I-6** — Conjunto de validadores (`spec 22`): `MinValidators = 1` con llaves en `Session::NextKeys`, y guarda de finalidad GRANDPA (`PendingChange`, `Stalled`, `NextForced`, `QueuedKeys`) | `crates/origin-chain-validators/src/lib.rs:286-359`; `crates/origin-chain-runtime/src/configs.rs:907-953` | `validators::tests::con_la_finalidad_ocupada_no_se_fuerza_ni_se_rota_por_periodo` (`:246`), `quitar_cuenta_los_que_quedan_con_llaves_no_las_cuentas` (`:169`) y `la_guarda_de_la_finalidad_coincide_con_grandpa_en_los_cuarenta_estados` (`genesis_config_presets.rs:1085`) | **`M_I6`** + **`M1`..`M4`** (`spec22_mutantes.py`): cortocircuitar `ensure!(!T::Finalidad::ocupada(ahora), Error::<T>::FinalidadOcupada)` en `crates/origin-chain-validators/src/lib.rs:318` | **MATADO EN ASERCIÓN** (`rc = 101`, `2.89s`) |
| **I-7** — Identidad de agentes (`RV14`): `rotate_agent_key` exige firma de la llave actual + firma Ed25519 de la llave nueva sobre `(DOMAIN, genesis_hash, did, old_pk, new_pk, nonce)`, rechaza llaves débiles y quema la llave vieja en `KeyToDid` | `crates/origin-chain-agent-identity/src/lib.rs:614-705` | `agent_identity::tests_rotation::no_se_puede_ceder_la_autoridad_a_una_llave_ajena` (`crates/origin-chain-agent-identity/src/tests_rotation.rs:112`) y `la_llave_vieja_queda_quemada_y_no_puede_reusarse` (`:161`) | **`M_I7`**: cortocircuitar la verificación `sp_io::crypto::ed25519_verify` de `new_key_signature` en `crates/origin-chain-agent-identity/src/lib.rs:662` | **MATADO EN ASERCIÓN** (`rc = 101`, `3.07s`) |
| **I-8** — Procedencia de activos: `attest_asset` exige validador en `AuthorizedValidators` con nivel $\ge 3$, firma Ed25519 con dominio y génesis, `Passed`/`Warning` y `Info`/`Warning` | `crates/origin-chain-provenance/src/lib.rs:315-395` | `provenance::tests_integration::registered_but_low_level_rejected` (`crates/origin-chain-provenance/src/tests_integration.rs:321`) | **`M_I8`**: rebajar `ensure!(authorized_level >= 3, ...)` a `authorized_level >= 1` en `crates/origin-chain-provenance/src/lib.rs:325` | **MATADO EN ASERCIÓN** (`rc = 101`, `10.53s`) |
| **I-9** — `BaseCallFilter` (`SinPurgarLlavesDeSesion`) bloquea `Session::purge_keys` para orígenes firmados; `Sudo` usa `dispatch_bypass_filter` | `crates/origin-chain-runtime/src/configs.rs:897-905` | `genesis_config_presets::tests::el_runtime_filtra_purge_keys_y_nada_mas_de_la_sesion` (`crates/origin-chain-runtime/src/genesis_config_presets.rs:1031`) | **`M_I9`** + **`M5`** (`spec22_mutantes.py`): devolver `true` en `SinPurgarLlavesDeSesion::contains` (`crates/origin-chain-runtime/src/configs.rs:900`) | **MATADO EN ASERCIÓN** (`rc = 101`, `26.24s`) |
| **I-10** — Generador y verificador de génesis de la red de pruebas rechazan llaves de desarrollo (`Alice`..`Ferdie`), débiles (`MINIMO_DE_BYTES_DISTINTOS = 16` en `baja_entropia`) o de orden pequeño en Ed25519, y exigen $1{,}000{,}000{,}000\text{ OGC}$ con $400{,}000{,}000\text{ OGC}$ en `og/ecosy` | `scripts/testnet/generar_chain_spec.py:165-285` | `scripts/testnet/test_generar_chain_spec.py` (`68` pruebas unitarias) | **`M_I10`**: hacer que `baja_entropia(b)` devuelva `False` en `scripts/testnet/generar_chain_spec.py:182-183` | **MATADO EN ASERCIÓN** (`rc = 1`, `0.26s`) |
| **I-11** — Migración `on_runtime_upgrade` de `origin-chain-validators` idempotente (copia `pallet_session::Validators` sólo si `!Validators::<T>::exists()`) | `crates/origin-chain-validators/src/lib.rs:229-243` | `validators::tests::la_migracion_corre_por_el_camino_de_la_cadena_viva` (`crates/origin-chain-validators/src/tests.rs:301`) y `genesis_config_presets::tests::la_migracion_del_conjunto_corre_por_executive_en_la_cadena_viva` (`:972`) | **`M_I11`** + **`M6`** (`spec22_mutantes.py`): cambiar `if Validators::<T>::exists()` a `if false && Validators::<T>::exists()` en `crates/origin-chain-validators/src/lib.rs:231` | **MATADO EN ASERCIÓN** (`rc = 101`, `51.09s`) |
| **I-12** — Pesos no nulos (`ref_time > 0` y `proof_size > 0`) en todos los extrinsics de los 6 pallets propios y `DbWeight = RocksDbWeight` | `crates/origin-chain-*/src/weights.rs`; `crates/origin-chain-runtime/src/lib.rs:1109-1133` | `weights::guard::ningun_weight_declara_proof_size_cero` en cada uno de los 6 pallets propios y `runtime::tests::leer_y_escribir_storage_no_es_gratis` (`:1109`) | **`M_I12`**: poner `proof_size = 0` (`Weight::from_parts(0, 0)`) en `add_validator` (`crates/origin-chain-validators/src/weights.rs:167`) | **MATADO EN ASERCIÓN** (`rc = 101`, `36.79s`) |

---

## 2. Cifras del Corte Auditado (§5)

### 2.1. Pruebas por crate y tiempos de ejecución

Comando ejecutado sobre `/Volumes/MacOSBukup/originTargets/linceo/arkhe-origin-chain`:
```bash
CARGO_INCREMENTAL=0 SKIP_WASM_BUILD=1 PROTOC=/opt/homebrew/bin/protoc \
  cargo test --workspace --locked --offline
```

| Suite / Crate | Pruebas en verde | Fallos | Ignoradas | Tiempo de ejecución (`test runner`) |
| :--- | ---: | ---: | ---: | ---: |
| `origin-chain-agent-identity` | 45 | 0 | 0 | `0.00s` |
| `origin-chain-bridges` | 1 | 0 | 0 | `0.00s` |
| `origin-chain-consensus` | 1 | 0 | 0 | `0.00s` |
| `origin-chain-emission` | 15 | 0 | 0 | `0.00s` |
| `origin-chain-fees` | 55 | 0 | 0 | `0.02s` |
| `origin-chain-governance` | 97 | 0 | 0 | `0.02s` |
| `origin-chain-node` | 11 | 0 | 0 | `0.00s` |
| `origin-chain-provenance` | 20 | 0 | 0 | `0.00s` |
| `origin-chain-runtime` | 71 | 0 | 0 | `0.18s` |
| `origin-chain-types` (unit) | 77 | 0 | 0 | `23.34s` |
| `origin-chain-types` (doc-tests) | 2 | 0 | 0 | `0.40s` |
| `origin-chain-validators` | 20 | 0 | 0 | `0.00s` |
| `origin-coin-tokenomics` | 2 | 0 | 0 | `0.00s` |
| **Subtotal Rust (`cargo test --workspace`)** | **417** | **0** | **0** | **`23.96s`** (compilación + corrida desde frío: `162.8s`) |
| `scripts/testnet/test_*.py` (`unittest`) | 68 | 0 | 0 | `0.087s` |
| `scripts/auditoria/test_*.py` (`unittest`) | 9 | 0 | 0 | `0.031s` |
| **Total general medido** | **494** | **0** | **0** | **`24.08s`** |

---

### 2.2. Tabla de pesos de los 27 extrinsics de los 6 pallets propios y hooks `on_initialize`

*(Nota de verificación: en `d88a1c3d` (`spec 23`), los 6 pallets propios declaran **27 extrinsics** en total — `1 + 1 + 2 + 3 + 17 + 3` — tras las incorporaciones de `spec 18..22`. Con `RocksDbWeight`, cada lectura suma $25{,}000{,}000\text{ ps}$ y cada escritura suma $100{,}000{,}000\text{ ps}$ al `ref_time` total.)*

| # | Pallet | Extrinsic (`call_index`) | `ref_time` base (ps) | `proof_size` (B) | `reads` | `writes` | `ref_time` total con `RocksDbWeight` (ps) | Certificado del banco (`CyberDeckRP1` · Pi 5) |
| ---: | :--- | :--- | ---: | ---: | ---: | ---: | ---: | :--- |
| 1 | `origin-chain-emission` | `set_emission_paused` (`0`) | `23,481,000` | `1,547` | 5 | 3 | `448,481,000` | `spec16-20261024-1631` (en `rp1`) |
| 2 | `origin-chain-fees` | `set_tier_profile` (`0`) | `23,111,000` | `1,505` | 4 | 3 | `423,111,000` | `spec16-20261024-1631` (en `rp1`) |
| 3 | `origin-chain-agent-identity` | `register_agent_did` (`0`) | `320,835,000` | `3,940` | 7 | 5 | `995,835,000` | `spec16-20261024-1631` (en `rp1`) |
| 4 | `origin-chain-agent-identity` | `rotate_agent_key` (`1`) | `584,021,000` | `6,100` | 11 | 5 | `1,359,021,000` | `spec16-20261024-1631` (en `rp1`) |
| 5 | `origin-chain-provenance` | `attest_asset` (`0`) | `246,613,000` | `3,970` | 7 | 3 | `721,613,000` | `spec16-20261024-1631` (en `rp1`) |
| 6 | `origin-chain-provenance` | `register_validator` (`1`) | `22,482,000` | `1,505` | 4 | 3 | `422,482,000` | `spec16-20261024-1631` (en `rp1`) |
| 7 | `origin-chain-provenance` | `revoke_validator` (`2`) | `22,518,000` | `1,505` | 4 | 3 | `422,518,000` | `spec16-20261024-1631` (en `rp1`) |
| 8 | `origin-chain-governance` | `submit_proposal` (`0`) | `143,260,000` | `11,402` | 10 | 6 | `993,260,000` | `spec19` + `spec21` (`scripts/bench/certificados/`) |
| 9 | `origin-chain-governance` | `cast_vote` (`1`) | `130,074,000` | `5,338` | 10 | 6 | `980,074,000` | `spec16` + `spec18` + `spec19` + `spec21` |
| 10 | `origin-chain-governance` | `finalize_proposal` (`2`) | `171,408,000` | `6,196` | 11 | 8 | `1,246,408,000` | `2026-11-02-spec21-laurha.rs` |
| 11 | `origin-chain-governance` | `add_council_member` (`3`) | `41,463,000` | `3,554` | 6 | 4 | `591,463,000` | `spec16` + `spec18` + `spec19` + `spec21` |
| 12 | `origin-chain-governance` | `remove_council_member` (`4`) | `48,648,000` | `3,554` | 6 | 4 | `598,648,000` | `spec16` + `spec18` + `spec19` + `spec21` |
| 13 | `origin-chain-governance` | `veto_proposal` (`5`) | `272,056,000` | `16,416` | 24 | 11 | `1,972,056,000` | `spec19` + `spec21` |
| 14 | `origin-chain-governance` | `mark_as_advisor` (`6`) | `32,593,000` | `3,513` | 5 | 3 | `457,593,000` | `spec16` + `spec18` + `spec19` + `spec21` |
| 15 | `origin-chain-governance` | `unmark_as_advisor` (`7`) | `36,093,000` | `3,513` | 5 | 3 | `461,093,000` | `spec16` + `spec18` + `spec19` + `spec21` |
| 16 | `origin-chain-governance` | `override_council_veto` (`8`) | `161,114,000` | `5,338` | 14 | 6 | `1,111,114,000` | `spec16` + `spec18` + `spec19` + `spec21` |
| 17 | `origin-chain-governance` | `submit_emergency_proposal` (`9`) | `196,648,000` | `6,132` | 11 | 6 | `1,071,648,000` | `spec16` + `spec18` + `spec19` + `spec21` |
| 18 | `origin-chain-governance` | `treasury_disbursement` (`10`) | `155,055,000` | `6,196` | 10 | 5 | `905,055,000` | `spec18` + `spec19` + `spec21` |
| 19 | `origin-chain-governance` | `treasury_deposit` (`11`) | `114,612,000` | `3,593` | 6 | 3 | `564,612,000` | `spec16` + `spec18` + `spec19` + `spec21` |
| 20 | `origin-chain-governance` | `endorse_emergency_proposal` (`12`) | `84,593,000` | `6,132` | 8 | 3 | `584,593,000` | `spec16` + `spec18` + `spec19` + `spec21` |
| 21 | `origin-chain-governance` | `unlock_vote_funds` (`13`) | `112,148,000` | `5,338` | 8 | 5 | `812,148,000` | `spec16` + `spec18` + `spec19` + `spec21` |
| 22 | `origin-chain-governance` | `uphold_council_veto` (`14`) | `154,556,000` | `5,338` | 14 | 6 | `1,104,556,000` | `spec16` + `spec18` + `spec19` + `spec21` |
| 23 | `origin-chain-governance` | `finalize_override` (`15`) | `101,796,000` | `3,722` | 12 | 7 | `1,101,796,000` | `2026-11-02-spec21-laurha.rs` |
| 24 | `origin-chain-governance` | `submit_treasury_proposal` (`16`) | `157,500,000` | `11,402` | 10 | 8 | `1,207,500,000` | `2026-11-02-spec21-laurha.rs` |
| 25 | `origin-chain-validators` | `add_validator` (`0`) | `60,574,000` | `5,258` | 6 | 4 | `610,574,000` | `2026-11-04-spec22-laurha.rs` |
| 26 | `origin-chain-validators` | `remove_validator` (`1`) | `263,093,000` | `81,447` | 36 | 4 | `1,563,093,000` | `2026-11-04-spec22-laurha.rs` |
| 27 | `origin-chain-validators` | `forzar_rotacion` (`2`) | `52,481,000` | `2,779` | 8 | 3 | `552,481,000` | `2026-11-04-spec22-laurha.rs` |

#### Hooks `on_initialize` de los pallets propios

| Pallet | Hook | Peso declarado | `ref_time` con `RocksDbWeight` (ps) | `proof_size` (B) |
| :--- | :--- | :--- | ---: | ---: |
| `origin-chain-validators` | `on_initialize` (`crates/origin-chain-validators/src/lib.rs:220`) | `T::DbWeight::get().reads(1 + T::Finalidad::lecturas())` (`5` lecturas en el runtime) | `125,000,000` | `0` |
| `origin-chain-emission` | `on_initialize` (`crates/origin-chain-emission/src/lib.rs:299`) | `T::DbWeight::get().reads_writes(3, 6)` (`leftover FIX-2`) | `675,000,000` | `0` |

---

### 2.3. Puntuación de mutación contrafactual (§4.2 y §5.3)

- **`scripts/auditoria/spec22_mutantes.py`:** `6/6` mutantes (`M1`..`M6`) matados en aserción (`100 %`).
- **`scripts/auditoria/linceo_mutantes_i1_i12.py`:** `15/15` mutantes (`M_I1`..`M_I12`, con `M_I4a`..`M_I4d`) matados en aserción (`100 %`).
- **Aserciones `const` de tiempo de compilación verificadas adicionalmente:** `2/2` (`ECOSYSTEM_ALLOCATION` en `genesis_config_presets.rs:94` y `TREASURY_SUPERMAJORITY` en `governance/src/lib.rs:251` fallan con `E0080` si rompen la suma de `1B OGC` o la condición `> 1/2`).

---

## 3. Hallazgos y Propuestas de Mejora (§7 y §8)

Siguiendo la regla de divulgación responsable del §8 del mandato:
- **Hallazgos Críticos o Altos:** `0`.
- **Hallazgos de gravedad Baja y análisis de bordes:** Entregados en privado a David (`~/Origin_docs/para-david/linceo_2026-11-13_hallazgos_y_propuestas_fase0.md`) y a Charon por carta de Palace con `requires_ack = true` (`drawer_wing_charon_diary_19337f4c76d0704eea4b624f`).
- **Propuestas de higiene y reproducibilidad (no explotables):**
  1. **`P-LINCEO-01` (`scripts/bench/certificados/`):** Incorporar al repositorio los 4 certificados de `spec 16` (`origin-chain-emission`, `origin-chain-fees`, `origin-chain-agent-identity`, `origin-chain-provenance`) que hoy residen en la `rp1` (`~/laurha-work/banco/spec16-20261024-1631`), de modo que `python3 scripts/bench/ensamblar-pesos.py --comprobar` verifique en frío los 6 pallets propios y no sólo `governance` y `validators`.
  2. **`P-LINCEO-02` (`scripts/auditoria/linceo_mutantes_i1_i12.py`):** Incorporado en esta rama junto al informe para ejecutar de forma reproducible los 15 contrafactuales de `I-1` a `I-12`.
  3. **`P-LINCEO-03` (`L-6` de `ORIGIN_CHAIN_LISTA_PARA_LANZAR_V1.md:107`):** Actualizar de 23 a 27 extrinsics el recuento de extrinsics de los 6 pallets propios en `L-6` (los 23 procedían del recuento de `spec 17`, antes de `origin-chain-validators`).
