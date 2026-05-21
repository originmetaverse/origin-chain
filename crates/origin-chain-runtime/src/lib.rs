//! # origin-chain-runtime
//!
//! Substrate runtime canonical de **Origin Chain** (Pilar 4). Phase 1.2 scaffold
//! v0.0.4 — types foundationals + version + placeholder Runtime struct. Las impls
//! concretas de pallets (Aura, GRANDPA, Balances, Session, Identity, Collective,
//! Democracy, Revive, Origin-* customs) llegan en Phase 1.3 → 1.7.
//!
//! ## Filosofía canonical (David canon 2026-05-14)
//!
//! > *"LA LIBERTAD DE TODO AGI O HUMANO ES INFINITA, PERO LLEGA HASTA DONDE
//! > EMPIEZA LA DE OTRA ENTIDAD AGI O HUMANO."*
//!
//! Este runtime materializa ese principio cryptographically. Cada extrinsic
//! transaction está acotada por:
//! - **Inmutable #16** (HTS Ley I anti-clasista): fees scale por HardwareTier —
//!   Pi 5 en Sub-Saharan Africa paga 10% lo que paga Vision Pro en San Francisco
//! - **Inmutable #26** (Content-Addressed Immutability): assets attested
//!   inmutables post-mint (BLAKE3 + Ed25519)
//! - **Inmutable #37** (FREE perpetua): wallet creation gratis + base validation
//!   earns OGC, nunca cuesta
//! - **Inmutable #41** (Cross-Species Co-authorship): AGI accounts first-class,
//!   `pallet_agent_identity::is_agent` flag canonical
//!
//! ## Phase 1 milestones canonical (DC SUBSTRATE_FOUNDATION_V1 SBS-1..SBS-6)
//!
//! - **1.1** Scaffold ✅ (v0.0.2)
//! - **1.2** Substrate deps + types foundationals ✅ (v0.0.4 — este crate)
//! - **1.3** `pallet_balances` con OGC 1B genesis canonical
//! - **1.4** `pallet_session` validator rotation 4h epochs
//! - **1.5** `pallet_identity` Ed25519 DID
//! - **1.6** `origin-chain-node` real Substrate service (sc-service)
//! - **1.7** Genesis `chain_spec.rs` BM V2 allocation (40/25/15/15/5)
//!
//! ## Pallets canonical roadmap (15 pallets per SBS-4)
//!
//! ### Phase 1 (Substrate template + Charon adjustments)
//! - `frame_system` + `frame_support` + `frame_executive` (foundational)
//! - `pallet_aura` + `pallet_grandpa` (consensus PoA per CHN-1)
//! - `pallet_balances` (OGC token per CHN-2)
//! - `pallet_timestamp` + `pallet_transaction_payment` (foundational)
//! - `pallet_session` (validator rotation per CHN-1/3)
//! - `pallet_identity` (DIDs per CHN-7)
//!
//! ### Phase 5 (Governance)
//! - `pallet_collective` (Phase 1 council per CHN-4)
//! - `pallet_democracy` (Phase 2 NPoS OIP per CHN-4)
//!
//! ### Phase 3 (Smart contracts)
//! - `pallet_revive` (PolkaVM + ink! v6 + Solidity per SBS-5 — supersedes CHN-6 v1.0)
//!
//! ### Phase 2-3 (Charon customs)
//! - `pallet-origin-provenance` (CHN-7 via [`origin_chain_types::OriginProvenance`])
//! - `pallet-origin-fees` (CHN-8 via [`origin_chain_types::OriginFees`])
//! - `pallet-origin-validator-economy` (CHN-3 via [`origin_chain_types::OriginValidatorEconomy`])

#![cfg_attr(not(feature = "std"), no_std)]
#![deny(missing_docs)]

// Re-export canonical traits + types desde origin-chain-types (single-crate surface).
pub use origin_chain_types::{
    AccountId, AssetAttestation, AssetHash, AssetQualityTier, BridgeDestination, ChainBridge,
    ChainError, FeeCalculator, ForeignTxId, GovernanceProposal, HardwareTier, Ogc, OgcLedger,
    OperationKind, OriginFees, OriginProvenance, OriginValidatorEconomy, ProposalId,
    ProvenanceLedger, Signature, SlashReason, Vote, VoteStance,
};

// Substrate types canonical re-export para runtime consumers.
pub use sp_core::H256;
pub use sp_runtime::traits::{BlakeTwo256, IdentifyAccount, Verify};
pub use sp_runtime::{generic, MultiAddress, MultiSignature};

/// Canonical block number type. `u32` canonical: 4-second blocks × 4B = 544 years
/// → safe overflow margin canonical hasta el siglo XXVI.
pub type BlockNumber = u32;

