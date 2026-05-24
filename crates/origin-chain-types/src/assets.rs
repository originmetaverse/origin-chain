//! Asset hashes — BLAKE3 content addressing per Inmutable #26.
//!
//! Every Origin asset (template-generated, AGI co-authored, soul.toml-signed) is
//! content-addressed by a 32-byte BLAKE3 hash. Once minted, the hash is immutable;
//! see [`crate::ProvenanceLedger`].

/// Canonical asset hash — BLAKE3 32-byte digest.
///
/// Computed off-chain by Trinity (Phanes), Codex (.odoc), or Ethos (Sussi
/// credential) and submitted to the chain for attestation. The chain stores only
/// the hash + signature, never the bytes themselves.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, serde::Serialize, serde::Deserialize,
)]
#[derive(parity_scale_codec::Encode, parity_scale_codec::Decode)]
#[derive(parity_scale_codec::DecodeWithMemTracking)]
#[derive(parity_scale_codec::MaxEncodedLen, scale_info::TypeInfo)]
pub struct AssetHash(pub [u8; 32]);

impl AssetHash {
    /// Zero hash — sentinel; never a valid asset.
    pub const ZERO: AssetHash = AssetHash([0u8; 32]);

    /// Construct from raw 32-byte digest.
    #[inline]
    pub const fn new(bytes: [u8; 32]) -> Self {
        AssetHash(bytes)
    }

    /// Read as raw byte slice.
    #[inline]
    pub const fn as_bytes(&self) -> &[u8; 32] {
        &self.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn asset_hash_size_32_bytes_blake3_canonical() {
        assert_eq!(core::mem::size_of::<AssetHash>(), 32);
    }

    #[test]
    fn asset_hash_zero_sentinel() {
        assert_eq!(AssetHash::ZERO.as_bytes(), &[0u8; 32]);
    }
}
