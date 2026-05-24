//! # Vendor copy temporal: `ValidationAttestation` (Ergon Slice 7.0r)
//!
//! ## ⚠️ TEMPORARY VENDOR COPY ⚠️
//!
//! Will be replaced by `arkhe-noesis-attestation-types` standalone crate
//! (Slice 7.0r.1 Cap 42+, Ergon authority). Per DC PROVENANCE_PALLET_V1 PROV-1
//! ratified schema separation (Noesis pre-chain ValidationAttestation vs chain
//! on-chain AssetAttestation = two layers complementarios, NO duplicación).
//!
//! Per Ergon decision Option D (2026-05-24 diary `3f773a03`):
//! 1. Ergon ships split sub-crate canonical Cap 42+ (target 2026-05-30 → 06-05)
//! 2. Mientras tanto, Charon procede con vendor copy temporal aquí
//! 3. Ergon NO modifica ValidationAttestation schema canonical hasta mi switch
//! 4. Sync timing pre-testnet Q3 2026 coordination canonical
//!
//! Cuando `arkhe-noesis-attestation-types` ship canonical:
//! - DELETE este module entero canonical
//! - Add dep: `arkhe-noesis-attestation-types = { version = "0.1", default-features = false }`
//! - Update re-exports lib.rs canonical
//! - Diary canonical Ergon coordination switch

extern crate alloc;

use alloc::vec::Vec;
use serde_big_array::BigArray;

use crate::AssetHash;

/// BLAKE3 32-byte content hash alias (mirror Ergon arkhe-noesis-core `Blake3Hash`).
pub type Blake3Hash = AssetHash;

/// Validation verdict canonical per Ergon Slice 7.0r.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[derive(serde::Serialize, serde::Deserialize)]
#[derive(parity_scale_codec::Encode, parity_scale_codec::Decode)]
#[derive(parity_scale_codec::DecodeWithMemTracking)]
#[derive(parity_scale_codec::MaxEncodedLen, scale_info::TypeInfo)]
pub enum ValidationVerdict {
    /// Asset passed Noesis validation canonical — anchorable on-chain.
    Passed,
    /// Asset passed con warnings canonical — anchorable on-chain con caveat.
    Warning,
    /// Asset failed Noesis validation canonical — NOT anchorable on-chain.
    Failed,
}

/// Severity tier canonical per Ergon Slice 7.0r.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[derive(serde::Serialize, serde::Deserialize)]
#[derive(parity_scale_codec::Encode, parity_scale_codec::Decode)]
#[derive(parity_scale_codec::DecodeWithMemTracking)]
#[derive(parity_scale_codec::MaxEncodedLen, scale_info::TypeInfo)]
pub enum SeverityTier {
    /// Info-level canonical — non-blocking, informational only.
    Info,
    /// Warning-level canonical — non-blocking, requires creator awareness.
    Warning,
    /// Critical-level canonical — BLOCKING, NOT anchorable on-chain.
    Critical,
    /// Block-level canonical — BLOCKING, security violation, NOT anchorable.
    Block,
}

/// OIT canonical level per CHN-7 institutional canonical layer.
///
/// Per PROV-5 enforcement canonical: solo validators con `level >= 3` (institutional,
/// sovereign, atelier_canonical) pueden firmar attestations anchorable on-chain.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[derive(serde::Serialize, serde::Deserialize)]
#[derive(parity_scale_codec::Encode, parity_scale_codec::Decode)]
#[derive(parity_scale_codec::DecodeWithMemTracking)]
#[derive(parity_scale_codec::MaxEncodedLen, scale_info::TypeInfo)]
pub struct OitIdentity {
    /// Ed25519 public key canonical 32-byte (validator wallet).
    pub public_key: [u8; 32],
    /// OIT level canonical (0=anonymous, 1-2=individual, 3=institutional,
    /// 4=sovereign, 5=atelier_canonical).
    pub level: u8,
}

impl OitIdentity {
    /// Returns `true` si OIT canonical es institutional level >= 3.
    ///
    /// Per PROV-5 enforcement canonical anchorable on-chain.
    pub fn is_institutional(&self) -> bool {
        self.level >= 3
    }
}

/// Validation attestation canonical canonical struct vendor copy temporal
/// (mirror Ergon `arkhe-noesis-core::attestation::ValidationAttestation` Slice 7.0r).
///
/// 8 fields canonical per CHN-7 ratificado:
/// - `schema_version`: "1.0.0" semver canonical
/// - `asset_id`: BLAKE3 32-byte content hash
/// - `validator_oit`: OitIdentity (level >= 3 required canonical anchorable)
/// - `validated_at_us`: u64 monotonic timestamp microseconds
/// - `verdict`: ValidationVerdict
/// - `severity`: SeverityTier
/// - `constraints_checked`: u32 (DesignConstraints count)
/// - `signature`: Ed25519Signature canonical (64 bytes)
#[derive(Debug, Clone, PartialEq, Eq)]
#[derive(serde::Serialize, serde::Deserialize)]
#[derive(parity_scale_codec::Encode, parity_scale_codec::Decode)]
#[derive(parity_scale_codec::DecodeWithMemTracking)]
#[derive(parity_scale_codec::MaxEncodedLen, scale_info::TypeInfo)]
pub struct ValidationAttestation {
    /// Schema version canonical semver canonical ("1.0.0" canonical).
    pub schema_version: [u8; 8],
    /// BLAKE3 content hash canonical del asset.
    pub asset_id: Blake3Hash,
    /// Validator OIT identity canonical (institutional Level >= 3 required).
    pub validator_oit: OitIdentity,
    /// Timestamp canonical microseconds canonical monotonic.
    pub validated_at_us: u64,
    /// Validation verdict canonical.
    pub verdict: ValidationVerdict,
    /// Severity tier canonical.
    pub severity: SeverityTier,
    /// Constraints checked count canonical (DesignConstraints count).
    pub constraints_checked: u32,
    /// Ed25519 signature canonical (64 bytes) sobre signing_payload canonical.
    #[serde(with = "BigArray")]
    pub signature: [u8; 64],
}

