//! Cross-pillar `ChainAction` canonical enum — OCAFB-2 source-of-truth.
//!
//! Per joint DC `origin_chain_amis_fee_bridge_v1` (`drawer_wing_palace_design_contracts_f024b8611caab85cc8a5ed5a`)
//! OCAFB-2 sub-decision: `origin-chain-types::actions::ChainAction` es upstream
//! source-of-truth canonical post-OCAFB ratify. Mathi `arkhe-amis-server/src/fee_schedule.rs`
//! mantiene local mirror temporal hasta swap canonical post-ratify (pattern
//! análogo DCM-4 `default_material()` Marihan + `HardwareTier` mirror Phanes
//! `arkhe-asset::manifest_validator`).
//!
//! 7 variants canonical {Read, Write, Compute, Transfer, DeployContract,
//! CallContract, UploadContractCode} con ordinals 0..=6 stable wire format —
//! adding variants future appende al final preservando ordinals existentes
//! (semver respect canonical).
//!
//! **Phase 3 SBS-5 ratified extension (2026-05-27, Slice 3.1 Ship 1 v0.0.37)**:
//! variants 4/5/6 añadidas para `pallet-revive` smart contract operations
//! (PolkaVM RISC-V + ink! v6 + Solidity). Permiten fee differentiation futura
//! por Mathi `OitFeeSchedule` post-OCAFB ratify — `DeployContract` gas-heavy
//! (storage deposit + bytecode upload), `CallContract` execution-metered,
//! `UploadContractCode` storage-only (sin instantiate).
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
    /// Deploy smart contract via `pallet-revive::instantiate` (Phase 3 SBS-5).
    /// Carga code hash + storage deposit + instantiate constructor. Fee
    /// modulado por storage deposit (DepositPerByte + DepositPerItem) + gas
    /// metering PolkaVM execution.
    DeployContract,
    /// Invoke smart contract method via `pallet-revive::call` (Phase 3 SBS-5).
    /// Fee gas-metered en PolkaVM execution + storage write deposits si la
    /// llamada muta state. Read-only views también incurren minimal gas fee.
    CallContract,
    /// Upload PolkaVM bytecode WITHOUT instantiate via `pallet-revive::upload_code`
    /// (Phase 3 SBS-5). Solo deposita code en storage por su size + lockup
    /// deposit canonical. Permite separar code authorship de instantiation
    /// (e.g. template publishing pattern por Sussi Ethos credentials Slice 3.4).
    UploadContractCode,
}

