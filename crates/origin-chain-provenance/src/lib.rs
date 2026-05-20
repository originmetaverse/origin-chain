//! # origin-chain-provenance
//!
//! `ProvenanceLedger` implementation: asset attestation via BLAKE3 + Ed25519,
//! Merkle-anchored per block. CHN-7 canonical. Stub crate in v0.0.1.
//!
//! ## Phase 2 milestones
//!
//! - 2.1 `origin-chain-provenance-ledger` crate scaffolding
//! - 2.2 `ProvenanceLedger::attest_asset` extrinsic
//! - 2.3 `ProvenanceLedger::verify_provenance` query
//! - 2.7 `pallet_agent_identity` (AGI DID: `is_agent` + provenance proof)
//! - 2.8 Noesis validation gate: solo assets con `Passed` se attestean
//!
//! ## Consumers (Day 1 unblocked via trait)
//!
//! - Trinity (Phanes) — every 3D mesh attested
//! - Codex — `.odoc` BLAKE3 anchored on Vault tier
//! - Ethos (Sussi) — credential NFT mint via institutional signer
//! - Atelier (Marihan) — skill NFT mint via creator wallet

#![deny(missing_docs)]

/// Placeholder marker for the provenance module. Replaced by concrete pallet in Phase 2.1.
#[derive(Debug, Clone, Copy, Default)]
pub struct ProvenanceConfig;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stub_crate_compiles_with_blake3() {
        // Smoke test that BLAKE3 dep wires up correctly.
        let hash = blake3::hash(b"origin chain canonical");
        assert_eq!(hash.as_bytes().len(), 32);
        let _cfg = ProvenanceConfig;
    }
}