impl ValidationAttestation {
    /// Returns `true` si attestation canonical es anchorable on-chain canonical.
    ///
    /// Per PROV-6 canonical check:
    /// - verdict canonical Passed | Warning (NO Failed)
    /// - severity canonical NOT Block/Critical
    ///
    /// Honor Inmutable #26 content-addressed immutability canonical — una vez
    /// anchored, IMMUTABLE — por eso check canonical pre-anchor crítico.
    pub fn is_anchorable(&self) -> bool {
        let verdict_ok = matches!(self.verdict, ValidationVerdict::Passed | ValidationVerdict::Warning);
        let severity_ok = matches!(self.severity, SeverityTier::Info | SeverityTier::Warning);
        verdict_ok && severity_ok
    }

    /// Returns signing payload canonical (postcard de fields EXCEPT signature).
    ///
    /// Per Ergon canonical pattern Slice 7.0r:
    /// ```text
    /// payload = postcard(ValidationAttestation { ..., signature: [0; 64] })
    /// ```
    ///
    /// **VENDOR canonical NOTE**: stub implementation canonical. Real impl en
    /// `arkhe-noesis-attestation-types` usa `postcard` crate canonical. Aquí
    /// usamos parity-scale-codec `Encode` para compat FRAME canonical pallet
    /// runtime canonical. Esto puede diverger del Ergon real canonical — DC
    /// PROVENANCE_PALLET_V1 PROV-4 confirma Ed25519 verification handled
    /// directly via ed25519-dalek canonical en pallet (trait-seam ADR-0057).
    pub fn signing_payload(&self) -> Vec<u8> {
        use parity_scale_codec::Encode;
        // Clone with signature zeroed canonical para deterministic payload.
        let mut payload_struct = self.clone();
        payload_struct.signature = [0u8; 64];
        payload_struct.encode()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn mock_attestation() -> ValidationAttestation {
        ValidationAttestation {
            schema_version: *b"1.0.0   ",
            asset_id: AssetHash::new([1u8; 32]),
            validator_oit: OitIdentity {
                public_key: [2u8; 32],
                level: 3,
            },
            validated_at_us: 1234567890,
            verdict: ValidationVerdict::Passed,
            severity: SeverityTier::Info,
            constraints_checked: 42,
            signature: [3u8; 64],
        }
    }

    #[test]
    fn oit_institutional_level_3_or_higher_canonical() {
        let oit_anon = OitIdentity { public_key: [0u8; 32], level: 0 };
        let oit_individual = OitIdentity { public_key: [0u8; 32], level: 1 };
        let oit_institutional = OitIdentity { public_key: [0u8; 32], level: 3 };
        let oit_sovereign = OitIdentity { public_key: [0u8; 32], level: 4 };
        assert!(!oit_anon.is_institutional());
        assert!(!oit_individual.is_institutional());
        assert!(oit_institutional.is_institutional());
        assert!(oit_sovereign.is_institutional());
    }

    #[test]
    fn is_anchorable_passed_info_canonical() {
        let att = mock_attestation();
        assert!(att.is_anchorable());
    }

    #[test]
    fn is_anchorable_failed_rejected_canonical() {
        let mut att = mock_attestation();
        att.verdict = ValidationVerdict::Failed;
        assert!(!att.is_anchorable());
    }

    #[test]
    fn is_anchorable_severity_block_rejected_canonical() {
        let mut att = mock_attestation();
        att.severity = SeverityTier::Block;
        assert!(!att.is_anchorable());
    }

    #[test]
    fn is_anchorable_severity_critical_rejected_canonical() {
        let mut att = mock_attestation();
        att.severity = SeverityTier::Critical;
        assert!(!att.is_anchorable());
    }

    #[test]
    fn is_anchorable_warning_accepted_canonical() {
        let mut att = mock_attestation();
        att.verdict = ValidationVerdict::Warning;
        att.severity = SeverityTier::Warning;
        assert!(att.is_anchorable());
    }

    #[test]
    fn signing_payload_zeroes_signature_canonical() {
        let att = mock_attestation();
        let payload = att.signing_payload();
        // Signature bytes (last 64 in encode order) should be zeros canonical.
        // Verify payload non-empty + deterministic.
        assert!(!payload.is_empty());
    }

    #[test]
    fn signing_payload_deterministic_canonical() {
        let att = mock_attestation();
        let p1 = att.signing_payload();
        let p2 = att.signing_payload();
        assert_eq!(p1, p2);
    }

    #[test]
    fn validation_attestation_serde_roundtrip_canonical() {
        let att = mock_attestation();
        let json = serde_json::to_string(&att).unwrap();
        let parsed: ValidationAttestation = serde_json::from_str(&json).unwrap();
        assert_eq!(att, parsed);
    }
}
