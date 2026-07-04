//! Hardware + asset quality tiers — Mathi-canonical mirror.
//!
//! [`HardwareTier`] is a mirror of `arkhe-core::HardwareTier` (Mathi sovereign,
//! per ADR-0057 trait-seam discipline). This crate does NOT redefine the ladder;
//! it re-publishes the canonical enum so chain code can consume tier metadata
//! without taking a dependency on `arkhe-core` (which itself pulls in render +
//! AOI deps).
//!
//! Whenever Mathi publishes a new tier in `arkhe-core`, this enum MUST be updated
//! in lockstep. Honesty (audit 2026-07-04): there is NO automated cross-crate
//! guard — by design the chain does not depend on `arkhe-core` (avoids render/AOI
//! deps), so nothing can compile-compare the two ladders. The sync is a MANUAL
//! discipline. The `#[test]`s in this module pin the *current* ladder (rank,
//! ordinal, SCALE discriminants, #16 multipliers), so accidental local edits are
//! caught; drift from a new `arkhe-core` tier is not — keep them in lockstep by hand.

/// Canonical hardware tier ladder — Mathi sovereign (mirror).
///
/// Per Inmutable #16, fees scale inversely with tier so global access is preserved:
/// a Pi 5 user in Sub-Saharan Africa pays 0.1x what a Vision Pro user pays for the
/// same operation.
///
/// **`PartialOrd`/`Ord` se implementan MANUALMENTE** (vía [`HardwareTier::rank`]),
/// NO derivados — espejo byte-fiel de `arkhe-core::HardwareTier`. Con el APPEND de
/// `EmbeddedAI` (discriminante 4), un `Ord` derivado ordenaría por posición de
/// declaración y pondría `EmbeddedAI > Ultra` — semánticamente FALSO (es un tier
/// floor con-IA). El orden de capacidad vive en `rank()`; el discriminante de wire
/// vive en `ordinal()`. Confundirlos = perder el tier-floor (#16).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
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
    /// Jetson Orin Nano class — embedded ARM **con aceleración IA** (Ampere +
    /// Tensor Cores) y memoria UNIFICADA. Floor con-IA que complementa
    /// `EmbeddedArm` (Pi 5): mismo piso de fee (0.1×, Inmutable #16 — el
    /// estudiante en Jetson no paga más que en Pi 5). Hero gated out.
    ///
    /// **APPEND ordinal 4** (serde por-nombre + SCALE wire-safe: ningún ordinal
    /// existente cambia, attestations `runtime_tier: u8` viejas válidas). Su
    /// **capacidad NO es la del discriminante**: ver [`HardwareTier::rank`] (=1,
    /// entre `EmbeddedArm`=0 y `Portable`=2). ADR-0072 / DC `2ba235e1`. Espejo de
    /// `arkhe-core` commit `bbac1b2` (Ergon Fase 1 EmbeddedAI).
    EmbeddedAI,
}

impl PartialOrd for HardwareTier {
    fn partial_cmp(&self, other: &Self) -> Option<core::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for HardwareTier {
    /// Orden por **capacidad** ([`HardwareTier::rank`]), no por discriminante de
    /// declaración. Espejo de `arkhe-core::HardwareTier`.
    fn cmp(&self, other: &Self) -> core::cmp::Ordering {
        self.rank().cmp(&other.rank())
    }
}

impl HardwareTier {
    /// Rango de **capacidad** (desacoplado del discriminante de declaración).
    /// `EmbeddedAI` (Jetson) se inserta entre `EmbeddedArm` y `Portable`: tiene IA
    /// pero su techo de memoria unificada lo limita. Úsese para TODO gating de
    /// capacidad (Hero, presupuestos); NUNCA `ordinal()`. Espejo de `arkhe-core`.
    #[inline]
    pub const fn rank(self) -> u8 {
        match self {
            HardwareTier::EmbeddedArm => 0,
            HardwareTier::EmbeddedAI => 1,
            HardwareTier::Portable => 2,
            HardwareTier::Desktop => 3,
            HardwareTier::Ultra => 4,
        }
    }

