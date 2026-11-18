#![no_std]
#![forbid(unsafe_code)]

use curve25519_dalek::edwards::CompressedEdwardsY;

pub const DID_CONTEXT: &str = "origin/identity/v1";

/// Identificador de nacimiento compartido con AgentIdentity y OCF.
pub fn derive_birth_did(birth_key: &[u8; 32]) -> [u8; 32] {
    blake3::derive_key(DID_CONTEXT, birth_key)
}

/// Mismo criterio que AgentIdentity en origin-oit/bytes/v1.
pub fn is_strong_ed25519_key(key: &[u8; 32]) -> bool {
    let Some(point) = CompressedEdwardsY(*key).decompress() else {
        return false;
    };
    point.compress().to_bytes() == *key && !point.is_small_order()
}

/// AccountId32 puede contener sr25519 y no tiene que decodificar como Ed25519.
pub fn is_small_order_account_id(account_id: &[u8; 32]) -> bool {
    CompressedEdwardsY(*account_id)
        .decompress()
        .is_some_and(|point| point.is_small_order())
}
