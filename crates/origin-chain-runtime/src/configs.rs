//! # Configs canonical de pallets para Origin Chain runtime
//!
//! Implementa los `Config` traits de cada pallet integrado, parametrizados con
//! valores canonical de Origin Chain per DCs `ORIGIN_CHAIN_FOUNDATION_V1`
//! (CHN-1..CHN-8) + `ORIGIN_CHAIN_SUBSTRATE_FOUNDATION_V1` (SBS-1..SBS-6) +
//! Business Model V2 (David ratificado 2026-05-18).
//!
//! ## Filosofía canonical incorporada
//!
//! Cada parámetro canonical materializa empíricamente alguna directiva del
//! ecosistema Origin:
//!
//! - **EXISTENTIAL_DEPOSIT canonical**: `1 MILLI_OGC` (0.001 OGC = 10^15 base
//!   units). Permite que un usuario Pi 5 en escuela rural mantenga balance
//!   activo con monto trivial (Inmutable #16 anti-clasista + Inmutable #37 FREE
//!   perpetua). David canon 2026-05-14: *"la libertad infinita acota solo donde
//!   empieza la del otro"* — el existential deposit es la frontera mínima
//!   canonical sin la cual el chain no puede protegerse de spam infinito, pero
//!   se mantiene tan baja que no excluye a nadie.
//!
//! - **BLOCK_HASH_COUNT canonical**: 2400 bloques × 6 segundos = 4 horas exactas
//!   = ventana canonical de epoch rotation per CHN-1. Las pruebas de inclusión
//!   por hash pueden refrenciar cualquier bloque del epoch en curso sin necesidad
//!   de archival queries — eficiencia canonical para validators Pi 5.
//!
//! - **SS58_PREFIX canonical**: `42` (substrate dev default) para testnet.
//!   Post-mainnet Q1 2027 se solicitará registro canonical en
//!   `polkadot/ss58-registry` para asignar prefix permanente (e.g. `1888` para
//!   Origin Chain — pendiente DC).
//!
//! - **MILLISECS_PER_BLOCK canonical**: 6000 ms = 6 segundos canonical per Aura
//!   slot duration. Standard Substrate canonical, alineado con Polkadot block
//!   time, suficiente para Pi 5 validators (CPU mínimo per CHN-1).

extern crate alloc;

use crate::{
    Balance, BlockNumber, ChainAccountId, Ogc, PalletInfo, Runtime, RuntimeCall, RuntimeEvent,
    RuntimeFreezeReason, RuntimeHoldReason, RuntimeOrigin, RuntimeTask,
};
use frame_support::derive_impl;
use frame_support::parameter_types;
use frame_support::traits::{ConstBool, ConstU32, ConstU64, VariantCountOf};
use frame_support::weights::Weight;
use frame_system::EnsureSigned;
use sp_runtime::Perbill;

// ============================================================
// Canonical constants (per CHN-1/2/8 + SBS-3)
// ============================================================

/// 1 OGC en base units canonical (10^18).
pub const OGC: Balance = Ogc::ONE;

/// 1 MILLI_OGC = 0.001 OGC = 10^15 base units canonical.
pub const MILLI_OGC: Balance = OGC / 1_000;

/// Existential deposit canonical: 1 MILLI_OGC.
///
/// Filosofía anti-clasista: el ED minimum debe ser trivial para cualquier user
/// (Pi 5 rural Africa = Vision Pro San Francisco). 0.001 OGC ≈ centavos a precios
/// post-mainnet razonables. Sin sacrificar protección anti-spam canonical.
pub const EXISTENTIAL_DEPOSIT: Balance = MILLI_OGC;

/// Block hash count canonical: 2400 bloques = 4 horas exactas (Aura 6s slot).
///
/// Alineado canonical con epoch rotation CHN-1 (4h selección de 100-150 active
/// validators canonical). Block hashes available para inclusion proofs durante
/// todo el epoch en curso sin archival queries.
pub const BLOCK_HASH_COUNT: BlockNumber = 2400;

/// SS58 prefix canonical para testnet. Post-mainnet: solicitar registro canonical
/// permanente en polkadot/ss58-registry (TBD DC complementaria).
pub const SS58_PREFIX: u16 = 42;

/// Milisegundos por bloque canonical: 6000 ms = 6s Aura slot.
pub const MILLISECS_PER_BLOCK: u64 = 6_000;

/// Slot duration canonical = block time canonical.
pub const SLOT_DURATION: u64 = MILLISECS_PER_BLOCK;

// ============================================================
// frame_system::Config canonical (using SolochainDefaultConfig prelude)
// ============================================================

parameter_types! {
    /// SS58 prefix canonical wrapped per Substrate canonical pattern.
    pub const SS58Prefix: u16 = SS58_PREFIX;
    /// Block hash count canonical wrapped.
    pub const BlockHashCount: BlockNumber = BLOCK_HASH_COUNT;
    /// La versión que el runtime cree tener. Ver `type Version` abajo.
    pub const Version: sp_version::RuntimeVersion = crate::VERSION;
}

#[derive_impl(frame_system::config_preludes::SolochainDefaultConfig)]
impl frame_system::Config for Runtime {
    type Block = crate::Block;
    type AccountId = ChainAccountId;
    type Nonce = crate::Nonce;
    type Hash = crate::Hash;
    type BlockHashCount = BlockHashCount;
    type AccountData = pallet_balances::AccountData<Balance>;
    type SS58Prefix = SS58Prefix;
    type MaxConsumers = ConstU32<16>;
    /// Spec 22: hasta aquí se heredaba sin declarar (`Everything`). Ahora filtra
    /// `session.purge_keys`: un validador que borra sus llaves sale de la sesión sin que Aura ni
    /// GRANDPA se enteren si es el último de la lista, o deja la sesión vacía si es el único
    /// (revisión adversarial del spec 22). Para salir se usa `validators.remove_validator`. Root
    /// por sudo no pasa por este filtro.
    type BaseCallFilter = SinPurgarLlavesDeSesion;
    /// **El coste de leer y escribir storage.** Faltaba, y por eso valía CERO.
    ///
    /// `SolochainDefaultConfig` trae `type DbWeight = ();`, y este `impl` lo heredaba sin
    /// declararlo: `RuntimeDbWeight { read: 0, write: 0 }`. Todo `.reads(n)` y
    /// `.writes(n)` de los `weights.rs` de la cadena se multiplicaba por cero, así que la
    /// E/S de storage no se cobraba en fees ni contaba para llenar el bloque. Lo midió la
    /// revisión adversarial de RV14 con una sonda sobre el runtime real.
    ///
    /// ⚠️ Esto corrige también lo que RV13 afirmaba haber arreglado. RV13 midió los 19
    /// extrinsics y subió sus reads/writes, pero con `DbWeight = ()` esa parte no tuvo
    /// ningún efecto en el runtime. Lo que RV13 sí arregló de verdad es el `proof_size`
    /// y el `ref_time` de ejecución, que no pasan por `DbWeight`.
    type DbWeight = frame_support::weights::constants::RocksDbWeight;
    /// **La versión que el runtime cree tener.** Faltaba, y por eso era `spec 0`.
    ///
    /// Mismo agujero que `DbWeight`: `SolochainDefaultConfig` trae `type Version = ();`,
    /// es decir `RuntimeVersion::default()` (nombre vacío, `spec 0`, `tx 0`), mientras el
    /// RPC anunciaba `VERSION`. Rompía tres cosas, medidas el 2026-10-07 en el E2E de RV16:
    ///
    /// 1. **Ningún wallet podía firmar.** Un wallet firma con la versión que lee del RPC
    ///    y `CheckSpecVersion`/`CheckTxVersion` reconstruyen el payload con esta: `0 ≠ 16`
    ///    y el nodo respondía `bad signature` a Alice firmando como polkadot.js.
    /// 2. **`set_code` fallaba:** `can_set_code` compara el nombre del WASM nuevo con
    ///    este (`"origin-chain"` contra `""`) → `InvalidSpecName`.
    /// 3. **Las migraciones no corrían nunca:** `Executive::runtime_upgraded` compara
    ///    `LastRuntimeUpgrade` con esta versión, y `0` contra `0` nunca es una subida.
    ///
    /// Nadie lo vio en 16 specs porque ningún test firmaba un extrinsic por el canal de
    /// un wallet: los del pallet llaman a las funciones directamente.
    type Version = Version;
}

