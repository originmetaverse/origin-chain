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

use crate::{AccountId, AssetHash, ChainError, Signature};

/// Canonical attestation record stored on-chain. Compact (~140 bytes) so it fits
/// in a single extrinsic without bloating block size.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[derive(parity_scale_codec::Encode, parity_scale_codec::Decode, scale_info::TypeInfo)]
pub struct AssetAttestation {
    /// BLAKE3 32-byte content hash of the asset bytes (off-chain).
    pub hash: AssetHash,
    /// Wallet that signed the attestation — typically the asset creator.
    pub creator: AccountId,
    /// Ed25519 signature over `hash` by `creator`.
    pub signature: Signature,
    /// Block number at which the attestation was committed. Set by the runtime.
    pub anchored_at_block: u64,
    /// Optional AGI co-author chain. Empty for purely human-authored assets;
    /// populated for Synthesizer / Forge / Skill outputs that include AGI input
    /// (per Inmutable #41 cross-species co-authorship).
    pub agent_chain: alloc::vec::Vec<AccountId>,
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
    fn attestation_roundtrip_serde() {
        let att = AssetAttestation {
            hash: AssetHash::new([1u8; 32]),
            creator: AccountId::new([2u8; 32]),
            signature: Signature::new([3u8; 64]),
            anchored_at_block: 42,
            agent_chain: vec![],
        };
        let json = serde_json::to_string(&att).unwrap();
        let parsed: AssetAttestation = serde_json::from_str(&json).unwrap();
        assert_eq!(att, parsed);
    }

    #[test]
    fn attestation_supports_agi_co_authorship() {
        // Inmutable #41 — agent_chain may carry AGI co-authors.
        let agi1 = AccountId::new([10u8; 32]);
        let agi2 = AccountId::new([11u8; 32]);
        let att = AssetAttestation {
            hash: AssetHash::new([1u8; 32]),
            creator: AccountId::new([2u8; 32]),
            signature: Signature::new([3u8; 64]),
            anchored_at_block: 0,
            agent_chain: vec![agi1, agi2],
        };
        assert_eq!(att.agent_chain.len(), 2);
    }
}