    /// Discriminante de declaración (serde por-nombre + SCALE wire-format).
    /// **NO es capacidad** — para gating usar [`HardwareTier::rank`]. `EmbeddedAI`
    /// = 4 por APPEND (wire-safe: ordinales existentes intactos). Coincide con el
    /// índice SCALE del enum (declaración) por construcción. Espejo de `arkhe-core`.
    #[inline]
    pub const fn ordinal(self) -> u8 {
        match self {
            HardwareTier::EmbeddedArm => 0,
            HardwareTier::Portable => 1,
            HardwareTier::Desktop => 2,
            HardwareTier::Ultra => 3,
            HardwareTier::EmbeddedAI => 4,
        }
    }

    /// Inverso de [`HardwareTier::ordinal`] — la **fuente única** de
    /// `u8 ordinal → HardwareTier`. `None` para un ordinal desconocido
    /// (forward-compat con futuros APPEND). Todo consumidor que interprete un
    /// tier `u8` (p.ej. `runtime_tier` de una attestation) DEBE delegar aquí en
    /// vez de duplicar la tabla: una tabla reverse duplicada fue cómo un variant
    /// nuevo (`EmbeddedAI`=4) se mapeaba a `None` y perdía el tier-floor al
    /// deserializar (Inmutable #16). Sellado por `ordinal_round_trips_all_variants`.
    #[inline]
    pub const fn from_ordinal(ordinal: u8) -> Option<HardwareTier> {
        match ordinal {
            0 => Some(HardwareTier::EmbeddedArm),
            1 => Some(HardwareTier::Portable),
            2 => Some(HardwareTier::Desktop),
            3 => Some(HardwareTier::Ultra),
            4 => Some(HardwareTier::EmbeddedAI),
            _ => None,
        }
    }

    /// Base fee multiplier scaled by 100 (avoids float).
    /// `EmbeddedArm` = 10 means 0.10× the base fee, `Desktop` = 100 means 1.00×.
    #[inline]
    pub const fn base_multiplier_x100(self) -> u32 {
        match self {
            HardwareTier::EmbeddedArm => 10,
            // EmbeddedAI (Jetson): piso EmbeddedArm (0.10×) — Inmutable #16: el
            // estudiante en Jetson no paga más que en Pi 5. Ergon `bbac1b2`.
            HardwareTier::EmbeddedAI => 10,
            HardwareTier::Portable => 30,
            HardwareTier::Desktop => 100,
            HardwareTier::Ultra => 70,
        }
    }

    /// True if this tier can transact `AssetQualityTier::Hero` assets. EmbeddedArm,
    /// EmbeddedAI and Portable are gated out (Hero requires more VRAM/unified
    /// memory than these tiers ship). El gating es por **capacidad** ([`rank`]):
    /// `EmbeddedAI` (rank 1) NO pasa Hero aunque su discriminante sea 4 — espejo
    /// de `arkhe-core::HardwareTier::asset_quality_tier` (Hero gated por memoria
    /// unificada, no por GPU).
    ///
    /// [`rank`]: HardwareTier::rank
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
            // Hero gated out for EmbeddedArm + EmbeddedAI + Portable (rank < Desktop)
            // — surcharge 0 because the operation should be rejected upstream by the
            // runtime, not charged.
            (AssetQualityTier::Hero, HardwareTier::EmbeddedArm) => 0,
            (AssetQualityTier::Hero, HardwareTier::EmbeddedAI) => 0,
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
        // EmbeddedAI = piso EmbeddedArm (0.10×, Inmutable #16). Ergon bbac1b2.
        assert_eq!(HardwareTier::EmbeddedAI.base_multiplier_x100(), 10);
        assert_eq!(HardwareTier::Portable.base_multiplier_x100(), 30);
        assert_eq!(HardwareTier::Desktop.base_multiplier_x100(), 100);
        assert_eq!(HardwareTier::Ultra.base_multiplier_x100(), 70);
    }

    #[test]
    fn hero_gating_canonical() {
        assert!(!HardwareTier::EmbeddedArm.supports_hero());
        // EmbeddedAI (rank 1 < Desktop 3) NO pasa Hero, pese a discriminante 4.
        assert!(!HardwareTier::EmbeddedAI.supports_hero());
        assert!(!HardwareTier::Portable.supports_hero());
        assert!(HardwareTier::Desktop.supports_hero());
        assert!(HardwareTier::Ultra.supports_hero());
    }