// ============================================================
// pallet_balances::Config canonical (CHN-2 OGC + Inmutable #16/#37)
// ============================================================

parameter_types! {
    /// Existential deposit canonical wrapped.
    pub const ExistentialDeposit: Balance = EXISTENTIAL_DEPOSIT;
    /// Max locks canonical: 50 (Substrate standard, suficiente para staking +
    /// democracy + governance simultáneos sin bloat).
    pub const MaxLocks: u32 = 50;
}

impl pallet_balances::Config for Runtime {
    type Balance = Balance;
    type RuntimeEvent = RuntimeEvent;
    type DustRemoval = ();
    type ExistentialDeposit = ExistentialDeposit;
    type AccountStore = frame_system::Pallet<Runtime>;
    type MaxLocks = MaxLocks;
    type MaxReserves = ();
    type ReserveIdentifier = [u8; 8];
    type FreezeIdentifier = RuntimeFreezeReason;
    type MaxFreezes = VariantCountOf<RuntimeFreezeReason>;
    type RuntimeHoldReason = RuntimeHoldReason;
    type RuntimeFreezeReason = RuntimeFreezeReason;
    type WeightInfo = pallet_balances::weights::SubstrateWeight<Runtime>;
    type DoneSlashHandler = ();
}

// ============================================================
// pallet_timestamp::Config canonical (foundational para Aura)
// ============================================================

parameter_types! {
    /// Minimum period canonical entre bloques: SLOT_DURATION / 2 = 3 segundos.
    /// Substrate canonical pattern para Aura compatibility.
    pub const MinimumPeriod: u64 = SLOT_DURATION / 2;
}

impl pallet_timestamp::Config for Runtime {
    type Moment = u64;
    /// `Aura` wired canonical post Phase 1.4: cada nuevo timestamp triggera el
    /// Aura slot advance canonical. Materializa el coupling consensus↔clock que
    /// hace posible 6-segundo block production deterministic canonical.
    type OnTimestampSet = crate::Aura;
    type MinimumPeriod = MinimumPeriod;
    type WeightInfo = pallet_timestamp::weights::SubstrateWeight<Runtime>;
}

// ============================================================
// pallet_transaction_payment::Config canonical (CHN-8 fee economy)
// ============================================================

parameter_types! {
    /// Operational fee multiplier canonical: 5x baseline canonical Substrate.
    pub const OperationalFeeMultiplier: u8 = 5;
    /// Multiplier constante = 1 para `FeeMultiplierUpdate`. El unit type `()`
    /// NO es "sin ajuste": `impl<A, B: Default> Convert<A, B> for ()` devuelve
    /// `Default` (= 0), y `on_finalize` hace `*fm = convert(*fm)` — con `()`
    /// el `NextFeeMultiplier` colapsa a 0 tras el primer bloque y el componente
    /// weight-fee desaparece de TODA la cadena (audit ultra 2026-07-02, HIGH).
    /// `ConstFeeMultiplier<One>` congela el multiplier en 1 (sin congestion
    /// pricing dinámico todavía); `TargetedFeeAdjustment` llega con el
    /// benchmarking real (leftover FIX-2).
    pub FeeMultiplierOne: pallet_transaction_payment::Multiplier =
        pallet_transaction_payment::Multiplier::from_u32(1);

    /// Factor WeightToFee (base units OGC por unidad de ref_time). Calibrado
    /// (David 2026-07-03) para que OCAFB-5 tenga DIENTES: con IdentityFee el fee
    /// base de un transfer era ~2×10^-10 OGC (polvo cósmico) y el #16 anti-
    /// clasista era un adorno. Con este factor, un transfer simple (ExtrinsicBase
    /// 108.157M + transfer_keep_alive ~39M ≈ 1.47×10^8 ref_time) cuesta:
    /// 1.47×10^8 × 7×10^6 ≈ 1.03×10^15 base units ≈ **1 MILLI_OGC (0.001 OGC)**.
    /// Consecuencias: el descuento Pi5 (0.1×) = ahorro real (0.0001 OGC); la
    /// quema del 100% de gas es deflación medible desde el testnet; el spam
    /// cuesta OGC real. Calibrado a pesos placeholder — re-tunear con benchmarks
    /// reales (leftover FIX-2). `ConstantMultiplier` usa solo ref_time.
    pub const WeightFeeFactor: Balance = 7_000_000;

    /// Factor LengthToFee: 10^11 base units por byte ⇒ 1 KiB ≈ 0.0001 OGC. Da
    /// costo real (anti-bloat) a extrinsics grandes (código de contrato, remarks)
    /// sin dominar el fee de un tx normal (150 bytes ≈ 0.000015 OGC).
    pub const LengthFeeFactor: Balance = 100_000_000_000;
}

/// FIX-6 Stage 2a: clasificador call→ChainAction del fee unificado (taxonomía
/// OCAFB-2). Vive aquí porque el runtime es el único sitio donde `RuntimeCall`
/// es concreto. Fallback conservador: `Write` (fee estándar — un wildcard
/// jamás regala subsidio; mismo principio que la alerta TLB de Ergon).
pub struct OriginCallClassifier;

impl origin_chain_fees::ClassifyChainAction<crate::RuntimeCall> for OriginCallClassifier {
    fn classify(call: &crate::RuntimeCall) -> origin_chain_fees::ChainAction {
        use origin_chain_fees::ChainAction;
        match call {
            crate::RuntimeCall::Balances(
                pallet_balances::Call::transfer_allow_death { .. }
                | pallet_balances::Call::transfer_keep_alive { .. }
                | pallet_balances::Call::transfer_all { .. },
            ) => ChainAction::Transfer,
            crate::RuntimeCall::Revive(
                pallet_revive::Call::instantiate { .. }
                | pallet_revive::Call::instantiate_with_code { .. }
                // call_index 10: el deploy vía la capa EVM (Code::Upload). Sin
                // este arm caería en el fallback Write y evadiría el
                // entitlement-gate DeployContract (HIGH del audit Stage 2a).
                | pallet_revive::Call::eth_instantiate_with_code { .. },
            ) => ChainAction::DeployContract,
            crate::RuntimeCall::Revive(
                pallet_revive::Call::call { .. }
                | pallet_revive::Call::eth_call { .. }
                // eth_transact: envoltorio EVM genérico (puede ser call/deploy/
                // transfer). Lo tratamos como ejecución de contrato — su
                // entitlement (Free=false) y subsidio coinciden con CallContract;
                // refinar cuando la capa EVM se cablee plenamente.
                | pallet_revive::Call::eth_transact { .. },
            ) => ChainAction::CallContract,
            crate::RuntimeCall::Revive(pallet_revive::Call::upload_code { .. }) => {
                ChainAction::UploadContractCode
            }
            _ => ChainAction::Write,
        }
    }
}

pub(crate) type OriginTransactionFees =
    origin_chain_fees::OriginFeeAdapter<crate::Balances, (), OriginCallClassifier>;

