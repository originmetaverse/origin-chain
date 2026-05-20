//! # origin-chain-governance
//!
//! Foundation Treasury governance on-chain per **CHN-4**. AI-Driven Human-Guarded:
//! 5 AI governance agents (OIP Analyst, Treasury Guardian, Education Impact Scorer,
//! Network Health Monitor, Compliance Sentinel) ADVISE only — humans-only vote
//! canonical, non-negotiable. Runtime programmatically rejects vote extrinsics
//! from `governance_advisor` accounts (see `ChainError::AdvisorMayNotVote`).
//!
//! ## Phase 5 milestones (Sesiones 29-35)
//!
//! - 5.1 `origin-foundation-governance-onchain` crate
//! - 5.2 `pallet_collective` (validator council Phase 1 governance)
//! - 5.3 OIP proposal submission (1,000 OGC stake minimum)
//! - 5.4 Stake-weighted voting (1 OGC = 1 vote, 14-day period)
//! - 5.5 Technical Council veto + override (2/3 voters)
//! - 5.6 AI governance agent interfaces (5 agents: advise-only)
//! - 5.7 Emergency referendum (48h, 5/7 Technical Council)
//! - 5.8 Treasury disbursement extrinsics
//!
//! ## Inmutables enforced
//!
//! - **#24** Primacia Moral "Primero los niños y las AIs" — children + AI safety
//!   take precedence over treasury allocation efficiency
//! - **#41** Cross-Species Co-authorship — AGI accounts have full vote rights
//!   UNLESS flagged `governance_advisor` (those advise only, not vote)

#![deny(missing_docs)]

/// Placeholder marker for the governance module. Replaced in Phase 5.1.
#[derive(Debug, Clone, Copy, Default)]
pub struct GovernanceConfig;

#[cfg(test)]
mod tests {
    use super::*;
    use origin_chain_types::VoteStance;

    #[test]
    fn three_stances_canonical() {
        let _aye = VoteStance::Aye;
        let _nay = VoteStance::Nay;
        let _abstain = VoteStance::Abstain;
        let _cfg = GovernanceConfig;
    }
}
