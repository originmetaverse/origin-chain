use super::{INVALID_DERIVED_KEY, INVALID_MNEMONIC};

use crate::{
    import_mnemonic, AvatarAuthority, AvatarAuthorshipChallenge, AvatarAuthorshipError,
    AvatarSigningContext, BirthDid, ImportError, OitPublicKey,
};

const INVALID_AVATAR_REQUEST: i32 = -4;
const MAX_PHRASE_BYTES: usize = 1024;
const MAX_METADATA_BYTES: usize = 2048;
const MAX_REPORT_BYTES: usize = 4096;

/// The wire payload contains two u16 little-endian lengths, followed by the
/// public metadata tuple, UTF-8 mnemonic, and the exact report bytes.
type WireAuthority = ([u8; 32], [u8; 32], u64);
type WireChallenge<'a> = (&'a str, [u8; 32], u64, u64, WireAuthority, [u8; 32], u64);
type WireContext<'a> = (&'a str, u64, WireAuthority);

fn authority((did, signer, generation): WireAuthority) -> Result<AvatarAuthority, i32> {
    Ok(AvatarAuthority {
        did: BirthDid::from_bytes(did),
        signer: OitPublicKey::from_bytes(signer).ok_or(-7)?,
        generation,
    })
}

pub(super) fn sign_avatar(input: &[u8]) -> Result<[u8; 64], i32> {
    let (header, input) = input
        .split_first_chunk::<4>()
        .ok_or(INVALID_AVATAR_REQUEST)?;
    let metadata_len = usize::from(u16::from_le_bytes([header[0], header[1]]));
    let phrase_len = usize::from(u16::from_le_bytes([header[2], header[3]]));
    if metadata_len > MAX_METADATA_BYTES || phrase_len > MAX_PHRASE_BYTES {
        return Err(INVALID_AVATAR_REQUEST);
    }
    let (metadata, input) = input
        .split_at_checked(metadata_len)
        .ok_or(INVALID_AVATAR_REQUEST)?;
    let (phrase, report) = input
        .split_at_checked(phrase_len)
        .ok_or(INVALID_AVATAR_REQUEST)?;
    if report.len() > MAX_REPORT_BYTES {
        return Err(INVALID_AVATAR_REQUEST);
    }

    let (
        (audience, nonce, issued_at, expires_at, claim, avatar_hash, format),
        (origin, now, current),
    ) = serde_json::from_slice::<(WireChallenge<'_>, WireContext<'_>)>(metadata)
        .map_err(|_| INVALID_AVATAR_REQUEST)?;
    let phrase = std::str::from_utf8(phrase).map_err(|_| INVALID_MNEMONIC)?;
    let identity = import_mnemonic(phrase).map_err(|error| match error {
        ImportError::InvalidMnemonic => INVALID_MNEMONIC,
        ImportError::InvalidDerivedKey => INVALID_DERIVED_KEY,
    })?;
    identity
        .sign_avatar_authorship(
            &AvatarAuthorshipChallenge {
                audience,
                nonce,
                issued_at,
                expires_at,
                authority: authority(claim)?,
                avatar_hash,
                format,
            },
            report,
            &AvatarSigningContext {
                approved_origin: origin,
                now,
                authority: authority(current)?,
            },
        )
        .map_err(|error| match error {
            AvatarAuthorshipError::Audience => -5,
            AvatarAuthorshipError::Window => -6,
            AvatarAuthorshipError::Authority => -7,
            AvatarAuthorshipError::ReportFormat => -8,
            AvatarAuthorshipError::ReportHash => -9,
        })
}