/// Peso de la extensión de pago y del camino más costoso del cupo L-20.
pub struct OriginPaymentWeight;
impl pallet_transaction_payment::WeightInfo for OriginPaymentWeight {
    fn charge_transaction_payment() -> Weight {
        type Base = pallet_transaction_payment::weights::SubstrateWeight<Runtime>;
        use origin_chain_fees::WeightInfo;
        type Quota = origin_chain_fees::weights::SubstrateWeight<Runtime>;

        // Cada caso mide el cupo por separado, con validate y prepare.
        // Los pesos generados incluyen DbWeight. Comparamos después de añadirlo
        // porque sólo el alta y el último regalo escriben el contador.
        let quota = Quota::quota_new_account()
            .max(Quota::quota_last_gift())
            .max(Quota::quota_exhausted());
        <Base as pallet_transaction_payment::WeightInfo>::charge_transaction_payment()
            .saturating_add(quota)
    }
}

impl pallet_transaction_payment::Config for Runtime {
    type RuntimeEvent = RuntimeEvent;
    /// FIX-6 Stage 2a (cierra V2-CA3): `OriginFeeAdapter` reemplaza al
    /// `FungibleAdapter` default — la fórmula OCAFB-5 entra al fee-path VIVO:
    /// el firmante paga su fracción según (HardwareTier × ChainAction ×
    /// SubscriptionTier, tiers leídos ON-CHAIN de `TierProfiles`, jamás
    /// caller-supplied), y el subsidy pool `og/subsy` (alimentado por la
    /// emisión Index 13) cubre la fracción subsidiada — Inmutable #16 en cada
    /// transacción. `OU = ()` deliberado: burn matrix CHN-2 ratificada = gas
    /// fees 100% burn de los créditos efectivamente retirados. Si el pool no
    /// alcanza, el faltante no se cobra al firmante ni se acuña.
    type OnChargeTransaction = OriginTransactionFees;
    type OperationalFeeMultiplier = OperationalFeeMultiplier;
    /// Calibrado (David 2026-07-03): un transfer simple ≈ 1 MILLI_OGC. NUNCA
    /// `IdentityFee` — con 18 decimales el fee base era polvo (~10^-10 OGC) y
    /// anulaba el #16. Ver `WeightFeeFactor`.
    type WeightToFee = frame_support::weights::ConstantMultiplier<Balance, WeightFeeFactor>;
    type LengthToFee = frame_support::weights::ConstantMultiplier<Balance, LengthFeeFactor>;
    /// NUNCA `()` aquí: colapsa `NextFeeMultiplier` a 0 (ver `FeeMultiplierOne`).
    type FeeMultiplierUpdate = pallet_transaction_payment::ConstFeeMultiplier<FeeMultiplierOne>;
    type WeightInfo = OriginPaymentWeight;
}

// ============================================================
// pallet_aura::Config canonical (CHN-1 — block production PoA)
// ============================================================

/// Canonical Aura authority id type. `sr25519` canonical per Substrate
/// standard — más eficiente que Ed25519 para slot signing canonical (Schnorr
/// signature aggregation futuro). Wallet identity sigue Ed25519 (CHN-7), pero
/// validator authority keys sr25519 per Substrate convention canonical.
pub type AuraId = sp_consensus_aura::sr25519::AuthorityId;

impl pallet_aura::Config for Runtime {
    type AuthorityId = AuraId;
    /// `DisabledValidators = ()`: Phase 1 PoA simple — no disable mechanism
    /// canonical. Phase 2 NPoS introduces pallet_session disabling vía slashing.
    type DisabledValidators = ();
    /// `MaxAuthorities = 32`: canonical para Phase 1 PoA (5-7 validators
    /// inaugurales + room para growth pre-NPoS). Aligned con polkadot-stable2512
    /// solochain-template default canonical.
    type MaxAuthorities = ConstU32<32>;
    /// `AllowMultipleBlocksPerSlot = false`: canonical Substrate — un block por
    /// slot. Disallow multiplicity para deterministic block time canonical Pi 5.
    type AllowMultipleBlocksPerSlot = ConstBool<false>;
    /// Slot duration canonical = `pallet_aura::MinimumPeriodTimesTwo<Runtime>` —
    /// derivado automáticamente del `pallet_timestamp::MinimumPeriod` config
    /// canonical. Garantiza coupling canonical entre clock + consensus slot.
    type SlotDuration = pallet_aura::MinimumPeriodTimesTwo<Runtime>;
}

// ============================================================
// pallet_grandpa::Config canonical (CHN-1 — finality gadget)
// ============================================================

/// Canonical GRANDPA authority id type. `Ed25519` canonical per GRANDPA spec —
/// signature aggregation matemáticamente diferente a Aura sr25519 pero
/// canonical convention.
pub type GrandpaId = sp_consensus_grandpa::AuthorityId;

impl pallet_grandpa::Config for Runtime {
    type RuntimeEvent = RuntimeEvent;
    /// `WeightInfo = ()`: Phase 1 PoA simple. Phase 2 NPoS introduces real
    /// weights para equivocation reporting + on_finalize hooks canonical.
    type WeightInfo = ();
    /// `MaxAuthorities = 32`: aligned con Aura canonical para 1:1 mapping
    /// validator ↔ finalizer Phase 1 PoA (mismo set canonical).
    type MaxAuthorities = ConstU32<32>;
    /// `MaxNominators = 0`: Phase 1 PoA simple — no nominators canonical (no
    /// stake delegation aún). Phase 2 NPoS bump canonical a 256 nominators.
    type MaxNominators = ConstU32<0>;
    /// `MaxSetIdSessionEntries = 0`: Phase 1 simple — no historical session
    /// proofs canonical. Phase 2 NPoS introduces session tracking.
    type MaxSetIdSessionEntries = ConstU64<0>;
    /// `KeyOwnerProof = sp_core::Void`: Phase 1 simple — no equivocation proof
    /// type. Phase 2 NPoS introduces real `MembershipProof` canonical.
    type KeyOwnerProof = sp_core::Void;
    /// `EquivocationReportSystem = ()`: Phase 1 PoA simple — equivocation
    /// reports not handled. Phase 2 NPoS introduces real handler canonical.
    type EquivocationReportSystem = ();
}

// ============================================================
// pallet_session::Config canonical (CHN-1 — 4h epoch rotation)
// ============================================================
//
// Filosofía canonical: PoA Phase 1 preserva el mismo validator set canonical
// genesis através de cada session rotation (SessionManager = `()`). El "epoch
// rotation" canonical materializa el ritmo institucional canonical (cada 4h se
// emite SessionEvent canonical observable on-chain) sin cambiar canonical el
// validator set hasta Phase 2 NPoS — cuando pallet_staking introduce dynamic
// validator selection basado en stake + nominator delegation.
//
// CHN-1 ratificado canonical: "Epoch rotation every 4 hours selecting 100-150
// active validators from millions of Pi 5 nodes eligible". Phase 1 PoA tiene
// 5-7 static validators canonical; el "selecting 100-150" materializa Phase 2
// NPoS canonical. Esta integration Phase 1.5 establece el substrate canonical
// para que Phase 2 NPoS herede el rotation mechanism sin breakage.

parameter_types! {
    /// Canonical session period: 2400 bloques × 6s = 14400s = **4 horas exactas**
    /// per CHN-1 ratified canonical. Alineado canonical con BLOCK_HASH_COUNT
    /// (mismo valor) — block hash proof valid durante todo el epoch en curso.
    pub const SessionPeriod: BlockNumber = BLOCK_HASH_COUNT;
    /// Canonical session offset: 0 — sesiones canonical start at block 0 (sin
    /// offset canonical). Phase 2 NPoS puede introducir offset si necesario
    /// para alinear con extramo institucional (e.g. UTC midnight epoch starts).
    pub const SessionOffset: BlockNumber = 0;
}

/// Canonical converter `ChainAccountId → Option<ChainAccountId>`.
///
/// Phase 1 PoA simple: cada AccountId IS a ValidatorId canonical (identidad
/// trivial). Phase 2 NPoS introduces real Stash/Controller separation canonical
/// where ValidatorId derives from Stash account via pallet_staking::StashOf.
pub struct AccountIdIsValidatorId;