    #[test]
    fn tier_ordering_by_capability_rank() {
        // Ord MANUAL vía rank() — EmbeddedAI se inserta entre EmbeddedArm y
        // Portable, NUNCA por encima de Ultra (lo que haría el derive(Ord) roto).
        assert!(HardwareTier::EmbeddedArm < HardwareTier::EmbeddedAI);
        assert!(HardwareTier::EmbeddedAI < HardwareTier::Portable);
        assert!(HardwareTier::Portable < HardwareTier::Desktop);
        assert!(HardwareTier::Desktop < HardwareTier::Ultra);
        // El anti-test de la trampa: EmbeddedAI (discriminante 4) NO es > Ultra.
        assert!(HardwareTier::EmbeddedAI < HardwareTier::Ultra);
        // rank explícito.
        assert_eq!(HardwareTier::EmbeddedArm.rank(), 0);
        assert_eq!(HardwareTier::EmbeddedAI.rank(), 1);
        assert_eq!(HardwareTier::Portable.rank(), 2);
        assert_eq!(HardwareTier::Desktop.rank(), 3);
        assert_eq!(HardwareTier::Ultra.rank(), 4);
    }

    #[test]
    fn ordinal_round_trips_all_variants() {
        // SSOT del mapeo u8→tier: from_ordinal(ordinal()) == Some(self) para TODOS
        // los variants. Caza el bug #16: un APPEND que olvide from_ordinal mapearía
        // el tier nuevo a None y perdería el floor al deserializar.
        for t in [
            HardwareTier::EmbeddedArm,
            HardwareTier::Portable,
            HardwareTier::Desktop,
            HardwareTier::Ultra,
            HardwareTier::EmbeddedAI,
        ] {
            assert_eq!(HardwareTier::from_ordinal(t.ordinal()), Some(t));
        }
        // Ordinales existentes intactos (attestations viejas runtime_tier: u8).
        assert_eq!(HardwareTier::EmbeddedArm.ordinal(), 0);
        assert_eq!(HardwareTier::Portable.ordinal(), 1);
        assert_eq!(HardwareTier::Desktop.ordinal(), 2);
        assert_eq!(HardwareTier::Ultra.ordinal(), 3);
        assert_eq!(HardwareTier::EmbeddedAI.ordinal(), 4, "APPEND wire-safe");
        // Forward-compat: ordinal desconocido → None.
        assert_eq!(HardwareTier::from_ordinal(5), None);
        assert_eq!(HardwareTier::from_ordinal(255), None);
    }

    #[test]
    fn embedded_ai_scale_index_matches_ordinal() {
        use parity_scale_codec::{Decode, Encode};
        // SCALE codifica por índice de declaración: EmbeddedAI declarado último =
        // índice 4 = ordinal(). Garantiza que el wire on-chain coincide con el u8.
        for t in [
            HardwareTier::EmbeddedArm,
            HardwareTier::Portable,
            HardwareTier::Desktop,
            HardwareTier::Ultra,
            HardwareTier::EmbeddedAI,
        ] {
            let enc = t.encode();
            assert_eq!(enc.len(), 1, "fieldless enum = 1 byte {t:?}");
            assert_eq!(enc[0], t.ordinal(), "SCALE index debe = ordinal {t:?}");
            let back = HardwareTier::decode(&mut &enc[..]).unwrap();
            assert_eq!(back, t);
        }
    }

    #[test]
    fn embedded_ai_serde_name_stable() {
        // serde por-nombre — wire de payloads guardados estable cross-version.
        let s = serde_json::to_string(&HardwareTier::EmbeddedAI).unwrap();
        assert_eq!(s, "\"EmbeddedAI\"");
        let back: HardwareTier = serde_json::from_str(&s).unwrap();
        assert_eq!(back, HardwareTier::EmbeddedAI);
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
            HardwareTier::EmbeddedAI,
            HardwareTier::Portable,
            HardwareTier::Desktop,
            HardwareTier::Ultra,
        ] {
            assert_eq!(AssetQualityTier::Standard.surcharge_x100(hw), 0);
        }
    }

    #[test]
    fn hero_surcharge_zero_for_gated_tiers() {
        // Hero on EmbeddedArm/EmbeddedAI/Portable returns 0 because rejection is
        // upstream (rank < Desktop).
        assert_eq!(
            AssetQualityTier::Hero.surcharge_x100(HardwareTier::EmbeddedArm),
            0
        );
        assert_eq!(
            AssetQualityTier::Hero.surcharge_x100(HardwareTier::EmbeddedAI),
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
