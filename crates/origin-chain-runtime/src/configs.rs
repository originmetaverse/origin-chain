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
use frame_support::traits::VariantCountOf;
use sp_runtime::traits::ConstU32;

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
    type OnTimestampSet = (); // Phase 1.2: Aura wired aquí cuando se integre
    type MinimumPeriod = MinimumPeriod;
    type WeightInfo = pallet_timestamp::weights::SubstrateWeight<Runtime>;
}

// ============================================================
// pallet_transaction_payment::Config canonical (CHN-8 fee economy)
// ============================================================

parameter_types! {
    /// Operational fee multiplier canonical: 5x baseline canonical Substrate.
    pub const OperationalFeeMultiplier: u8 = 5;
}

impl pallet_transaction_payment::Config for Runtime {
    type RuntimeEvent = RuntimeEvent;
    /// On-charge transaction canonical: usa `pallet_transaction_payment` default
    /// charge mechanism. Phase 2.4 lo refactor canonical para integrar
    /// `OriginFees` trait (CHN-8 multi-tier fee matrix).
    type OnChargeTransaction =
        pallet_transaction_payment::FungibleAdapter<crate::Balances, ()>;
    type OperationalFeeMultiplier = OperationalFeeMultiplier;
    type WeightToFee = frame_support::weights::IdentityFee<Balance>;
    type LengthToFee = frame_support::weights::IdentityFee<Balance>;
    type FeeMultiplierUpdate = ();
    type WeightInfo = pallet_transaction_payment::weights::SubstrateWeight<Runtime>;
}
