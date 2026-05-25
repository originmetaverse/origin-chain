//! Hardware + asset quality tiers — Mathi-canonical mirror.
//!
//! [`HardwareTier`] is a mirror of `arkhe-core::HardwareTier` (Mathi sovereign,
//! per ADR-0057 trait-seam discipline). This crate does NOT redefine the ladder;
//! it re-publishes the canonical enum so chain code can consume tier metadata
//! without taking a dependency on `arkhe-core` (which itself pulls in render +
//! AOI deps).
//!
//! Whenever Mathi publishes a new tier in `arkhe-core`, this enum MUST be updated
//! in lockstep (regression test in `origin-coin-tokenomics` will fail until then).

/// Canonical hardware tier ladder — Mathi sovereign (mirror).
///
/// Per Inmutable #16, fees scale inversely with tier so global access is preserved:
/// a Pi 5 user in Sub-Saharan Africa pays 0.1x what a Vision Pro user pays for the
/// same operation.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, serde::Serialize, serde::Deserialize,
)]
#[derive(parity_scale_codec::Encode, parity_scale_codec::Decode)]
#[derive(parity_scale_codec::DecodeWithMemTracking)]
#[derive(parity_scale_codec::MaxEncodedLen, scale_info::TypeInfo)]
pub enum HardwareTier {
    /// Raspberry Pi 5, mobile phones, low-end ARM — multiplier 0.1×. Hero gated out.
    EmbeddedArm,
    /// Laptops, mid-tier tablets — multiplier 0.3×. Hero gated out.
    Portable,
    /// Desktops, workstations — multiplier 1.0× (base). Hero +0.5×.
    Desktop,
    /// Vision Pro, high-end workstations — multiplier 0.7× (discount). Hero +0.3×.
    Ultra,
}

impl HardwareTier {
    /// Base fee multiplier scaled by 100 (avoids float).
    /// `EmbeddedArm` = 10 means 0.10× the base fee, `Desktop` = 100 means 1.00×.
    #[inline]
    pub const fn base_multiplier_x100(self) -> u32 {
        match self {
            HardwareTier::EmbeddedArm => 10,
            HardwareTier::Portable => 30,
            HardwareTier::Desktop => 100,
            HardwareTier::Ultra => 70,
        }
    }

    /// True if this tier can transact `AssetQualityTier::Hero` assets. EmbeddedArm
    /// and Portable are gated out (Hero requires more VRAM than these tiers ship).
    #[inline]
    pub const fn supports_hero(self) -> bool {
        matches!(self, HardwareTier::Desktop | HardwareTier::Ultra)
    }
}

/// Asset quality tier — Phanes + Mathi joint canonical (TLB Tier-LOD-Budget V1).
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, serde::Serialize, serde::Deserialize,
)]
#[derive(parity_scale_codec::Encode, parity_scale_codec::Decode)]
#[derive(parity_scale_codec::DecodeWithMemTracking)]
#[derive(parity_scale_codec::MaxEncodedLen, scale_info::TypeInfo)]
pub enum AssetQualityTier {
    /// Standard quality — available to all hardware tiers. No surcharge.
    Standard,
    /// Hero quality — high-fidelity, gated to Desktop + Ultra. Charges surcharge.
    Hero,
}

impl AssetQualityTier {
    /// Surcharge scaled by 100 added to the base fee for this tier on a given
    /// hardware tier. Returns `0` for Standard or for tiers that gate out Hero.
    #[inline]
    pub const fn surcharge_x100(self, hw: HardwareTier) -> u32 {
        match (self, hw) {
            (AssetQualityTier::Standard, _) => 0,
            (AssetQualityTier::Hero, HardwareTier::Desktop) => 50,
            (AssetQualityTier::Hero, HardwareTier::Ultra) => 30,
            // Hero gated out for EmbeddedArm + Portable — surcharge 0 because the
            // operation should be rejected upstream by the runtime, not charged.
            (AssetQualityTier::Hero, HardwareTier::EmbeddedArm) => 0,
            (AssetQualityTier::Hero, HardwareTier::Portable) => 0,
        }
    }
}

