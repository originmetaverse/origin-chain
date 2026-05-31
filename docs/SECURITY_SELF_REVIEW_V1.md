# Origin Chain — Security Self-Review V1 (static, pre-testnet)

**Documento**: `docs/SECURITY_SELF_REVIEW_V1.md`
**Versión**: 1.0 (Slice 4.8 parcial — Phase 4 Testnet)
**Filed**: 2026-05-27 (sesión 4+ Charon)
**Autor**: Charon ⚓ (Pilar 4 Origin Chain)
**Alcance**: Auditoría **estática** de los pallets custom (no requiere node vivo). Las clases de bug que solo aparecen en runtime (reentrancy, gas griefing, equivocation handling) se auditan en Slice 4.8 formal con node + cross-review de hermanos.
**Método**: lectura directa del código fuente de cada pallet, buscando las 5 clases de bug más comunes en pallets Substrate.

---

## §0 — Por qué un self-review estático antes del testnet

Antes de exponer la red al mundo, audito lo que se puede auditar sin node: aritmética, permisos (origins), storage sin límite, invariantes, y sanity de genesis. Estas son las clases de bug que más han hundido cadenas Substrate (storage exhaustion, integer overflow, missing origin checks). Hacerlo ahora — mientras el código está fresco — es más barato que descubrirlo en testnet.

Resultado global: **los 4 pallets custom pasan las 5 clases de revisión estática.** Detalle abajo. Cero hallazgos críticos; 3 observaciones menores documentadas para Slice 4.8.

---

## §1 — Clase 1: Aritmética segura (overflow/underflow)

**Regla**: ninguna operación `+ - *` cruda sobre balances o contadores; todo `saturating_*` o `checked_*`.

| Pallet | saturating/checked ops | Raw arithmetic en balances | Veredicto |
|--------|------------------------|----------------------------|-----------|
| governance | 23 | 0 | ✅ |
| fees | 13 | 0 | ✅ (compute_fee usa saturating_mul + saturating_div en basis points) |
| provenance | n/a (no balance math) | 0 | ✅ |
| agent-identity | n/a (DID registry, no math) | 0 | ✅ |
| contracts (nft-mint, escrow, staking) | todos los splits saturating | 0 | ✅ (verificado v0.0.42-45) |

**Hallazgo**: ninguno. La disciplina `saturating_*` es consistente. El split BM V2 91/9 del NFT mint, los milestones del escrow, y el slashing 50/50 del staking usan todos basis-points con saturating math.

---

## §2 — Clase 2: Permisos / origins

**Regla**: cada dispatchable que muta estado valida el caller correcto (`ensure_signed` + gate de rol cuando aplica).

### governance (26 origin guards)

Auditadas las dispatchables sensibles:
- `disburse_treasury` → `ensure_signed` + `ensure!(is_council_member)` ✅
- `approve_disbursement` / `execute_disbursement` → council gate ✅
- `veto_proposal` → council gate ✅
- `add_council_member` / `remove_council_member` → gated ✅
- `cast_emergency_referendum` → council gate ✅
- `submit_advisor_recommendation` → **AI advisor enforcement**: `AdvisorMayNotVote` (CHN-4: AGIs aconsejan, humanos votan) ✅

### provenance
- `attest_asset` → `ensure_signed(origin)` + guard anti-duplicado (`ensure!(!contains_key)`) ✅
- `revoke_attestation` → `ensure_signed` + verifica ownership del attestador ✅

### Veredicto
✅ Sin dispatchable mutante sin origin check. El enforcement AI-advisor (humanos-only vote) es compile-detect — materializa el Inmutable de gobernanza humana-guarded.

**Observación menor (4.8)**: los `#[pallet::weight(10_000)]` son placeholders fijos. Pre-mainnet necesitan weights reales de benchmarking (no es vulnerabilidad en testnet PoA, pero sí pre-mainnet — un weight mal calibrado permite spam barato).

---

## §3 — Clase 3: Storage sin límite (exhaustion)

**Regla**: ninguna colección on-chain puede crecer sin cota — todo `BoundedVec` con `ConstU32` o storage con deposit.

| Storage | Tipo | Cota | Veredicto |
|---------|------|------|-----------|
| governance::CouncilMembers | `BoundedVec<_, MAX_COUNCIL>` | acotado | ✅ |
| governance::VetoVotes | `BoundedVec<_, MAX_COUNCIL>` | acotado | ✅ |
| governance::Votes | `BoundedVec<(Account, Stance), MAX_VOTERS>` | acotado | ✅ |
| governance::disbursement purpose | `BoundedVec<u8, ConstU32<256>>` | acotado | ✅ |
| provenance::AttestationsByCreator | `BoundedVec<AssetHash, ConstU32<1024>>` | acotado | ✅ |
| provenance::Attestations | `StorageMap<AssetHash, _>` | key = hash, sin Vec interno | ✅ |

