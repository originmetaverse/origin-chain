//! Fee calculation trait — multi-tier fee economy canonical per CHN-8.
//!
//! Formula: `fee = base_ogc × hardware_multiplier × (1 + quality_surcharge)`
//!
//! Implementation lives in `origin-coin-tokenomics` (Phase 2.4). This trait is
//! published Day 1 so Marihan (Marketplace), Larihana (Seeds Hosting), and
//! Phanes (Trinity asset minting) can compute fees before the runtime lands.

use crate::{AssetQualityTier, HardwareTier, Ogc};

/// Classification of an on-chain operation for fee purposes. Different operations
/// have different base fees and different tier sensitivity. The runtime maps each
/// extrinsic to one of these kinds.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, serde::Serialize, serde::Deserialize,
)]
pub enum OperationKind {
    /// Plain OGC transfer between accounts. Lowest base fee.
    Transfer,
    /// Mint an asset NFT (attestation + provenance write).
    AssetMint,
    /// Sale through the canonical marketplace (91/9% split via ink!).
    MarketplaceSale,
    /// Recurring Seeds Hosting payment (0.6 OGC/world/month canonical).
    SeedsHosting,
    /// ONS name registration / renewal (Pillar 6).
    OnsRegistration,
    /// Smart contract deployment (ink! WASM).
    ContractDeploy,
    /// Smart contract method call (ink! WASM).
    ContractCall,
    /// Governance proposal submission (Pallet Democracy).
    GovernanceProposal,
}

/// Canonical fee calculator. Implementations MUST honor:
///
/// - **Inmutable #16** — fee scales inversely with hardware tier (anti-clasista).
/// - **Inmutable #37** — wallet creation + base validation never charged.
/// - **CHN-8** — formula `fee = base × hw_mult × quality_mult`.
pub trait FeeCalculator {
    /// Compute the OGC fee for an operation, given the actor's hardware tier and
    /// the quality tier of the asset (where applicable).
    fn fee_for_transaction(
        &self,
        op: OperationKind,
        hw: HardwareTier,
        quality: AssetQualityTier,
    ) -> Ogc;
}

/// Canonical fee formula helper. Pure function — no I/O, no allocation. Useful
/// for runtime + tests + off-chain estimation by clients.
///
/// Returns `base × (hw_mult / 100) × ((100 + surcharge) / 100)` in base units.
///
/// # Examples
///
/// ```
/// use origin_chain_types::{Ogc, HardwareTier, AssetQualityTier};
/// use origin_chain_types::fees::compute_fee;
///
/// // 1 OGC base, Desktop, Standard quality -> exactly 1 OGC.
/// let fee = compute_fee(Ogc::from_whole(1), HardwareTier::Desktop, AssetQualityTier::Standard);
/// assert_eq!(fee.as_base_units(), Ogc::ONE);
///
/// // 1 OGC base, EmbeddedArm, Standard -> 0.1 OGC (anti-clasista).
/// let fee = compute_fee(Ogc::from_whole(1), HardwareTier::EmbeddedArm, AssetQualityTier::Standard);
/// assert_eq!(fee.as_base_units(), Ogc::ONE / 10);
/// ```
#[inline]
pub fn compute_fee(base: Ogc, hw: HardwareTier, quality: AssetQualityTier) -> Ogc {
    let base_units = base.as_base_units();
    let hw_x100 = hw.base_multiplier_x100() as u128;
    let surcharge_x100 = quality.surcharge_x100(hw) as u128;
    // After hw multiplier:
    let after_hw = base_units.saturating_mul(hw_x100) / 100;
    // After Hero surcharge (additive ON TOP of base, per CHN-8 "+0.5×"):
    let after_quality = after_hw.saturating_add(after_hw.saturating_mul(surcharge_x100) / 100);
    Ogc::from_base_units(after_quality)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn desktop_standard_is_base_fee() {
        let fee = compute_fee(
            Ogc::from_whole(10),
            HardwareTier::Desktop,
            AssetQualityTier::Standard,
        );
        assert_eq!(fee.as_base_units(), Ogc::from_whole(10).as_base_units());
    }

    #[test]
    fn embedded_arm_pays_one_tenth_anti_clasista() {
        let fee = compute_fee(
            Ogc::from_whole(10),
            HardwareTier::EmbeddedArm,
            AssetQualityTier::Standard,
        );
        // 10 OGC × 0.1 = 1 OGC
        assert_eq!(fee.as_base_units(), Ogc::from_whole(1).as_base_units());
    }

    #[test]
    fn embedded_ai_pays_same_floor_as_embedded_arm_inmutable_16() {
        // El estudiante en Jetson (EmbeddedAI) paga el MISMO piso 0.1× que en
        // Pi 5 (EmbeddedArm): mismo base_multiplier (10) + Hero gated (0). #16.
        let ai = compute_fee(
            Ogc::from_whole(10),
            HardwareTier::EmbeddedAI,
            AssetQualityTier::Standard,
        );
        let arm = compute_fee(
            Ogc::from_whole(10),
            HardwareTier::EmbeddedArm,
            AssetQualityTier::Standard,
        );
        assert_eq!(ai.as_base_units(), arm.as_base_units());
        assert_eq!(ai.as_base_units(), Ogc::from_whole(1).as_base_units());
    }

    #[test]
    fn portable_pays_three_tenths() {
        let fee = compute_fee(
            Ogc::from_whole(10),
            HardwareTier::Portable,
            AssetQualityTier::Standard,
        );
        // 10 × 0.3 = 3 OGC
        assert_eq!(fee.as_base_units(), Ogc::from_whole(3).as_base_units());
    }

    #[test]
    fn ultra_pays_seven_tenths_discount() {
        let fee = compute_fee(
            Ogc::from_whole(10),
            HardwareTier::Ultra,
            AssetQualityTier::Standard,
        );
        // 10 × 0.7 = 7 OGC
        assert_eq!(fee.as_base_units(), Ogc::from_whole(7).as_base_units());
    }

    #[test]
    fn desktop_hero_pays_one_point_five_times_base() {
        let fee = compute_fee(
            Ogc::from_whole(10),
            HardwareTier::Desktop,
            AssetQualityTier::Hero,
        );
        // 10 × 1.0 × (1 + 0.5) = 15 OGC
        assert_eq!(fee.as_base_units(), Ogc::from_whole(15).as_base_units());
    }

    #[test]
    fn ultra_hero_pays_zero_point_seven_times_one_point_three() {
        let fee = compute_fee(
            Ogc::from_whole(100),
            HardwareTier::Ultra,
            AssetQualityTier::Hero,
        );
        // 100 × 0.7 × 1.3 = 91 OGC
        assert_eq!(fee.as_base_units(), Ogc::from_whole(91).as_base_units());
    }

    #[test]
    fn zero_base_always_zero_fee() {
        let fee = compute_fee(Ogc::ZERO, HardwareTier::Ultra, AssetQualityTier::Hero);
        assert_eq!(fee, Ogc::ZERO);
    }

    #[test]
    fn ultra_cheaper_than_desktop_canonical() {
        // Ultra discount means Ultra users pay LESS than Desktop for same asset.
        let desktop = compute_fee(
            Ogc::from_whole(100),
            HardwareTier::Desktop,
            AssetQualityTier::Standard,
        );
        let ultra = compute_fee(
            Ogc::from_whole(100),
            HardwareTier::Ultra,
            AssetQualityTier::Standard,
        );
        assert!(ultra < desktop);
    }
}
