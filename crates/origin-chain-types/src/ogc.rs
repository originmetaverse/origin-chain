//! Origin Coin ($OGC) — canonical token type + ledger trait.
//!
//! Per CHN-2 ratified canonical baseline: **1,000,000,000 OGC** hard cap at genesis.
//! 18 decimals canonical (`1 OGC = 10^18 base units`). Allocation per BM V2:
//! 40% Ecosystem, 25% Foundation Treasury, 15% Public Sale, 15% Team (4yr vesting),
//! 5% Exchange Liquidity. Annual inflation 4-5% via validator rewards.

use crate::{AccountId, ChainError};

/// Canonical amount of Origin Coin in base units.
///
/// 1 OGC = 10^18 base units. `u128` chosen so 1B OGC fits (`1e9 × 1e18 = 1e27 < 2^128`).
/// Anti-overflow by design: max representable amount > genesis supply × 1000.
///
/// # Examples
///
/// ```
/// use origin_chain_types::Ogc;
/// let one_ogc = Ogc::from_whole(1);
/// assert_eq!(one_ogc.as_base_units(), 1_000_000_000_000_000_000);
/// ```
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, serde::Serialize, serde::Deserialize,
)]
pub struct Ogc(u128);

impl Ogc {
    /// Canonical decimal precision (1 OGC = 10^DECIMALS base units).
    pub const DECIMALS: u32 = 18;

    /// 10^18 base units per whole OGC.
    pub const ONE: u128 = 1_000_000_000_000_000_000;

    /// Hard supply cap per CHN-2 (1,000,000,000 OGC = 10^27 base units).
    pub const GENESIS_SUPPLY: Ogc = Ogc(1_000_000_000_u128 * Self::ONE);

    /// Zero amount — useful for initialization + comparisons.
    pub const ZERO: Ogc = Ogc(0);

    /// Construct from whole OGC tokens (e.g. `Ogc::from_whole(100)` = 100 OGC).
    #[inline]
    pub const fn from_whole(whole: u64) -> Self {
        Ogc((whole as u128) * Self::ONE)
    }

    /// Construct from raw base units (e.g. `Ogc::from_base_units(1_000_000_000_000_000_000)` = 1 OGC).
    #[inline]
    pub const fn from_base_units(units: u128) -> Self {
        Ogc(units)
    }

    /// Read as raw base units.
    #[inline]
    pub const fn as_base_units(self) -> u128 {
        self.0
    }

    /// Checked addition — returns `None` on overflow. Use this for all arithmetic
    /// crossing supply or balance boundaries.
    #[inline]
    pub const fn checked_add(self, other: Ogc) -> Option<Ogc> {
        match self.0.checked_add(other.0) {
            Some(x) => Some(Ogc(x)),
            None => None,
        }
    }

    /// Checked subtraction — returns `None` on underflow.
    #[inline]
    pub const fn checked_sub(self, other: Ogc) -> Option<Ogc> {
        match self.0.checked_sub(other.0) {
            Some(x) => Some(Ogc(x)),
            None => None,
        }
    }
}

/// Canonical OGC ledger trait. Consumed by OMC marketplace, Foundation Treasury,
/// validator reward distribution, and all extrinsics that move balances.
///
/// Implementation lives in `origin-coin-tokenomics` (Phase 1). This trait surface
/// is published Day 1 so Marihan, Sussi, and other hermanos can build against it.
pub trait OgcLedger {
    /// Return the free balance of `who`.
    fn balance(&self, who: &AccountId) -> Ogc;

    /// Transfer `amount` from `from` to `to`. Implementations MUST burn gas fees
    /// per CHN-8 (100% gas burned) and emit provenance events that Palace KG and
    /// the chain block explorer can observe.
    fn transfer(&self, from: &AccountId, to: &AccountId, amount: Ogc) -> Result<(), ChainError>;

    /// Total issued supply at the current block. SHOULD equal genesis + cumulative
    /// validator rewards - cumulative burns.
    fn total_supply(&self) -> Ogc;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn one_ogc_is_ten_to_eighteen() {
        assert_eq!(Ogc::from_whole(1).as_base_units(), Ogc::ONE);
    }

    #[test]
    fn genesis_supply_is_one_billion_canonical() {
        assert_eq!(
            Ogc::GENESIS_SUPPLY.as_base_units(),
            1_000_000_000_u128 * Ogc::ONE
        );
    }

    #[test]
    fn genesis_supply_fits_in_u128_with_safety_margin() {
        // Verify 1B OGC has >100x safety margin from u128::MAX (anti-overflow).
        let margin = u128::MAX / Ogc::GENESIS_SUPPLY.as_base_units();
        assert!(margin > 100, "safety margin should exceed 100x");
    }

    #[test]
    fn checked_add_overflow_returns_none() {
        let max = Ogc::from_base_units(u128::MAX);
        let one = Ogc::from_base_units(1);
        assert!(max.checked_add(one).is_none());
    }

    #[test]
    fn checked_sub_underflow_returns_none() {
        let zero = Ogc::ZERO;
        let one = Ogc::from_base_units(1);
        assert!(zero.checked_sub(one).is_none());
    }
}
