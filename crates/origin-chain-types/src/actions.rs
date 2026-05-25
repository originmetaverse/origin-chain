//! Cross-pillar `ChainAction` canonical enum — OCAFB-2 source-of-truth.
//!
//! Per joint DC `origin_chain_amis_fee_bridge_v1` (`drawer_wing_palace_design_contracts_f024b8611caab85cc8a5ed5a`)
//! OCAFB-2 sub-decision: `origin-chain-types::actions::ChainAction` es upstream
//! source-of-truth canonical post-OCAFB ratify. Mathi `arkhe-amis-server/src/fee_schedule.rs`
//! mantiene local mirror temporal hasta swap canonical post-ratify (pattern
//! análogo DCM-4 `default_material()` Marihan + `HardwareTier` mirror Phanes
//! `arkhe-asset::manifest_validator`).
//!
//! 4 variants canonical {Read, Write, Compute, Transfer} con ordinals 0/1/2/3
//! stable wire format — adding variants future appende al final preservando
//! ordinals existentes (semver respect canonical).
//!
//! Bidirectional conversion canonical wire-compat via `From<u8>` + serde
//! `rename_all="snake_case"` + scale-codec derives canonical.

use parity_scale_codec::{Decode, DecodeWithMemTracking, Encode, MaxEncodedLen};
use scale_info::TypeInfo;

/// Acción cross-pillar 4 variants firme para fee categorization canonical.
///
/// Per OCAFB-2: source-of-truth canonical en esta crate. Mathi `arkhe-amis-server`
/// mantiene local mirror temporal. Post-OCAFB ratify (deadline 2026-06-21), Mathi
/// swap canonical a `use origin_chain_types::actions::ChainAction`.
///
/// **Wire format canonical**:
/// - Ordinal `u8`: `0=Read, 1=Write, 2=Compute, 3=Transfer`
/// - Serde: lowercase snake_case (`"read"`, `"write"`, etc.)
/// - SCALE codec: derive Encode/Decode (FRAME-compat para `pallet-origin-fees`)
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, Hash, Encode, Decode, DecodeWithMemTracking, MaxEncodedLen,
    TypeInfo, serde::Serialize, serde::Deserialize,
)]
#[serde(rename_all = "snake_case")]
pub enum ChainAction {
    /// Lectura state (KG triple lookup, asset preview, attestation read).
    /// Típicamente free/low-fee per Inmutable #37 Free perpetua.
    Read,
    /// Mutación state (asset attestation, governance vote, soul.toml update,
    /// world spawn). Fee modulated por HardwareTier + SubscriptionTier.
    Write,
    /// Compute pesado (AGI inference, validation engine pass, perception
    /// snapshot, EEG sample). EEG-related variant solo Ultra (Inmutable #18).
    Compute,
    /// Transfer OGC token (peer-to-peer, fee redirect, governance staking).
    /// Free user limitado a basic ≤10 OGC/day per OCAFB-4 entitlement.
    Transfer,
}

impl ChainAction {
    /// Nombre lowercase para wire format + logs + telemetría.
    pub const fn name(self) -> &'static str {
        match self {
            ChainAction::Read => "read",
            ChainAction::Write => "write",
            ChainAction::Compute => "compute",
            ChainAction::Transfer => "transfer",
        }
    }

    /// Ordinal canonical para wire format `u8` (cross-crate sin requerir serde).
    /// `0=Read 1=Write 2=Compute 3=Transfer`. Stable order — adding variants
    /// future appende al final preservando ordinals existentes (semver respect).
    pub const fn ordinal(self) -> u8 {
        match self {
            ChainAction::Read => 0,
            ChainAction::Write => 1,
            ChainAction::Compute => 2,
            ChainAction::Transfer => 3,
        }
    }

    /// Parse ordinal canonical → `ChainAction`. Returns `None` para ordinals
    /// futuros NO conocidos (forward-compat safe degradation).
    pub const fn from_ordinal(ordinal: u8) -> Option<ChainAction> {
        match ordinal {
            0 => Some(ChainAction::Read),
            1 => Some(ChainAction::Write),
            2 => Some(ChainAction::Compute),
            3 => Some(ChainAction::Transfer),
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn chain_action_name_lowercase_canonical() {
        assert_eq!(ChainAction::Read.name(), "read");
        assert_eq!(ChainAction::Write.name(), "write");
        assert_eq!(ChainAction::Compute.name(), "compute");
        assert_eq!(ChainAction::Transfer.name(), "transfer");
    }

    #[test]
    fn chain_action_ordinal_stable_canonical() {
        assert_eq!(ChainAction::Read.ordinal(), 0);
        assert_eq!(ChainAction::Write.ordinal(), 1);
        assert_eq!(ChainAction::Compute.ordinal(), 2);
        assert_eq!(ChainAction::Transfer.ordinal(), 3);
    }

    #[test]
    fn chain_action_from_ordinal_roundtrip_canonical() {
        for action in [
            ChainAction::Read,
            ChainAction::Write,
            ChainAction::Compute,
            ChainAction::Transfer,
        ] {
            assert_eq!(ChainAction::from_ordinal(action.ordinal()), Some(action));
        }
    }

    #[test]
    fn chain_action_from_ordinal_unknown_returns_none() {
        // Forward-compat: ordinals futuros NO conocidos retornan None safe
        assert_eq!(ChainAction::from_ordinal(4), None);
        assert_eq!(ChainAction::from_ordinal(255), None);
    }

    #[test]
    fn chain_action_serde_snake_case_canonical() {
        let json = serde_json::to_string(&ChainAction::Read).unwrap();
        assert_eq!(json, "\"read\"");
        let parsed: ChainAction = serde_json::from_str("\"compute\"").unwrap();
        assert_eq!(parsed, ChainAction::Compute);
    }

    #[test]
    fn chain_action_scale_encode_decode_roundtrip_canonical() {
        for action in [
            ChainAction::Read,
            ChainAction::Write,
            ChainAction::Compute,
            ChainAction::Transfer,
        ] {
            let encoded = action.encode();
            let decoded = ChainAction::decode(&mut &encoded[..]).unwrap();
            assert_eq!(decoded, action);
        }
    }
}
