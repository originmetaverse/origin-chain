#![deny(unsafe_code)]
#![cfg_attr(
    not(all(feature = "cabi", target_arch = "wasm32")),
    forbid(unsafe_code)
)]

use bip39::{Language, Mnemonic};
use ed25519_dalek::{Signature, Signer, SigningKey, VerifyingKey};
use hkdf::Hkdf;
use origin_identity_core::{derive_birth_did, is_small_order_account_id, is_strong_ed25519_key};
use schnorrkel::{ExpansionMode, MiniSecretKey};
use sha2::Sha512;
use unicode_normalization::UnicodeNormalization;
use zeroize::Zeroizing;

mod avatar_authorship;

pub use avatar_authorship::{
    AvatarAuthority, AvatarAuthorshipChallenge, AvatarAuthorshipError, AvatarSigningContext,
};

#[cfg(all(feature = "cabi", target_arch = "wasm32"))]
mod cabi;

#[cfg(all(feature = "wasm", not(feature = "cabi"), target_arch = "wasm32"))]
mod wasm;

const OIT_INFO: &[u8] = b"origin-bang/ed25519/v1";
const HISTORICAL_AUTH_PREFIX: &[u8] = b"origin-bang/auth-challenge/v1\n";

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ImportError {
    InvalidMnemonic,
    InvalidDerivedKey,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct OitPublicKey([u8; 32]);

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct BirthDid([u8; 32]);

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ValueAccountId([u8; 32]);

impl OitPublicKey {
    pub fn from_bytes(bytes: [u8; 32]) -> Option<Self> {
        is_strong_ed25519_key(&bytes).then_some(Self(bytes))
    }

    pub fn as_bytes(&self) -> &[u8; 32] {
        &self.0
    }

    pub fn portal_address(&self) -> String {
        let mut address = String::with_capacity(66);
        address.push_str("0x");
        const HEX: &[u8; 16] = b"0123456789abcdef";
        for byte in self.0 {
            address.push(HEX[(byte >> 4) as usize] as char);
            address.push(HEX[(byte & 15) as usize] as char);
        }
        address
    }

    pub fn verify_historical_auth(&self, challenge: &[u8], signature: &[u8; 64]) -> bool {
        VerifyingKey::from_bytes(&self.0).is_ok_and(|key| {
            key.verify_strict(
                &historical_auth_bytes(challenge),
                &Signature::from_bytes(signature),
            )
            .is_ok()
        })
    }
}

impl BirthDid {
    /// Reconstruye un identificador leído de una fuente de identidad.
    pub fn from_bytes(bytes: [u8; 32]) -> Self {
        Self(bytes)
    }

    pub fn from_birth_key(key: OitPublicKey) -> Self {
        Self(derive_birth_did(key.as_bytes()))
    }

    pub fn as_bytes(&self) -> &[u8; 32] {
        &self.0
    }
}

impl ValueAccountId {
    pub fn as_bytes(&self) -> &[u8; 32] {
        &self.0
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct PublicIdentity {
    pub oit: OitPublicKey,
    pub birth_did: BirthDid,
    pub value_account: ValueAccountId,
}

pub struct ImportedIdentity {
    oit_signing_key: SigningKey,
    public: PublicIdentity,
}

impl ImportedIdentity {
    pub fn public(&self) -> PublicIdentity {
        self.public
    }

    /// Perfil histórico del portal. El llamante concede y consume el reto.
    pub fn sign_historical_auth(&self, challenge: &[u8]) -> [u8; 64] {
        self.oit_signing_key
            .sign(&historical_auth_bytes(challenge))
            .to_bytes()
    }
}

fn historical_auth_bytes(challenge: &[u8]) -> Vec<u8> {
    let mut bytes = Vec::with_capacity(HISTORICAL_AUTH_PREFIX.len() + challenge.len());
    bytes.extend_from_slice(HISTORICAL_AUTH_PREFIX);
    bytes.extend_from_slice(challenge);
    bytes
}

/// La envoltura entrega 256 bits de su CSPRNG local.
pub fn new_mnemonic(entropy: &[u8; 32]) -> Zeroizing<String> {
    let mnemonic = Mnemonic::from_entropy_in(Language::English, entropy)
        .expect("256 bits son una longitud BIP39 fija");
    Zeroizing::new(mnemonic.to_string())
}

/// Deriva ambos perfiles de la misma frase histórica, con passphrase vacía.
pub fn import_mnemonic(phrase: &str) -> Result<ImportedIdentity, ImportError> {
    let mnemonic = historical_mnemonic(phrase)?;
    let seed = Zeroizing::new(mnemonic.to_seed_normalized(""));
    let mut oit_seed = Zeroizing::new([0; 32]);
    Hkdf::<Sha512>::new(Some(b""), seed.as_ref())
        .expand(OIT_INFO, oit_seed.as_mut())
        .expect("32 bytes caben en HKDF-SHA512");

    let oit_signing_key = SigningKey::from_bytes(&oit_seed);
    let oit = OitPublicKey::from_bytes(oit_signing_key.verifying_key().to_bytes())
        .ok_or(ImportError::InvalidDerivedKey)?;

    let (entropy, length) = mnemonic.to_entropy_array();
    let entropy = Zeroizing::new(entropy);
    let value_seed = Zeroizing::new(
        substrate_bip39::seed_from_entropy(&entropy[..length], "")
            .map_err(|_| ImportError::InvalidMnemonic)?,
    );
    let value_key = MiniSecretKey::from_bytes(&value_seed[..32])
        .map_err(|_| ImportError::InvalidDerivedKey)?
        .expand_to_public(ExpansionMode::Ed25519)
        .to_bytes();
    if value_key == *oit.as_bytes() || is_small_order_account_id(&value_key) {
        return Err(ImportError::InvalidDerivedKey);
    }
    Ok(ImportedIdentity {
        oit_signing_key,
        public: PublicIdentity {
            oit,
            birth_did: BirthDid::from_birth_key(oit),
            value_account: ValueAccountId(value_key),
        },
    })
}

fn historical_mnemonic(phrase: &str) -> Result<Mnemonic, ImportError> {
    let normalized = Zeroizing::new(
        phrase
            .trim_matches(is_ecmascript_trim)
            .nfkd()
            .collect::<String>(),
    );
    // bip39 usa split_whitespace. El portal separa por un solo U+0020
    // después de NFKD y rechaza los segmentos vacíos.
    if normalized
        .split(' ')
        .any(|word| word.is_empty() || !word.bytes().all(|byte| byte.is_ascii_lowercase()))
    {
        return Err(ImportError::InvalidMnemonic);
    }
    Mnemonic::parse_in_normalized(Language::English, &normalized)
        .map_err(|_| ImportError::InvalidMnemonic)
}

fn is_ecmascript_trim(c: char) -> bool {
    matches!(
        c,
        '\u{0009}'..='\u{000D}'
            | ' '
            | '\u{00A0}'
            | '\u{1680}'
            | '\u{2000}'..='\u{200A}'
            | '\u{2028}'
            | '\u{2029}'
            | '\u{202F}'
            | '\u{205F}'
            | '\u{3000}'
            | '\u{FEFF}'
    )
}