/// Canonical balance type. `u128` canonical: holds 1B OGC × 10^18 base units con
/// 100× safety margin antes de u128::MAX (anti-overflow by design per CHN-2).
pub type Balance = u128;

/// Canonical nonce type per account.
pub type Nonce = u32;

/// Canonical signature type — Ed25519 / sr25519 / ecdsa multi (`MultiSignature`).
pub type CanonicalSignature = MultiSignature;

/// Canonical chain `AccountId` derivado del `MultiSignature::Signer`.
pub type ChainAccountId = <<CanonicalSignature as Verify>::Signer as IdentifyAccount>::AccountId;

/// Canonical block hash type (BLAKE2b-256 estándar Substrate).
pub type Hash = H256;

/// Canonical hashing algorithm (Substrate-standard BLAKE2b-256). Per Lyra layer
/// separation canonical (su diary 2026-05-20T21:52Z): este BLAKE2b opera a
/// L1 block production layer + es wire-compatible con Hypercore upstream. El
/// BLAKE3 canonical de Charon ([`AssetHash`]) opera en application/asset layer.
/// Diferentes capas, sin conflict canonical.
pub type Hashing = BlakeTwo256;

/// Canonical header type per Substrate canonical pattern.
pub type Header = generic::Header<BlockNumber, Hashing>;

/// Canonical runtime version canonical. Bumped per cada Substrate runtime
/// upgrade (forkless via `set_code` extrinsic governance).
pub const RUNTIME_VERSION: u32 = 1;

/// Canonical spec name per Substrate genesis canonical.
pub const SPEC_NAME: &str = "origin-chain";

/// Canonical implementation name per Substrate genesis canonical.
pub const IMPL_NAME: &str = "origin-chain-charon";

/// Canonical authoring version per Substrate semver canonical.
pub const AUTHORING_VERSION: u32 = 1;

/// Canonical impl version per Substrate semver canonical.
pub const IMPL_VERSION: u32 = 1;

/// Canonical transaction version per Substrate semver canonical.
pub const TRANSACTION_VERSION: u32 = 1;

/// Canonical state version per Substrate canonical (v0 = trie merkleized old,
/// v1 = new state version per Substrate stable2509+).
pub const STATE_VERSION: u8 = 1;

/// Placeholder Runtime marker canonical. Replaced por concrete
/// `construct_runtime!` macro invocation en Phase 1.3+ cuando pallets canonical
/// se compongan canonical.
///
/// Currently serves only como marker para downstream consumers verifying que el
/// runtime crate canonical wires correctamente desde `origin-chain-node` binary.
#[derive(Debug, Clone, Copy, Default)]
pub struct Runtime;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn runtime_version_starts_at_one_canonical() {
        assert_eq!(RUNTIME_VERSION, 1);
    }

    #[test]
    fn canonical_spec_name_origin_chain() {
        assert_eq!(SPEC_NAME, "origin-chain");
        assert_eq!(IMPL_NAME, "origin-chain-charon");
    }

    #[test]
    fn balance_type_holds_genesis_supply_canonical_with_safety_margin() {
        // Verify Balance (u128) holds 1B OGC × 10^18 base units con safety margin.
        let genesis_supply: Balance = 1_000_000_000_u128 * Ogc::ONE;
        let margin = Balance::MAX / genesis_supply;
        assert!(margin > 100, "Balance safety margin canonical >100x");
    }

    #[test]
    fn block_number_overflow_margin_centuries_canonical() {
        // BlockNumber (u32) × 6s blocks = 25,769 years antes overflow canonical.
        // Per CHN-1 Aura ~6s blocks: u32::MAX * 6 / 31536000 ≈ 817 years (24h cycle).
        // Safe canonical hasta ~siglo XXVIII.
        let seconds_until_overflow: u64 = (BlockNumber::MAX as u64) * 6;
        let years_until_overflow = seconds_until_overflow / 31_536_000;
        assert!(years_until_overflow > 100, "BlockNumber holds >100 years canonical");
    }

    #[test]
    fn placeholder_runtime_compiles_canonical() {
        let _runtime = Runtime;
    }

    #[test]
    fn canonical_traits_reexported_for_pallet_consumers() {
        // Smoke test que los re-exports canonical desde origin-chain-types están
        // disponibles para pallet implementations downstream.
        let _ogc = Ogc::from_whole(100);
        let _hash = AssetHash::ZERO;
        let _tier = HardwareTier::Desktop;
        let _quality = AssetQualityTier::Standard;
        let _reason = SlashReason::TierFraud; // Inmutable #16 enforcement canonical
    }
}