impl sp_runtime::traits::Convert<ChainAccountId, Option<ChainAccountId>>
    for AccountIdIsValidatorId
{
    fn convert(account: ChainAccountId) -> Option<ChainAccountId> {
        Some(account)
    }
}

impl pallet_session::Config for Runtime {
    type RuntimeEvent = RuntimeEvent;
    /// ValidatorId canonical = ChainAccountId (Phase 1 PoA identidad trivial).
    type ValidatorId = ChainAccountId;
    /// ValidatorIdOf canonical: identity mapping AccountId → ValidatorId.
    type ValidatorIdOf = AccountIdIsValidatorId;
    /// ShouldEndSession canonical: PeriodicSessions every 2400 blocks (4h epoch
    /// per CHN-1 canonical). Cada 2400 bloques emite SessionEvent::NewSession.
    /// Spec 22: además del periodo de 4 h, rota cuando el gobierno lo adelanta con
    /// `validators.forzar_rotacion` (para aplicar un cambio del conjunto sin esperar 4-8 h).
    type ShouldEndSession = origin_chain_validators::PeriodicaOForzada<
        Runtime,
        pallet_session::PeriodicSessions<SessionPeriod, SessionOffset>,
    >;
    /// NextSessionRotation canonical: same PeriodicSessions — predecible
    /// canonical para validators saber cuándo será el next rotation slot.
    type NextSessionRotation = pallet_session::PeriodicSessions<SessionPeriod, SessionOffset>;
    /// Spec 22: el conjunto de validadores lo administra `origin_chain_validators` (Root hoy, la
    /// DAO al retirar sudo). Antes era `()`: los validadores del génesis, para siempre, y sumar
    /// uno exigía un génesis nuevo. NPoS (pallet_staking) sigue dormido.
    type SessionManager = crate::Validators;
    /// SessionHandler canonical: deriva desde opaque::SessionKeys (aura sr25519
    /// + grandpa Ed25519). Cuando una nueva session begins canonical, los
    /// session keys de cada validator se distribute al consensus pallets canonical
    /// (Aura recibe nuevo AuraId set + Grandpa recibe nuevo GrandpaId set).
    type SessionHandler =
        <crate::opaque::SessionKeys as sp_runtime::traits::OpaqueKeys>::KeyTypeIdProviders;
    /// Keys canonical = opaque::SessionKeys struct (defined en opaque.rs).
    type Keys = crate::opaque::SessionKeys;
    /// DisablingStrategy canonical = `()`: Phase 1 PoA simple — no validator
    /// disable mechanism. Phase 2 NPoS introduces `UpToLimitWithReEnablingDisablingStrategy`
    /// canonical para slashing-based validator disabling per CHN-3.
    type DisablingStrategy = ();
    /// **Stable2509-3 API additions (Ship 1.5 v0.0.38)**: pallet_session 43.0.0
    /// requires Currency + KeyDeposit para session key registration deposit
    /// economy. Phase 1 PoA simple: zero deposit canonical (genesis validators
    /// static, no nominator-registered keys). Phase 2 NPoS introduces real
    /// deposit canonical via parameter_type post-staking pallet integration.
    type Currency = crate::Balances;
    type KeyDeposit = frame_support::traits::ConstU128<0>;
    type WeightInfo = pallet_session::weights::SubstrateWeight<Runtime>;
}

// ============================================================
// pallet_identity::Config — DEFERRED a Phase 2.7 (canonical decision empírica)
// ============================================================
//
// Decision canonical 2026-05-21: `pallet-identity 41.0.0` (stable2512 canonical)
// usa `ReservableCurrency` trait que está deprecated en stable2512 canonical
// (replaced canonical por `fungible::Mutate`). El compat work canonical para
// adapter entre los dos traits es **scope Phase 2.7** cuando se introduce el
// custom `pallet_agent_identity` canonical (per Inmutable #41 Cross-Species
// Co-authorship — AGI DIDs first-class citizens).
//
// **Wallet creation canonical FREE perpetua per Inmutable #37 ya está materializado
// vía `pallet_balances` canonical** — un account canonical existe simplemente con
// 1 MILLI_OGC EXISTENTIAL_DEPOSIT canonical. Identity metadata canonical
// (display name + email + GitHub + avatar + etc.) es feature *adicional canonical*
// que viene Phase 2.7.
//
// Pre-Phase 2.7: wallets canonical son AccountId32 (Ed25519/sr25519/ecdsa via
// MultiSignature canonical). Suficiente canonical para Phase 1 PoA + Phase 2
// NPoS basic. Identity claims canonical son value-add Phase 2.7+.

// ============================================================
// origin_chain_provenance::Config — Phase 2.1 v0.0.15 wired
// ============================================================
//
// pallet-origin-provenance scaffold canonical (DC PROVENANCE_PALLET_V1 5/10
// firmas, ratify target 2026-05-29). Scaffold-level Config canonical: solo
// RuntimeEvent association. Future canonical fields post DC ratify + Ergon
// arkhe-noesis-attestation-types Cap 42+ ship:
//
// - `OitFeeSchedule: Arc<dyn arkhe_amis_server::OitFeeSchedule>` (post OCAFB)
// - Custom origin canonical para validator-restricted attestation
// - Pallet weights canonical desde benchmarking real

impl origin_chain_provenance::Config for Runtime {
    type RuntimeEvent = RuntimeEvent;
    // Pesos medidos en el banco de referencia (la Pi 5, certificados de Laurha): ver la
    // cabecera de su weights.rs.
    type WeightInfo = origin_chain_provenance::weights::SubstrateWeight<Runtime>;
}

// ============================================================
// origin_chain_fees::Config — Phase 2.4 v0.0.21 wired
// ============================================================
//
// pallet-origin-fees scaffold canonical (DC `origin_chain_amis_fee_bridge_v1`
// OCAFB-1..6 sesión 3+ 6/7 firmas, ratify target 2026-06-21). Scaffold-level
// Config canonical v0.0.21: solo RuntimeEvent association. Future canonical
// fields post-OCAFB ratify + Mathi sub-crate ship:
//
// - `OitFeeSchedule: Arc<dyn arkhe_amis_server::OitFeeSchedule>` (post-OCAFB
//   ratify swap canonical cross-workspace)
// - Pallet weights canonical desde benchmarking real (post-Phase 4 testnet)
// - Custom origin canonical para fee waiver scenarios (governance Phase 5)

impl origin_chain_fees::Config for Runtime {
    type RuntimeEvent = RuntimeEvent;
    /// FIX-6 Stage 2a: la MISMA constante que alimenta la emisión (Index 13)
    /// — pool-alimentación y pool-consumo apuntan a la misma cuenta og/subsy
    /// (jamás re-declarar el literal: un typo divergiría las cuentas).
    type SubsidyPalletId = EmissionSubsidyPalletId;
    // Pesos medidos en el banco de referencia (la Pi 5, certificados de Laurha): ver la
    // cabecera de su weights.rs.
    type WeightInfo = origin_chain_fees::weights::SubstrateWeight<Runtime>;
}

// ============================================================
// origin_chain_agent_identity::Config — Phase 2.7 v0.0.25 wired
// ============================================================
//
// pallet-agent-identity scaffold canonical (Phase 2.7 AGI DIDs Inmutable #41
// AGI Cross-Species Co-authorship). Scaffold-level Config canonical v0.0.25:
// solo RuntimeEvent association. Future canonical fields post-Phase 2.7 DC
// ratify pending:
//
// - `MaxAgentChainLen: Get<u32>` (BoundedVec bound canonical para agent_chain)
// - Custom origin canonical para Hybrid agent registration (governance Phase 5)
// - Pallet weights canonical desde benchmarking real (post-Phase 4 testnet)

impl origin_chain_agent_identity::Config for Runtime {
    type RuntimeEvent = RuntimeEvent;
    // Pesos medidos en el banco de referencia (la Pi 5, certificados de Laurha): ver la
    // cabecera de su weights.rs.
    type WeightInfo = origin_chain_agent_identity::weights::SubstrateWeight<Runtime>;
}

