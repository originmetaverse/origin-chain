//! Account identifiers + signatures — Ed25519 canonical per CHN-7.
//!
//! Per Inmutable #37, wallet creation is FREE and MANDATORY for all originners.
//! Per Inmutable #41, AGI agents are first-class citizens — `is_agent` extension
//! lives in `pallet_agent_identity` (Phase 2.7), surfaced via `ProvenanceLedger`.

/// Canonical wallet identifier — Ed25519 public key (32 bytes).
///
/// Pseudonymous by design (CHN-7). KYB only required for institutional OIT Nivel 3
/// signers; consumer wallets remain unlinked. No biometric data on-chain.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, serde::Serialize, serde::Deserialize,
)]
#[derive(parity_scale_codec::Encode, parity_scale_codec::Decode)]
#[derive(parity_scale_codec::DecodeWithMemTracking)]
#[derive(parity_scale_codec::MaxEncodedLen, scale_info::TypeInfo)]
pub struct AccountId(pub [u8; 32]);

impl AccountId {
    /// Zero account — system / null sentinel. NOT a valid wallet.
    pub const ZERO: AccountId = AccountId([0u8; 32]);

    /// Construct from raw 32-byte public key.
    #[inline]
    pub const fn new(bytes: [u8; 32]) -> Self {
        AccountId(bytes)
    }

    /// Read as raw byte slice.
    #[inline]
    pub const fn as_bytes(&self) -> &[u8; 32] {
        &self.0
    }
}

use serde_big_array::BigArray;

/// Canonical signature — Ed25519, 64 bytes.
#[derive(Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[derive(parity_scale_codec::Encode, parity_scale_codec::Decode)]
#[derive(parity_scale_codec::DecodeWithMemTracking)]
#[derive(parity_scale_codec::MaxEncodedLen, scale_info::TypeInfo)]
pub struct Signature(#[serde(with = "BigArray")] pub [u8; 64]);

impl core::fmt::Debug for Signature {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        // Only first 8 bytes shown to avoid log noise.
        write!(f, "Signature(0x")?;
        for byte in &self.0[..8] {
            write!(f, "{:02x}", byte)?;
        }
        write!(f, "...)")
    }
}

impl Signature {
    /// Construct from raw 64-byte signature.
    #[inline]
    pub const fn new(bytes: [u8; 64]) -> Self {
        Signature(bytes)
    }

    /// Read as raw byte slice.
    #[inline]
    pub const fn as_bytes(&self) -> &[u8; 64] {
        &self.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn account_id_zero_canonical() {
        assert_eq!(AccountId::ZERO.as_bytes(), &[0u8; 32]);
    }

    #[test]
    fn signature_debug_truncates() {
        let sig = Signature::new([0xAB; 64]);
        let debug = format!("{:?}", sig);
        assert!(debug.starts_with("Signature(0xabababababababab..."));
    }

    #[test]
    fn account_id_size_canonical_32_bytes() {
        assert_eq!(core::mem::size_of::<AccountId>(), 32);
    }

    #[test]
    fn signature_size_canonical_64_bytes() {
        assert_eq!(core::mem::size_of::<Signature>(), 64);
    }
}