impl ChainAction {
    /// Nombre lowercase para wire format + logs + telemetría.
    pub const fn name(self) -> &'static str {
        match self {
            ChainAction::Read => "read",
            ChainAction::Write => "write",
            ChainAction::Compute => "compute",
            ChainAction::Transfer => "transfer",
            ChainAction::DeployContract => "deploy_contract",
            ChainAction::CallContract => "call_contract",
            ChainAction::UploadContractCode => "upload_contract_code",
        }
    }

    /// Ordinal canonical para wire format `u8` (cross-crate sin requerir serde).
    /// `0=Read 1=Write 2=Compute 3=Transfer 4=DeployContract 5=CallContract
    /// 6=UploadContractCode`. Stable order — adding variants future appende al
    /// final preservando ordinals existentes (semver respect).
    pub const fn ordinal(self) -> u8 {
        match self {
            ChainAction::Read => 0,
            ChainAction::Write => 1,
            ChainAction::Compute => 2,
            ChainAction::Transfer => 3,
            ChainAction::DeployContract => 4,
            ChainAction::CallContract => 5,
            ChainAction::UploadContractCode => 6,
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
            4 => Some(ChainAction::DeployContract),
            5 => Some(ChainAction::CallContract),
            6 => Some(ChainAction::UploadContractCode),
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// All 7 canonical variants para iteración exhaustiva en tests.
    const ALL_VARIANTS: [ChainAction; 7] = [
        ChainAction::Read,
        ChainAction::Write,
        ChainAction::Compute,
        ChainAction::Transfer,
        ChainAction::DeployContract,
        ChainAction::CallContract,
        ChainAction::UploadContractCode,
    ];

    #[test]
    fn chain_action_name_lowercase_canonical() {
        assert_eq!(ChainAction::Read.name(), "read");
        assert_eq!(ChainAction::Write.name(), "write");
        assert_eq!(ChainAction::Compute.name(), "compute");
        assert_eq!(ChainAction::Transfer.name(), "transfer");
        assert_eq!(ChainAction::DeployContract.name(), "deploy_contract");
        assert_eq!(ChainAction::CallContract.name(), "call_contract");
        assert_eq!(
            ChainAction::UploadContractCode.name(),
            "upload_contract_code"
        );
    }

    #[test]
    fn chain_action_ordinal_stable_canonical() {
        // Ordinals 0-3 preservados canonical (OCAFB-2 wire format estable).
        assert_eq!(ChainAction::Read.ordinal(), 0);
        assert_eq!(ChainAction::Write.ordinal(), 1);
        assert_eq!(ChainAction::Compute.ordinal(), 2);
        assert_eq!(ChainAction::Transfer.ordinal(), 3);
        // Phase 3 SBS-5 extension: ordinals 4-6 appended preservando 0-3.
        assert_eq!(ChainAction::DeployContract.ordinal(), 4);
        assert_eq!(ChainAction::CallContract.ordinal(), 5);
        assert_eq!(ChainAction::UploadContractCode.ordinal(), 6);
    }

    #[test]
    fn chain_action_from_ordinal_roundtrip_canonical() {
        for action in ALL_VARIANTS {
            assert_eq!(ChainAction::from_ordinal(action.ordinal()), Some(action));
        }
    }

    #[test]
    fn chain_action_from_ordinal_unknown_returns_none() {
        // Forward-compat: ordinals futuros NO conocidos retornan None safe.
        // Ordinal 7+ NO assigned aún (reserved para variants futuras tipo
        // CrossChainBridge, PrecompileInvoke, etc).
        assert_eq!(ChainAction::from_ordinal(7), None);
        assert_eq!(ChainAction::from_ordinal(100), None);
        assert_eq!(ChainAction::from_ordinal(255), None);
    }

    #[test]
    fn chain_action_serde_snake_case_canonical() {
        let json = serde_json::to_string(&ChainAction::Read).unwrap();
        assert_eq!(json, "\"read\"");
        let parsed: ChainAction = serde_json::from_str("\"compute\"").unwrap();
        assert_eq!(parsed, ChainAction::Compute);
        // Phase 3 SBS-5 variants también serializan snake_case.
        assert_eq!(
            serde_json::to_string(&ChainAction::DeployContract).unwrap(),
            "\"deploy_contract\""
        );
        let parsed_upload: ChainAction =
            serde_json::from_str("\"upload_contract_code\"").unwrap();
        assert_eq!(parsed_upload, ChainAction::UploadContractCode);
    }

    #[test]
    fn chain_action_scale_encode_decode_roundtrip_canonical() {
        for action in ALL_VARIANTS {
            let encoded = action.encode();
            let decoded = ChainAction::decode(&mut &encoded[..]).unwrap();
            assert_eq!(decoded, action);
        }
    }

    #[test]
    fn chain_action_phase_3_variants_distinct_from_legacy() {
        // Phase 3 contract operations NO se solapan con generic Read/Write/Compute.
        // Diseñadas para fee differentiation post-Mathi OitFeeSchedule extensión
        // canonical post-OCAFB ratify Phase 3.x maduración.
        assert_ne!(ChainAction::DeployContract, ChainAction::Write);
        assert_ne!(ChainAction::CallContract, ChainAction::Compute);
        assert_ne!(ChainAction::UploadContractCode, ChainAction::Write);
        // Pero ChainAction::DeployContract es semánticamente "Write con bytecode" —
        // Mathi puede mapear DeployContract → Write fee_for_action() base
        // multiplicado por bytecode size (canonical decision deferred Phase 3.2).
    }
}