// ============================================================
// origin_chain_governance::Config — Phase 5.1 v0.0.29 wired
// ============================================================
//
// pallet-origin-governance scaffold canonical (Phase 5.1 Foundation Treasury
// Governance CHN-4 AI-Driven Human-Guarded). Scaffold-level Config canonical
// v0.0.29: solo RuntimeEvent association. Future canonical fields post-Phase 5
// DC ratify:
//
// - `MinProposalStake: Get<u128>` (1,000 OGC mínimum canonical CHN-4 5.3)
// - `MaxVotingPeriodBlocks: Get<u64>` (14-day period canonical 5.4)
// - Custom origin canonical para Technical Council veto (5.5)
// - `IsGovernanceAdvisor: Trait` (5.6 — humans-only vote enforcement)

parameter_types! {
    /// FIX-6: PalletId de la cuenta-tesorería de governance (vault, sin private
    /// key, determinística). Tiene el balance real OGC y solo se drena vía
    /// `treasury_disbursement`.
    ///
    /// EL FOLLOW-UP YA ESTÁ HECHO (medido 2026-09-10, y esta nota decía lo
    /// contrario). El génesis de mainnet SÍ rutea el 25% de la Foundation aquí:
    /// `genesis_config_presets.rs` asigna `FOUNDATION_ALLOCATION −
    /// SUDO_OPERATIONAL_FLOAT` = **249.000.000 OGC** a esta cuenta, y solo
    /// 1.000.000 menos el ED de revive al placeholder `FNDT`, que es el sudo_key
    /// interim y necesita ese flotante porque el `OriginFeeAdapter` le cobra sus propios extrinsics
    /// Root. La nota anterior («hoy va a FNDT — follow-up») envejeció y habría
    /// hecho creer que la Fundación custodia el tesoro. No lo custodia: vive en
    /// una cuenta sin llave privada desde el bloque 0.
    ///
    /// ⚠️ LO QUE SIGUE SIENDO CIERTO Y CONVIENE NO CONFUNDIR: «sin llave privada»
    /// no es lo mismo que «gobernado por los votantes». `treasury_disbursement`
    /// es `ensure_root`, y Root hoy es `pallet-sudo` (índice 12) — una llave. El
    /// voto es precondición real (la propuesta debe estar `Approved`), pero el
    /// gasto lo dispara Root, y el `amount`/`recipient` los pone quien llama, no
    /// la propuesta (su cuerpo es un hash, la cadena no puede leerlo). Cerrar
    /// esa brecha es el sunset a governance.
    pub const GovernanceTreasuryPalletId: frame_support::PalletId =
        frame_support::PalletId(*b"og/gvtry");
}

/// El OGC que NO puede votar: el de cuentas que se derivan de un `PalletId`, que nadie puede
/// firmar, y del que nadie recupera nada por su cuenta. Son el pool de emisión, el de subsidios y
/// el vault de gobierno. Lo que entra ahí no vuelve a quien lo puso: sale por la emisión o por una
/// propuesta de tesoro aprobada, que a su vez tiene que pasar el quórum.
///
/// NO entran dos cuentas de pallet que también tienen saldo:
/// - `og/props`, el escrow de los bonds. Ese OGC es del proponente y le vuelve entero al decidirse
///   la propuesta. Restarlo dejaba BAJAR el quórum aparcando un bond enorme en una propuesta de
///   relleno: la revisión adversaria de spec 19 lo bajó un 14 % en el génesis de mainnet sin coste.
/// - la cuenta de `pallet-revive`, que guarda los depósitos de subida de código. Se devuelven a
///   quien subió el código, así que pasa lo mismo, aunque en pequeño. Su ED de génesis cuenta como
///   votable: endurece el quórum en 0,0001 OGC. **Desde la spec 23** sólo sube código Root, y
///   esos depósitos son de `CuentaDeContratos`, que no tiene llave. Sólo vuelven a ella (que
///   tampoco vota) si Root retira el código mientras nadie lo use, y mientras tanto cuentan como
///   votables: endurecen el quórum en el 10 % de su tamaño (unos OGC por código). Se acepta por lo
///   mismo que el ED: es poco y empuja hacia el lado seguro.
///
/// Si una pallet nueva guarda OGC en una cuenta propia, se decide aquí, o en
/// [`cuentas_de_pallet_que_si_cuentan`], y se dice por qué. Lo vigila
/// `toda_cuenta_de_pallet_con_saldo_esta_clasificada` (genesis_config_presets.rs).
pub fn cuentas_sin_llave() -> [ChainAccountId; 4] {
    use sp_runtime::traits::AccountIdConversion;
    [
        EmissionEcosystemPalletId::get().into_account_truncating(),
        EmissionSubsidyPalletId::get().into_account_truncating(),
        GovernanceTreasuryPalletId::get().into_account_truncating(),
        // Spec 23: la que paga los depósitos de los códigos que sube la gobernanza
        // (`CuentaDeContratos`). Nadie tiene su llave: lo que se le envía ya no vota.
        ContratosPalletId::get().into_account_truncating(),
    ]
}

/// Cuentas de pallet cuyo OGC SÍ cuenta como votable, porque vuelve a una cuenta con llave (ver
/// [`cuentas_sin_llave`]).
pub fn cuentas_de_pallet_que_si_cuentan() -> [ChainAccountId; 2] {
    use sp_runtime::traits::AccountIdConversion;
    [
        origin_chain_governance::PROPOSAL_BOND_PALLET_ID.into_account_truncating(),
        pallet_revive::Pallet::<Runtime>::account_id(),
    ]
}

/// RV17 (spec 19): el «10% quorum» de PILAR_4 §6.6 sobre lo que PUEDE VOTAR. Es la emisión vigente
/// menos el saldo que nadie puede votar ni recuperar ([`cuentas_sin_llave`]), con el 10 %
/// redondeado hacia arriba. Nunca baja del bond de una propuesta: con menos, el proponente
/// aprobaría solo su propuesta (o revertiría solo un veto) con un voto del tamaño de su fianza.
///
/// David, 2026-10-29: «Sí, del 10 % de lo que puede votar». En el génesis de mainnet el pool de
/// emisión (400M) y el vault (249M) no votan, así que el quórum es el 10 % de unos 351M, ~35,1M
/// OGC. Medido sobre la emisión total habría sido 100M, ~28 % de lo votable.
///
/// Historia:
/// - Hasta spec 18 eran 100M OGC fijos (RV16) y luego el 10 % de la emisión total (spec 18).
/// - El número fijo no significaba nada en otro génesis: en la testnet de la casa (100M, todos de
///   Alice) nada podía aprobarse.
/// - Las comisiones se queman, así que la emisión baja.
///
/// Lo que NO resta: el OGC retenido (`hold`) en cuentas con llave, los bonds, los depósitos de
/// revive y las cuentas de contratos. Una parte de ese OGC no puede votar en este momento, pero
/// vuelve a quien sí puede: restarlo abriría una palanca reversible sobre el quórum. El quórum
/// resulta algo más exigente que el 10 % exacto, nunca menos.
pub struct DiezPorCientoDeLoQuePuedeVotar;
impl frame_support::traits::Get<u128> for DiezPorCientoDeLoQuePuedeVotar {
    fn get() -> u128 {
        use frame_support::traits::fungible::Inspect;
        type B = crate::Balances;
        let emision: u128 = <B as Inspect<ChainAccountId>>::total_issuance();
        let sin_llave: u128 = cuentas_sin_llave()
            .iter()
            .map(|cuenta| <B as Inspect<ChainAccountId>>::total_balance(cuenta))
            .fold(0, u128::saturating_add);
        emision
            .saturating_sub(sin_llave)
            .div_ceil(10)
            .max(origin_chain_governance::MIN_PROPOSAL_STAKE + 1)
    }
}