/// Canonical subscription tier — Mathi sovereign (mirror per ADR-0057).
///
/// Per OCAFB-4 entitlement matrix + Inmutables #37 (Free perpetua baseline) +
/// #18 (EEG Ultra-only). Used by `pallet-origin-fees` (Charon Phase 2.4) via
/// `OitFeeSchedule` trait.
///
/// **Mirror canonical**: source-of-truth is `arkhe-amis-core::SubscriptionTier`
/// (Mathi authority Level A). Esta crate re-publica para chain consumption
/// canonical sin dep transitive a arkhe-amis-core.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, serde::Serialize, serde::Deserialize,
)]
#[derive(parity_scale_codec::Encode, parity_scale_codec::Decode)]
#[derive(parity_scale_codec::DecodeWithMemTracking)]
#[derive(parity_scale_codec::MaxEncodedLen, scale_info::TypeInfo)]
pub enum SubscriptionTier {
    /// Free tier perpetua (Inmutable #37). Read ALL + basic Write + basic Transfer
    /// (≤10 OGC/day). Compute blocked — upgrade required.
    Free,
    /// Pro tier — premium subscriber. ALL actions unlocked except EEG Compute
    /// (Inmutable #18 Ultra-only). 1.5× fee multiplier base.
    Pro,
    /// Ultra tier — top premium. ALL actions including EEG Compute (Inmutable #18).
    /// 2.0× fee multiplier base.
    Ultra,
}

impl SubscriptionTier {
    /// Multiplicador fee basis points per OCAFB-5 formula (10000 = 100% base).
    /// Free baseline 10000 (Inmutable #37), Pro premium 15000, Ultra premium 20000.
    #[inline]
    pub const fn multiplier_basis_points(self) -> u64 {
        match self {
            SubscriptionTier::Free => 10000,
            SubscriptionTier::Pro => 15000,
            SubscriptionTier::Ultra => 20000,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn multipliers_match_chn_8_canonical() {
        assert_eq!(HardwareTier::EmbeddedArm.base_multiplier_x100(), 10);
        assert_eq!(HardwareTier::Portable.base_multiplier_x100(), 30);
        assert_eq!(HardwareTier::Desktop.base_multiplier_x100(), 100);
        assert_eq!(HardwareTier::Ultra.base_multiplier_x100(), 70);
    }

    #[test]
    fn hero_gating_canonical() {
        assert!(!HardwareTier::EmbeddedArm.supports_hero());
        assert!(!HardwareTier::Portable.supports_hero());
        assert!(HardwareTier::Desktop.supports_hero());
        assert!(HardwareTier::Ultra.supports_hero());
    }

    #[test]
    fn hero_surcharge_canonical_chn_8() {
        assert_eq!(
            AssetQualityTier::Hero.surcharge_x100(HardwareTier::Desktop),
            50
        );
        assert_eq!(
            AssetQualityTier::Hero.surcharge_x100(HardwareTier::Ultra),
            30
        );
    }

    #[test]
    fn standard_surcharge_always_zero() {
        for hw in [
            HardwareTier::EmbeddedArm,
            HardwareTier::Portable,
            HardwareTier::Desktop,
            HardwareTier::Ultra,
        ] {
            assert_eq!(AssetQualityTier::Standard.surcharge_x100(hw), 0);
        }
    }

    #[test]
    fn hero_surcharge_zero_for_gated_tiers() {
        // Hero on EmbeddedArm/Portable returns 0 because rejection is upstream.
        assert_eq!(
            AssetQualityTier::Hero.surcharge_x100(HardwareTier::EmbeddedArm),
            0
        );
        assert_eq!(
            AssetQualityTier::Hero.surcharge_x100(HardwareTier::Portable),
            0
        );
    }

    #[test]
    fn subscription_tier_multipliers_canonical_ocafb_5() {
        assert_eq!(SubscriptionTier::Free.multiplier_basis_points(), 10000);
        assert_eq!(SubscriptionTier::Pro.multiplier_basis_points(), 15000);
        assert_eq!(SubscriptionTier::Ultra.multiplier_basis_points(), 20000);
    }

    #[test]
    fn subscription_tier_ordering_canonical() {
        // Free < Pro < Ultra (canonical ascending order matches paid level)
        assert!(SubscriptionTier::Free < SubscriptionTier::Pro);
        assert!(SubscriptionTier::Pro < SubscriptionTier::Ultra);
    }
}
