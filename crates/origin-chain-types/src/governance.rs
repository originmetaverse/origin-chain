//! Governance trait — Foundation DAO proposals + voting per CHN-4.
//!
//! AI-Driven Human-Guarded: 5 AI governance agents (OIP Analyst, Treasury Guardian,
//! Education Impact Scorer, Network Health Monitor, Compliance Sentinel) ADVISE
//! only. Humans-only vote canonical, non-negotiable. AI agent accounts are
//! flagged `governance_advisor` and the runtime programmatically rejects any
//! vote extrinsic from them.

use crate::{AccountId, ChainError};

/// Opaque proposal identifier. 32 bytes to fit a content-addressed proposal hash.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, serde::Serialize, serde::Deserialize,
)]
#[derive(parity_scale_codec::Encode, parity_scale_codec::Decode)]
#[derive(parity_scale_codec::DecodeWithMemTracking)]
#[derive(parity_scale_codec::MaxEncodedLen, scale_info::TypeInfo)]
pub struct ProposalId(pub [u8; 32]);

/// Stance taken by a voter on a proposal.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, serde::Serialize, serde::Deserialize,
)]
#[derive(parity_scale_codec::Encode, parity_scale_codec::Decode)]
#[derive(parity_scale_codec::DecodeWithMemTracking)]
#[derive(parity_scale_codec::MaxEncodedLen, scale_info::TypeInfo)]
pub enum VoteStance {
    /// In favor of the proposal.
    Aye,
    /// Against the proposal.
    Nay,
    /// Abstain — counted toward quorum but not toward tally.
    Abstain,
}

/// A single cast vote, stake-weighted at the time of the extrinsic.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[derive(parity_scale_codec::Encode, parity_scale_codec::Decode)]
#[derive(parity_scale_codec::DecodeWithMemTracking)]
#[derive(parity_scale_codec::MaxEncodedLen, scale_info::TypeInfo)]
pub struct Vote {
    /// Wallet that cast the vote. MUST NOT be flagged `governance_advisor`.
    pub voter: AccountId,
    /// Stance taken.
    pub stance: VoteStance,
    /// OGC stake weight at vote time (1 OGC = 1 vote, CHN-4).
    pub weight: u128,
}

/// Canonical governance proposal trait. Consumed by Foundation governance
/// frontend + AI advisor agents (read-only) + Pallet Democracy.
pub trait GovernanceProposal {
    /// Submit an OIP (Origin Improvement Proposal). Requires ≥1,000 OGC stake
    /// per CHN-4. Returns the proposal id on success.
    fn submit_proposal(
        &self,
        proposer: &AccountId,
        title: &str,
        body_hash: [u8; 32],
        stake: crate::Ogc,
    ) -> Result<ProposalId, ChainError>;

    /// Cast a vote on an open proposal. Fails if proposer is a governance advisor
    /// (humans-only vote canonical, CHN-4), or if voting period is closed.
    fn vote(&self, proposal: ProposalId, vote: Vote) -> Result<(), ChainError>;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn vote_stance_serde_canonical_strings() {
        assert_eq!(
            serde_json::to_string(&VoteStance::Aye).unwrap(),
            "\"Aye\""
        );
        assert_eq!(
            serde_json::to_string(&VoteStance::Nay).unwrap(),
            "\"Nay\""
        );
        assert_eq!(
            serde_json::to_string(&VoteStance::Abstain).unwrap(),
            "\"Abstain\""
        );
    }

    #[test]
    fn proposal_id_size_canonical_32_bytes() {
        assert_eq!(core::mem::size_of::<ProposalId>(), 32);
    }
}