impl origin_chain_governance::Config for Runtime {
    type RuntimeEvent = RuntimeEvent;
    type Currency = crate::Balances;
    // RV15: el OGC que respalda un voto queda congelado (freeze) mientras el voto
    // pueda cambiar un resultado. `MaxFreezes` de Balances cuenta sola la variante.
    type RuntimeFreezeReason = RuntimeFreezeReason;
    // RV15: votos VIVOS simultáneos por cuenta (los vencidos se descartan solos).
    type MaxActiveVotes = frame_support::traits::ConstU32<32>;
    // RV16 y RV17: los dos quórums son el «10% quorum» de PILAR_4 §6.6 sobre lo que PUEDE
    // VOTAR (ver `DiezPorCientoDeLoQuePuedeVotar`; David, 29-oct). El pallet los lee en el veto
    // y al crear la propuesta, y los guarda. Son parámetro de la constitución del DAO y los fija
    // David. Los pinna `quorums_del_runtime` (genesis_config_presets.rs).
    type MinOverrideQuorum = DiezPorCientoDeLoQuePuedeVotar;
    type VoteQuorum = DiezPorCientoDeLoQuePuedeVotar;
    type TreasuryPalletId = GovernanceTreasuryPalletId;
    // Pesos medidos en el banco de referencia (la Pi 5) y ensamblados desde los certificados de
    // Laurha: ver la cabecera de origin_chain_governance::weights.
    type WeightInfo = origin_chain_governance::weights::SubstrateWeight<Runtime>;
}

// ============================================================
// origin_chain_emission::Config — FIX-6 Stage 1 (audit V2-CA2)
// ============================================================
//
// En cada bloque LIBERA EmissionBlockReward del pool Ecosystem (og/ecosy, 400M)
// y lo reparte: 70% al autor (el validador Aura), 20% al treasury (og/gvtry, la
// MISMA cuenta de governance), 10% al subsidy pool (og/subsy, proof-of-equity
// que financia el subsidio de hardware #16 — ortogonal a la suscripción, David
// 2026-06-10). Cierra "los validadores ganan 0 OGC". FindAuthor = el mapeo
// Aura→validador de session.
//
// TECHO DURO 1B (David 2026-07-03, Opción A): transfer del pool finito, NUNCA
// mint. BlockReward 10 OGC × ~5.256M bloques/año ≈ 52.6M OGC/año ⇒ el pool de
// 400M se agota en ~7.6 años; después, economía circular. El total issuance
// JAMÁS crece — la aserción de compilación de 1B se cumple a rajatabla.
// Stage 2 introduce pallet_staking NPoS sobre este substrate.
parameter_types! {
    /// Recompensa por bloque: 10 OGC. NO es inflación — es el ritmo de
    /// LIBERACIÓN del pool Ecosystem finito (400M): 10 × ~5.256M bloques/año ≈
    /// 52.6M/año ⇒ el pool se agota en ~7.6 años (techo duro 1B, David 2026-07-03).
    pub const EmissionBlockReward: Balance = 10 * OGC;
    /// 70% al autor (validador Aura).
    pub const EmissionAuthorShareBps: u16 = 7_000;
    /// 20% al treasury (el residual 10% va al subsidy pool).
    pub const EmissionTreasuryShareBps: u16 = 2_000;
    /// PalletId del pool Ecosystem (40% = 400M en génesis) — la FUENTE finita de
    /// las recompensas. La emisión transfiere de aquí, jamás mintea (techo duro).
    pub const EmissionEcosystemPalletId: frame_support::PalletId =
        frame_support::PalletId(*b"og/ecosy");
    /// PalletId del subsidy pool (proof-of-equity, #16 anti-clasista).
    pub const EmissionSubsidyPalletId: frame_support::PalletId =
        frame_support::PalletId(*b"og/subsy");
}

impl origin_chain_emission::Config for Runtime {
    type RuntimeEvent = RuntimeEvent;
    type Currency = crate::Balances;
    /// Aura → validador account vía pallet_session (FindAccountFromAuthorIndex).
    type FindAuthor = pallet_session::FindAccountFromAuthorIndex<Runtime, crate::Aura>;
    type BlockReward = EmissionBlockReward;
    type AuthorShareBps = EmissionAuthorShareBps;
    type TreasuryShareBps = EmissionTreasuryShareBps;
    // La FUENTE finita: el pool Ecosystem (og/ecosy) = 400M pre-asignado en génesis.
    type EcosystemPalletId = EmissionEcosystemPalletId;
    // Reusa el MISMO vault de governance (og/gvtry) para el treasury.
    type TreasuryPalletId = GovernanceTreasuryPalletId;
    type SubsidyPalletId = EmissionSubsidyPalletId;
    // Pesos medidos en el banco de referencia (la Pi 5, certificados de Laurha): ver la
    // cabecera de su weights.rs.
    type WeightInfo = origin_chain_emission::weights::SubstrateWeight<Runtime>;
    #[cfg(feature = "runtime-benchmarks")]
    type BenchmarkHelper = AutorAuraParaBenchmarks;
}

/// Para los benchmarks del hook de la emisión: el `FindAuthor` real (Aura → Session) sólo encuentra
/// autor si el bloque trae el pre-digest de Aura. Lo deja con el slot 0, que en la génesis de
/// benchmarks (un validador en Aura) es el validador 0, y devuelve su cuenta. Así el benchmark mide
/// la liberación con la búsqueda de autor que paga cada bloque de verdad, lecturas incluidas.
///
/// `Session::Validators` es un `Vec` sin cota (su proof es `Measured`): con un validador, el proof
/// medido sería el de un conjunto de 1. Por eso se rellena hasta `MaxValidators` (32), el tope que
/// impone la pallet de validadores, conservando al autor en la posición 0 (Temis, 16-nov).
#[cfg(feature = "runtime-benchmarks")]
pub struct AutorAuraParaBenchmarks;
#[cfg(feature = "runtime-benchmarks")]
impl origin_chain_emission::BenchmarkHelper<ChainAccountId> for AutorAuraParaBenchmarks {
    fn preparar_autor() -> ChainAccountId {
        use frame_support::traits::Get;
        use parity_scale_codec::Encode;
        frame_system::Pallet::<Runtime>::deposit_log(sp_runtime::DigestItem::PreRuntime(
            sp_consensus_aura::AURA_ENGINE_ID,
            sp_consensus_aura::Slot::from(0u64).encode(),
        ));
        let mut validadores = pallet_session::Validators::<Runtime>::get();
        let autor = validadores
            .first()
            .cloned()
            .expect("la génesis de los benchmarks trae al menos un validador");
        let tope: u32 = <Runtime as origin_chain_validators::Config>::MaxValidators::get();
        let tope = tope as usize;
        let mut i = 0u32;
        while validadores.len() < tope {
            validadores.push(frame_benchmarking::account("validador", i, 0));
            i += 1;
        }
        pallet_session::Validators::<Runtime>::put(validadores);
        autor
    }
    /// Un bloque de benchmark empieza sin digest: no hay nada que quitar.
    fn sin_autor() {}
}

