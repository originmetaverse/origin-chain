//! # origin-chain-bridges
//!
//! Cross-chain bridges per **CHN-5** — export-first canonical. Origin assets
//! attested on Origin Chain bridge OUTWARD to external chains. External NFTs
//! do NOT auto-import (trust boundary: Origin canon outward).
//!
//! ## Phase 7 milestones (Sesiones 51-58)
//!
//! - 7.1 Polkadot Agile Coretime registration (Bulk or On-Demand)
//! - 7.2 XCM channels: USDC/USDT stablecoin liquidity
//! - 7.3 KILT Protocol integration (academic identity, shared con Sussi)
//! - 7.4 ERC-20 wrapped OGC specification
//! - 7.5 Ethereum L2 bridge (Arbitrum via Snowbridge or Wormhole)
//!
//! Bitcoin bridge explicitly NOT in V1 per CHN-5.

#![deny(missing_docs)]

/// Placeholder marker for the bridges module. Replaced in Phase 7.1.
#[derive(Debug, Clone, Copy, Default)]
pub struct BridgeConfig;

#[cfg(test)]
mod tests {
    use super::*;
    use origin_chain_types::BridgeDestination;

    #[test]
    fn destinations_canonical_three_variants() {
        let _polkadot = BridgeDestination::Polkadot;
        let _eth = BridgeDestination::EthereumL2;
        let _kilt = BridgeDestination::Kilt;
        let _cfg = BridgeConfig;
    }
}
