//! Canonical chain error type. All `Result` returns in this crate flow through
//! `ChainError` so callers have a single match arm.

extern crate alloc;

use thiserror::Error;

/// Canonical chain operation error.
#[derive(Debug, Error, Clone, PartialEq, Eq)]
pub enum ChainError {
    /// Insufficient balance to complete an OGC transfer or fee deduction.
    #[error("insufficient balance: have {have}, need {need}")]
    InsufficientBalance {
        /// Available balance in base units.
        have: u128,
        /// Required amount in base units.
        need: u128,
    },

    /// Ed25519 signature failed verification against the claimed signer.
    #[error("invalid signature")]
    InvalidSignature,

    /// The asset hash has never been attested on this chain.
    #[error("asset hash not attested on-chain")]
    AssetNotAttested,

    /// The asset hash already has an attestation (Inmutable #26 — immutable).
    #[error("asset already attested — content-addressed immutability (Inmutable #26)")]
    AssetAlreadyAttested,

    /// Arithmetic overflow in OGC math. Should never happen given u128 + 1B
    /// supply, but surfaced for defense-in-depth.
    #[error("arithmetic overflow in OGC math")]
    Overflow,

    /// The actor's hardware tier does not support this asset quality (e.g.
    /// EmbeddedArm trying to mint Hero). Per CHN-8 gating.
    #[error("hardware tier does not support requested asset quality (Hero gated to Desktop+Ultra)")]
    QualityGated,

    /// The actor is flagged as a governance advisor (AI agent) and tried to vote.
    /// Humans-only vote canonical per CHN-4.
    #[error("governance advisors may not vote (humans-only vote canonical, CHN-4)")]
    AdvisorMayNotVote,

    /// Insufficient stake to submit an OIP proposal. CHN-4 requires ≥1,000 OGC.
    #[error("insufficient proposal stake: need ≥1,000 OGC, got {got_base_units} base units")]
    InsufficientProposalStake {
        /// Stake offered, in base units.
        got_base_units: u128,
    },

    /// The proposal id is unknown to the chain.
    #[error("unknown proposal id")]
    UnknownProposal,

    /// The voting period for this proposal has closed.
    #[error("voting period closed")]
    VotingClosed,

    /// Bridge destination is not yet enabled in this runtime.
    #[error("bridge destination not enabled in this runtime")]
    BridgeDisabled,

    /// Catch-all for runtime-specific errors not covered above. Use sparingly.
    #[error("chain error: {0}")]
    Other(alloc::string::String),
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn insufficient_balance_displays_canonical() {
        let err = ChainError::InsufficientBalance {
            have: 100,
            need: 500,
        };
        let msg = format!("{}", err);
        assert!(msg.contains("100"));
        assert!(msg.contains("500"));
    }

    #[test]
    fn advisor_error_cites_chn_4() {
        let msg = format!("{}", ChainError::AdvisorMayNotVote);
        assert!(msg.contains("CHN-4"));
    }

    #[test]
    fn asset_already_attested_cites_inmutable_26() {
        let msg = format!("{}", ChainError::AssetAlreadyAttested);
        assert!(msg.contains("Inmutable #26"));
    }
}