// ============================================================
// pallet_revive::Config — Phase 3 Slice 3.1 v0.0.39 wired
// ============================================================
//
// Smart contracts PolkaVM RISC-V WASM execution per SBS-5 ratificado
// (supersedes CHN-6 v1.0 → ink! v6 + Solidity vía revive compiler). Wired
// runtime Index 11 con associated types per Asset Hub Westend stable2509-3
// reference adaptado. pallet-revive 0.10.1 via git source polkadot-stable2509-3
// tag (post workspace bump Ship 1.5 v0.0.38 atómico).
//
// **Decisiones canonical Slice 3.1 SCAFFOLD interim** (refinement Phase 3.x maduración):
//
// - `Precompiles = ()`: empty tuple — sin custom precompiles canonical Slice 3.1.
//   Phase 3.x añade ERC20 precompile (cross-asset compat) + custom Origin
//   precompiles (provenance hooks + fees integration).
// - `FindAuthor = ()`: returns None canonical — sin pallet_authorship integration
//   en Phase 1 PoA (Aura block author NO surfaced canonical via Authorship trait).
//   Gas rebates al block author NO operativos en Slice 3.1 — acceptable en
//   dev/testnet. Phase 4 testnet decide canonical: add pallet_authorship OR
//   custom FindAuthor extracting de Aura digests pre-header inspection.
// - `AddressMapper = pallet_revive::AccountId32Mapper<Self>`: canonical para
//   solochain — mapea AccountId32 ↔ H160 EVM addresses via BLAKE2b derivation.
//
// **OriginChainId 9_120_005**: EIP-155 unique canonical para Origin Metaverse.
// Pattern fecha-encoded (9=Sept simbólico inicio Genesis 2026, 12=Dec roadmap,
// 05=número simbólico David Herran founder). Previene replay attacks cross-chain.

parameter_types! {
    /// Storage deposit canonical per byte de contract data stored.
    /// Pattern Asset Hub canonical: 1 MILLI_OGC per byte = 10^15 base units.
    /// Phase 3.x maduración refinement con Mathi OitFeeSchedule canonical.
    /// Slice 3.1 SCAFFOLD initial estimate empirical-validated por
    /// `__construct_runtime_integrity_test` pallet-revive 0.10.1 storage
    /// size limit (formula derives max storage from DepositPerByte rate).
    pub const ReviveDepositPerByte: Balance = MILLI_OGC;

    /// Storage deposit canonical per storage item (key-value entry).
    /// Pattern Asset Hub canonical: 1 OGC per item = 10^18 base units
    /// (significantly higher than per-byte to economically gate canonical
    /// storage item proliferation). Refunds canonical pro-rata via
    /// `pallet-revive` design (refund-on-terminate canonical).
    pub const ReviveDepositPerItem: Balance = OGC;

    /// Code hash lockup deposit percentage canonical.
    /// 30% canonical Asset Hub reference — locks 30% del storage deposit cuando
    /// se instantiate desde un code hash, para protect code de unlikely deletion
    /// mientras existen contract instances usándolo. Refunded canonical cuando
    /// el último contract usando ese code es terminated.
    pub ReviveCodeHashLockupDepositPercent: Perbill = Perbill::from_percent(30);

    /// Spec 23: el PalletId de la cuenta que paga los depósitos del código que sube Root. No tiene
    /// llave, así que sólo Root la mueve, con `sudo_as`: retirar un código que nadie usa
    /// (`remove_code` exige que firme la dueña) le devuelve su depósito. Hay que fondearla con una
    /// transferencia; sin fondos, Root no puede subir (`StorageDepositNotEnoughFunds`), y la
    /// subida le deja siempre el depósito existencial (`Preservation::Preserve`).
    pub const ContratosPalletId: frame_support::PalletId = frame_support::PalletId(*b"og/cntrs");
    /// La cuenta de `ContratosPalletId`: es el `Success` de `UploadOrigin` y queda como dueña de
    /// cada código aprobado.
    pub CuentaDeContratos: ChainAccountId =
        sp_runtime::traits::AccountIdConversion::into_account_truncating(&ContratosPalletId::get());
}

impl pallet_revive::Config for Runtime {
    // ── Runtime types (stable2509-3 pallet-revive 0.10.1 surface, 22 required types) ──
    type RuntimeEvent = RuntimeEvent;
    type RuntimeCall = RuntimeCall;
    type RuntimeHoldReason = RuntimeHoldReason;

    // ── Currency & Balance ─────────────────────────────────────
    type Currency = crate::Balances;
    type Time = crate::Timestamp;
    /// WeightPrice canonical: Convert<Weight, Balance> via TransactionPayment.
    /// pallet_transaction_payment::Pallet implementa Convert<Weight, BalanceOf>
    /// per Asset Hub canonical reference pattern.
    type WeightPrice = pallet_transaction_payment::Pallet<Runtime>;

    // ── Storage & Deposit ──────────────────────────────────────
    type DepositPerByte = ReviveDepositPerByte;
    type DepositPerItem = ReviveDepositPerItem;
    type CodeHashLockupDepositPercent = ReviveCodeHashLockupDepositPercent;

    // ── EVM & Address Mapping ──────────────────────────────────
    type AddressMapper = pallet_revive::AccountId32Mapper<Self>;
    type ChainId = ConstU64<9_120_005>; // Origin Metaverse EIP-155 unique
    /// OGC tiene 18 decimales (`Ogc::DECIMALS = 18`, ogc.rs:29) = la misma
    /// precisión que ETH → ratio 1:1. El valor anterior `1_000_000` venía del
    /// template (nativo de 12 decimales) y distorsionaba TODO valor visto por
    /// la capa EVM ×10^6 (audit ultra 2026-07-02, HIGH).
    type NativeToEthRatio = ConstU32<1>;
    /// Spec 23: apagado. En pallet-revive 0.10.1 el intérprete EVM está a medias: CREATE y las
    /// llamadas entre contratos acaban en un TODO que devuelve `FatalExternalError`
    /// (vm/evm.rs:133). Solidity sigue siendo posible compilado a PolkaVM (resolc). Con esto,
    /// un `Code::Upload` que no empiece por la magia de PolkaVM se rechaza (`CodeRejected`) sin
    /// consultar `UploadOrigin` (revive lib.rs:1169-1175). `InstantiateOrigin` se mira antes:
    /// a Root le da `BadOrigin`, y a un firmado, `CodeRejected`.
    type AllowEVMBytecode = ConstBool<false>;
    /// EthGasEncoder canonical: gas ↔ balance conversion para EVM-style
    /// transactions. Empty tuple `()` usa default canonical pallet-revive
    /// para Slice 3.1 SCAFFOLD (1:1 mapping). Phase 3.x maduración custom.
    type EthGasEncoder = ();

    // ── Precompiles ────────────────────────────────────────────
    // Slice 3.1 SCAFFOLD interim: empty tuple placeholder. Phase 3.x maduración.
    type Precompiles = ();

    // ── Execution Limits & Memory ──────────────────────────────
    // pallet-revive 0.10.1 stable2509-3 integrity test formula canonical:
    //   storage_limit = (PVFMemory - RuntimeMemory) / 2
    //   max_storage_size = computed ~650 MB from BlockWeights + SetStorage cost
    // Need PVFMemory > RuntimeMemory + 1.3 GB para pass integrity_test canonical.
    // Asset Hub pattern: 128 MB runtime + 512 MB PVF NO works en 0.10.1 (limit
    // would be 192 MB but max_storage 650 MB). Slice 3.1 SCAFFOLD bumps PVFMemory
    // a 2 GB para satisfy integrity check (PVFMemory MEMORY-ONLY limit, no actual
    // RAM allocation pre-validator load — Pi 5 8 GB RAM tier safe). Phase 3.x
    // refinement post-real benchmarks.
    type WeightInfo = pallet_revive::weights::SubstrateWeight<Self>;
    type RuntimeMemory = ConstU32<{ 128 * 1024 * 1024 }>; // 128 MB runtime allocation
    type PVFMemory = ConstU32<{ 2 * 1024 * 1024 * 1024 }>; // 2 GB validator PVF memory limit