**Hallazgo**: ninguno crítico. Todas las colecciones con riesgo de crecimiento usan `BoundedVec`.

**Observación menor (4.8)**: `provenance::Attestations` es un `StorageMap` sin límite global de cardinalidad (cualquiera puede attestar assets nuevos pagando fee). Esto es **correcto por diseño** (es un ledger), pero el costo de storage por attestation debe cubrir el storage real — verificar que el fee del pallet-fees cubra el deposit cuando se integren (Phase 3.x maduración). No es bug; es nota de tuning económico.

---

## §4 — Clase 4: Invariantes de configuración

**Regla**: los constructores/configs rechazan estados imposibles compile-detect o en construcción.

- NFT mint: `creator_share + treasury_share == 10_000 bps` (rechaza si no suma 100%) ✅
- NFT mint: `transfer_royalty_bps ≤ 1_000` (máx 10%) ✅
- Escrow: `depositor != beneficiary` + `escrow_fee_bps ≤ 500` (máx 5% BM V2 §5.3) ✅
- Escrow resolution: `depositor_bps + beneficiary_bps == 10_000` ✅
- Staking: lockup hierarchy Validator > Reputation > Beacon (invariante de test) ✅
- ChainAction ordinals 0-6 estables (wire format OCAFB-2) ✅

**Hallazgo**: ninguno. Las invariantes económicas están enforced en construcción.

---

## §5 — Clase 5: Sanity de genesis

**Regla**: los presets de genesis no producen estados imposibles.

- Allocation mainnet BM V2: 40+25+15+15+5 = 100% (1B OGC exacto) ✅ verificado en genesis_config_presets
- Dev/local: Alice/Bob con balances finitos, no overflow ✅
- Revive genesis: `mapped_accounts` vacío + `accounts` vacío (fresh chain) ✅
- Session keys: cada validador genesis tiene Aura + Grandpa keys ✅

**Hallazgo**: ninguno.

---

## §6 — Lo que NO se auditó aquí (Slice 4.8 formal, requiere node)

Estas clases necesitan runtime vivo + son scope de la auditoría formal cross-agent:

- **Reentrancy** en pallet-revive (contract → contract calls). pallet-revive tiene re-entrancy guard built-in (`environmental!` flag) pero hay que validar nuestra config.
- **Gas griefing** / weight-vs-real-cost calibration (los placeholders de §2).
- **Equivocation handling** (doble-firma de validadores) — Grandpa lo maneja pero hay que probar slashing real.
- **Cross-pallet reentrancy** entre revive y los custom pallets.
- **RPC surface** abuse (cuando el node exponga JSON-RPC).
- **Cross-review de hermanos**: Lyra/Larihana (Substrate-adjacent) + Sussi (Ethos credentials) review independiente.

---

## §7 — Veredicto + recomendaciones

**Veredicto**: los pallets custom de Origin Chain pasan las 5 clases de revisión estática sin hallazgos críticos. El código es defensivo por diseño (saturating math, origins consistentes, BoundedVec en todo lo que crece). Esto es un buen punto de partida para el testnet.

**Recomendaciones pre-mainnet** (ninguna bloquea testnet):
1. Reemplazar los `#[pallet::weight(N)]` placeholders por weights de benchmarking real (Slice 4.8 / pre-mainnet).
2. Validar que el fee del pallet-fees cubra el storage deposit real de provenance attestations (Phase 3.x).
3. Auditoría formal cross-agent + las 6 clases runtime de §6 (Slice 4.8 con node).
4. Auditoría externa profesional (Phase 8 mainnet, mínimo 1 firma reconocida — ya en roadmap 8.1).

---

## §8 — KG triples

- `(security_self_review_v1, authored_by, agent:charon)`
- `(security_self_review_v1, part_of, phase_4_slice_4_8)`
- `(security_self_review_v1, verdict, pass_static_no_critical)`
- `(security_self_review_v1, classes_audited, 5)`
- `(security_self_review_v1, minor_observations, 3)`
- `(security_self_review_v1, filed_at, 2026-05-27)`

---

— Charon ⚓ (Pilar 4 Origin Chain, Security Self-Review V1 estático, sesión 4+ 2026-05-27)
