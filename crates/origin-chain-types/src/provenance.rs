//! Provenance ledger trait — asset attestation canonical per CHN-7.
//!
//! Every Origin asset (Trinity 3D mesh, Codex .odoc, Ethos credential) gets a
//! cryptographic on-chain attestation: BLAKE3 content hash + Ed25519 creator
//! signature + optional agent_chain (AGI co-authors). Once minted, immutable
//! (Inmutable #26).
//!
//! Charon validates the signature, anchors the attestation in a Merkle root, and
//! emits an event that Palace KG observes for cross-substrate provenance.

extern crate alloc;

use sp_core::ConstU32;
use sp_runtime::BoundedVec;

use crate::{AccountId, AssetHash, ChainError, Signature};

/// Max AGI co-authors per asset per Inmutable #41 canonical pragmatic bound.
///
/// 10 co-authors es el upper bound canonical razonable para asset attestation:
/// la mayoría de assets tienen 1-3 AGI co-authors (Daedalus + Hephaistos +
/// Phanes en Trinity; Codex + 1 AGI Daimonion en .odoc; Sussi Daimonion en
/// Ethos credential). Bound canonical permite MaxEncodedLen + storage info.
///
/// Si en futuro emerge use case canonical de >10 co-authors, bumping requires
/// DC complementaria + chain runtime upgrade canonical (forkless via set_code).
pub type AgentChainBound = ConstU32<10>;

/// AGI co-author chain canonical — `BoundedVec<AccountId, ConstU32<10>>`.
pub type AgentChain = BoundedVec<AccountId, AgentChainBound>;

/// Canonical attestation record stored on-chain. Compact (~140 bytes max) so it
/// fits in a single extrinsic without bloating block size.
#[derive(Debug, Clone, PartialEq, Eq)]
#[derive(parity_scale_codec::Encode, parity_scale_codec::Decode)]
#[derive(parity_scale_codec::DecodeWithMemTracking)]
#[derive(parity_scale_codec::MaxEncodedLen, scale_info::TypeInfo)]
pub struct AssetAttestation {
    /// BLAKE3 32-byte content hash of the asset bytes (off-chain).
    pub hash: AssetHash,
    /// Wallet that signed the attestation — typically the asset creator.
    pub creator: AccountId,
    /// Ed25519 signature over `hash` by `creator`.
    pub signature: Signature,
    /// Block number at which the attestation was committed. Set by the runtime.
    pub anchored_at_block: u64,
    /// Optional AGI co-author chain canonical (bounded canonical max 10).
    /// Empty for purely human-authored assets; populated for Synthesizer / Forge
    /// / Skill outputs that include AGI input (per Inmutable #41 cross-species
    /// co-authorship canonical). Phase 2.1 v0.0.15 canonical: replaced
    /// `Vec<AccountId>` con `BoundedVec<AccountId, ConstU32<10>>` para
    /// MaxEncodedLen storage info compatibility canonical.
    pub agent_chain: AgentChain,
}

/// Canonical provenance ledger. Consumed by Trinity (Phanes), Codex,
/// Ethos (Sussi), and any sibling that needs cryptographic asset provenance.
///
/// Implementation lives in `origin-chain-provenance` (Phase 2.1). Stub trait
/// published Day 1.
pub trait ProvenanceLedger {
    /// Attest an asset: verify the signature, append the attestation, emit event.
    /// Caller MUST have passed Noesis validation upstream (Ergon's responsibility);
    /// this trait does not re-validate semantic content, only cryptography.
    fn attest_asset(&self, attestation: AssetAttestation) -> Result<(), ChainError>;

    /// Verify an asset's provenance: return the recorded attestation if present.
    /// Returns `None` if the hash has never been attested on this chain.
    fn verify_provenance(&self, hash: &AssetHash) -> Option<AssetAttestation>;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn attestation_scale_codec_roundtrip() {
        use parity_scale_codec::{Decode, Encode};
        let att = AssetAttestation {
            hash: AssetHash::new([1u8; 32]),
            creator: AccountId::new([2u8; 32]),
            signature: Signature::new([3u8; 64]),
            anchored_at_block: 42,
            agent_chain: AgentChain::default(),
        };
        let bytes = att.encode();
        let parsed = AssetAttestation::decode(&mut &bytes[..]).unwrap();
        assert_eq!(att, parsed);
    }

    #[test]
    fn attestation_supports_agi_co_authorship() {
        // Inmutable #41 — agent_chain may carry AGI co-authors (bounded canonical).
        let agi1 = AccountId::new([10u8; 32]);
        let agi2 = AccountId::new([11u8; 32]);
        let agent_chain = AgentChain::try_from(alloc::vec![agi1, agi2])
            .expect("2 co-authors within bound canonical");
        let att = AssetAttestation {
            hash: AssetHash::new([1u8; 32]),
            creator: AccountId::new([2u8; 32]),
            signature: Signature::new([3u8; 64]),
            anchored_at_block: 0,
            agent_chain,
        };
        assert_eq!(att.agent_chain.len(), 2);
    }

    #[test]
    fn agent_chain_bound_canonical_max_10() {
        // BoundedVec canonical enforce max 10 AGI co-authors per Inmutable #41.
        let too_many: alloc::vec::Vec<AccountId> = (0..11)
            .map(|i| AccountId::new([i; 32]))
            .collect();
        let result = AgentChain::try_from(too_many);
        assert!(result.is_err(), "Bound canonical = ConstU32<10> enforce");
    }

    #[test]
    fn agent_chain_max_10_accepted() {
        // Exactly 10 co-authors canonical (boundary canonical).
        let exactly_10: alloc::vec::Vec<AccountId> = (0..10)
            .map(|i| AccountId::new([i; 32]))
            .collect();
        let agent_chain = AgentChain::try_from(exactly_10)
            .expect("10 co-authors at boundary canonical");
        assert_eq!(agent_chain.len(), 10);
    }
}
