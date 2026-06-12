//! # origin-chain-types
//!
//! Canonical trait + type definitions for **Origin Chain** (Pilar 4 Origin Metaverse).
//!
//! This crate publishes the **Day 1 unblock interfaces** that all sibling crates
//! across the ecosystem consume when interacting with the chain. It contains NO
//! runtime, NO consensus, NO storage — only the trait surfaces and the canonical
//! types that flow through them.
//!
//! Per Charon's Coordination Policy §5.1 (trait-first Day 1 unblock), this crate
//! exists so that hermanos can compile against canonical interfaces immediately,
//! without waiting for the full Substrate runtime to land.
//!
//! ## Canonical traits
//!
//! - [`ProvenanceLedger`] — asset attestation (Trinity / Codex / Ethos consumers)
//! - [`OgcLedger`] — token balances + transfers (OMC marketplace + Treasury)
//! - [`ChainBridge`] — cross-chain asset export (Trinity, Phase 7)
//! - [`GovernanceProposal`] — DAO proposals + voting (Foundation)
//! - [`FeeCalculator`] — multi-tier fee economy (Mathi HardwareTier consumer)
//!
//! ## Canonical types
//!
//! - [`Ogc`] — Origin Coin amount (newtype around u128, 18 decimals canonical)
//! - [`AccountId`] — wallet identifier (Ed25519 public key, 32 bytes)
//! - [`AssetHash`] — BLAKE3 32-byte content hash
//! - [`HardwareTier`] — Mathi-canonical hardware tier ladder (mirror)
//! - [`AssetQualityTier`] — Standard or Hero (Phanes/Mathi joint canonical)
//! - [`Signature`] — Ed25519 signature, 64 bytes
//!
//! ## Inmutables enforced
//!
//! - **#16** HTS Ley I — fee matrix anti-clasista (see [`FeeCalculator`])
//! - **#26** Content-Addressed Immutability — [`AssetHash`] BLAKE3 canonical
//! - **#37** Origin FREE Tier Perpetua — wallet creation always free, validation earns OGC

#![cfg_attr(not(feature = "std"), no_std)]
#![deny(missing_docs)]

extern crate alloc;

pub mod accounts;
pub mod actions;
pub mod assets;
pub mod attestation;
/// FIX-4: verificador de attestation on-chain — mensaje domain-separado +
/// decoder postcard secuencial del SigningPayload de Ergon (espejo ASP-3).
pub mod attestation_verify;
pub mod errors;
pub mod fees;
pub mod governance;
pub mod identity;
pub mod ogc;
pub mod pallets;
pub mod provenance;
pub mod tiers;

pub use accounts::{AccountId, Signature};
pub use actions::ChainAction;
pub use assets::AssetHash;
pub use attestation::{
    Blake3Hash, OitIdentity, SeverityTier, ValidationAttestation, ValidationVerdict,
};
pub use attestation_verify::{
    attestation_signed_message, decode_signing_payload, DecodedSigningPayload,
    SigningPayloadError, ATTESTATION_DOMAIN_TAG,
};
pub use errors::ChainError;
pub use fees::{FeeCalculator, OperationKind};
pub use governance::{GovernanceProposal, ProposalId, Vote, VoteStance};
pub use identity::{AgentIdentity, AgentKind, Did};
pub use ogc::{Ogc, OgcLedger};
pub use pallets::{OriginFees, OriginProvenance, OriginValidatorEconomy, SlashReason};
pub use provenance::{AgentChain, AgentChainBound, AssetAttestation, ProvenanceLedger};
pub use tiers::{AssetQualityTier, HardwareTier, SubscriptionTier};

/// Bridge trait for cross-chain asset export. Export-first per CHN-5 — Origin
/// assets attested locally then bridged outward (Polkadot, Ethereum L2). External
/// NFTs do NOT auto-import.
pub trait ChainBridge {
    /// Bridge an asset attestation to an external chain. Returns the foreign
    /// transaction id once the bridge confirms the message.
    fn bridge_asset(
        &self,
        asset: &AssetAttestation,
        destination: BridgeDestination,
    ) -> Result<ForeignTxId, ChainError>;
}

/// Supported bridge destinations per CHN-5 (export-first canonical).
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum BridgeDestination {
    /// Polkadot relay chain via Agile Coretime + XCM.
    Polkadot,
    /// Ethereum L2 (Arbitrum) via Snowbridge or Wormhole. Phase 3+.
    EthereumL2,
    /// KILT Protocol for academic identity attestation.
    Kilt,
}

/// Opaque foreign transaction identifier returned by a bridge. Encoded as a
/// 32-byte fixed buffer to fit cross-chain hash formats without heap.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct ForeignTxId(pub [u8; 32]);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bridge_destination_serde_roundtrip() {
        let dest = BridgeDestination::Polkadot;
        let json = serde_json::to_string(&dest).unwrap();
        assert_eq!(json, "\"Polkadot\"");
    }

    #[test]
    fn foreign_tx_id_zero_canonical() {
        let id = ForeignTxId([0u8; 32]);
        assert_eq!(id.0.len(), 32);
    }
}