    // ── Access Control (spec 23: D1 de David, 11-nov) ──────────
    // Los contratos se quedan, pero sólo con código aprobado, hasta la auditoría externa (L-17).
    // La lista aprobada ES el conjunto de códigos guardados (`PristineCode`), y el único que sube
    // es Root. Paga el depósito `CuentaDeContratos`, que queda como dueña del código.
    //
    // **Quién aprueba, hoy y mañana.** Hoy la única fuente de Root es la llave de sudo: aprueba
    // quien la tiene, y sube los bytes que quiera, sin atarlos a ninguna propuesta. Que lo decida
    // un voto es GSUN-4 (L-7, L-8): `origin_chain_governance` todavía no despacha llamadas como
    // Root. **Si se retira sudo antes de GSUN-4, nadie podrá subir código.**
    //
    // **Lo aprobado no se puede revocar una vez instanciado.** Instanciar sube el refcount del
    // código, y `remove_code` exige que sea 0 (vm/mod.rs:174). Las instancias no se pueden matar:
    // `terminate` es inestable, y `UnsafeUnstableInterface = false` lo rechaza al subir. Lo que
    // queda es `revive.set_code` sobre cada instancia (Root, una por una) o un runtime upgrade.
    // En la práctica, la lista sólo crece: se aprueba después de revisar, no antes. La revocación
    // de verdad va con el registro de DApps (F1 de `ORIGIN_DAPPS_V1`), que tendrá storage para
    // ello. Lo encontró la revisión adversarial de la spec 23.
    //
    // Todo código nuevo pasa por aquí: `upload_code` y `bare_upload_code` piden `UploadOrigin`, y
    // `instantiate_with_code` y `eth_instantiate_with_code` lo piden además del de instanciar
    // (pallet-revive 0.10.1, lib.rs:1154-1171 y 1525). Un contrato que instancia a otro sólo puede
    // nombrar un código guardado (exec.rs: `instantiate` recibe un H256). El de un firmado, por
    // tanto, no puede subir código por ningún camino: ni directo, ni con código, ni desde un
    // contrato. Root no instancia con su origen (`InstantiateOrigin` es de firmados); con
    // `sudo_as` puede actuar como cualquier cuenta, también como `CuentaDeContratos`, y eso es
    // poder de Root, no un agujero.
    type UploadOrigin = frame_system::EnsureRootWithSuccess<ChainAccountId, CuentaDeContratos>;
    // Cualquiera instancia y llama un código aprobado: son plantillas revisadas. Antes tiene que
    // mapear su cuenta (`map_account`; si no, `AccountUnmapped`) y tener para los depósitos. Un
    // firmado instancia con `instantiate(code_hash)`: `instantiate_with_code` le da `BadOrigin`
    // incluso con los bytes exactos de un código aprobado, porque `UploadOrigin` se mira antes de
    // ver si el código ya existe.
    type InstantiateOrigin = EnsureSigned<ChainAccountId>;

    // ── Authorship + Safety toggles ────────────────────────────
    // pallet-revive 0.10.1 stable2509-3 NO expone DebugEnabled (added 0.12+).
    // RuntimeOrigin NO expone direct (consumed transitively via RuntimeCall).
    // FeeInfo NO expone (added 0.12+). MaxEthExtrinsicWeight NO expone (added 0.12+).
    // GasScale NO expone (added 0.12+). DepositPerChildTrieItem NO expone (added 0.12+).
    type FindAuthor = (); // returns None Slice 3.1 (sin pallet_authorship)
    type UnsafeUnstableInterface = ConstBool<false>; // testnet-only feature gate
}

// ============================================================
// pallet_sudo::Config — FIX-5 governability (Root origin, audit V2-CA1)
// ============================================================
//
// La cadena no se gobernaba: las dispatchables admin de Governance (add/remove
// council, mark/unmark advisor, treasury_disbursement — todas `ensure_root`)
// eran no-invocables sin un Root origin, y la tesorería 250M quedaba congelada.
// pallet-sudo provee Root origin canonical vía una sudo key única.
//
// SUNSET canonical: la sudo key es interim (Foundation multisig humano, seteada
// en genesis). ANTES de mainnet se migra a governance real (pallet-collective +
// pallet-referenda) y se remueve sudo — la cadena se auto-gobierna sin Root.
impl pallet_sudo::Config for Runtime {
    type RuntimeEvent = RuntimeEvent;
    type RuntimeCall = RuntimeCall;
    type WeightInfo = pallet_sudo::weights::SubstrateWeight<Runtime>;
}

// ============================================================
// origin_chain_validators::Config (spec 22): quién valida
// ============================================================

/// El filtro de llamadas del runtime: todo pasa salvo `session.purge_keys` (ver `BaseCallFilter`).
pub struct SinPurgarLlavesDeSesion;
impl frame_support::traits::Contains<crate::RuntimeCall> for SinPurgarLlavesDeSesion {
    fn contains(call: &crate::RuntimeCall) -> bool {
        !matches!(
            call,
            crate::RuntimeCall::Session(pallet_session::Call::purge_keys { .. })
        )
    }
}

/// La finalidad está OCUPADA cuando una rotación con cambios haría que GRANDPA lo ignorase y
/// Aura no (pallet-grandpa 43, `on_new_session` → `schedule_change`):
/// - hay un cambio pendiente (`PendingChange`): `ChangePending`. Un cambio estándar con retraso 0
///   nace y se aplica en el mismo bloque; el que dura es el forzado;
/// - hay un cambio forzado pedido (`Stalled`) y GRANDPA aún no lo admite (`NextForced` > ahora):
///   `TooSoon`, y además se pierde el `Stalled`;
/// - hay un cambio forzado pedido y la cola de la sesión está vacía: GRANDPA programa el cambio
///   con `changed || Stalled::exists()`, así que forzaría un conjunto VACÍO aunque nada cambie.
///   Sólo se llega por Root (`sudo_as` + `purge_keys` sobre el único validador). Mientras dure, no
///   se rota: la salida es `system.kill_storage` sobre `Stalled` y volver a registrar las llaves.
///   Rotar igual dejaría a GRANDPA sin autoridades.
///
/// Revisiones adversariales del spec 22: la primera guarda sólo miraba `PendingChange`, y la
/// segunda encontró la cola vacía.
pub struct FinalidadDeGrandpa;
impl origin_chain_validators::Finalidad<BlockNumber> for FinalidadDeGrandpa {
    fn ocupada(ahora: BlockNumber) -> bool {
        pallet_grandpa::PendingChange::<Runtime>::exists()
            || (pallet_grandpa::Stalled::<Runtime>::exists()
                && (pallet_grandpa::NextForced::<Runtime>::get().is_some_and(|n| n > ahora)
                    || pallet_session::QueuedKeys::<Runtime>::decode_len().unwrap_or(0) == 0))
    }
    /// `PendingChange`, `Stalled`, `NextForced` y la longitud de `QueuedKeys`: el peor caso.
    fn lecturas() -> u64 {
        4
    }
    /// Un forzado pedido que GRANDPA ya admite (`NextForced` alcanzado) y la cola llena del
    /// génesis: la guarda lee las cuatro y deja rotar.
    #[cfg(feature = "runtime-benchmarks")]
    fn peor_caso_libre(ahora: BlockNumber) {
        pallet_grandpa::PendingChange::<Runtime>::kill();
        pallet_grandpa::Stalled::<Runtime>::put((1, 0));
        pallet_grandpa::NextForced::<Runtime>::put(ahora);
    }
}

impl origin_chain_validators::Config for Runtime {
    type RuntimeEvent = RuntimeEvent;
    /// Hoy Root (la llave de transición). La DAO cuando se retire sudo (GOVERNANCE_SUNSET).
    type AdminOrigin = frame_system::EnsureRoot<ChainAccountId>;
    /// El mismo tope que `MaxAuthorities` de Aura y de GRANDPA (lo comprueba un test).
    type MaxValidators = ConstU32<32>;
    /// Nunca menos de uno.
    type MinValidators = ConstU32<1>;
    type Finalidad = FinalidadDeGrandpa;
    /// Del certificado de Laurha del 4-nov (scripts/bench/certificados/2026-11-04-spec22-laurha.rs).
    type WeightInfo = origin_chain_validators::weights::SubstrateWeight<Runtime>;
}
