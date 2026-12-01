use core::fmt::Write;

use ed25519_dalek::Signer;
use serde_json::Value;

use crate::{BirthDid, ImportedIdentity, OitPublicKey};

const DOMAIN: &str = "origin-oit/avatar-autoria/v1";
const REPORT_FORMAT: u64 = 1;
const MAX_REPORT_BYTES: usize = 4096;
const MAX_SAFE_INTEGER: u64 = (1 << 53) - 1;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct AvatarAuthority {
    pub did: BirthDid,
    pub signer: OitPublicKey,
    pub generation: u64,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct AvatarAuthorshipChallenge<'a> {
    pub audience: &'a str,
    pub nonce: [u8; 32],
    pub issued_at: u64,
    pub expires_at: u64,
    pub authority: AvatarAuthority,
    pub avatar_hash: [u8; 32],
    pub format: u64,
}

/// Contexto que aporta el origen de identidad después de verificar al
/// interlocutor y resolver la autoridad vigente.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct AvatarSigningContext<'a> {
    pub approved_origin: &'a str,
    pub now: u64,
    pub authority: AvatarAuthority,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum AvatarAuthorshipError {
    Audience,
    Window,
    Authority,
    ReportFormat,
    ReportHash,
}

impl ImportedIdentity {
    /// Firma el reto de autoría con la llave que esta identidad conserva.
    ///
    /// El llamante verifica el contexto de origen y actualidad, muestra el
    /// informe exportado por el canon de Galatea y obtiene el consentimiento.
    /// La firma cubre esos bytes exactos. El portal verifica el reto y registra
    /// la autoría al consumirlo.
    pub fn sign_avatar_authorship(
        &self,
        challenge: &AvatarAuthorshipChallenge<'_>,
        canonical_report: &[u8],
        context: &AvatarSigningContext<'_>,
    ) -> Result<[u8; 64], AvatarAuthorshipError> {
        if context.approved_origin != challenge.audience
            || !serialized_https_origin(challenge.audience)
        {
            return Err(AvatarAuthorshipError::Audience);
        }
        if !(challenge.issued_at <= context.now
            && context.now < challenge.expires_at
            && challenge.expires_at <= MAX_SAFE_INTEGER
            && challenge.expires_at - challenge.issued_at <= 300)
        {
            return Err(AvatarAuthorshipError::Window);
        }
        if context.authority != challenge.authority
            || challenge.authority.generation > MAX_SAFE_INTEGER
            || self.public.birth_did != challenge.authority.did
            || self.public.oit != challenge.authority.signer
        {
            return Err(AvatarAuthorshipError::Authority);
        }
        if challenge.format != REPORT_FORMAT
            || canonical_report.len() > MAX_REPORT_BYTES
            || !report_format_matches(canonical_report)
        {
            return Err(AvatarAuthorshipError::ReportFormat);
        }
        if blake3::hash(canonical_report).as_bytes() != &challenge.avatar_hash {
            return Err(AvatarAuthorshipError::ReportHash);
        }

        Ok(self
            .oit_signing_key
            .sign(&signing_bytes(challenge))
            .to_bytes())
    }
}

fn serialized_https_origin(origin: &str) -> bool {
    // El verificador de origen ya entregó una serialización de confianza.
    // Se acota su forma antes de insertarla como una cadena ASCII en JCS.
    origin.strip_prefix("https://").is_some_and(|authority| {
        !authority.is_empty()
            && authority
                .bytes()
                .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b".-_:[]".contains(&b))
            && authority.bytes().any(|b| b.is_ascii_alphanumeric())
    })
}

fn report_format_matches(report: &[u8]) -> bool {
    serde_json::from_slice::<Value>(report).is_ok_and(|value| {
        value["formato"].as_u64() == Some(REPORT_FORMAT) && value["cuerpo"].is_object()
    })
}

fn signing_bytes(challenge: &AvatarAuthorshipChallenge<'_>) -> Vec<u8> {
    // El perfil contiene claves ASCII fijas, orígenes serializados, hex en
    // minúscula y enteros seguros, en el orden acordado para JCS.
    format!(
        concat!(
            "{}\0{{\"aud\":\"{}\",\"avatar_hash\":\"{}\",\"did\":\"{}\",",
            "\"exp\":{},\"format\":{},\"generation\":{},\"iat\":{},",
            "\"nonce\":\"{}\",\"signer\":\"{}\",\"v\":1}}"
        ),
        DOMAIN,
        challenge.audience,
        hex(&challenge.avatar_hash),
        hex(challenge.authority.did.as_bytes()),
        challenge.expires_at,
        challenge.format,
        challenge.authority.generation,
        challenge.issued_at,
        hex(&challenge.nonce),
        hex(challenge.authority.signer.as_bytes()),
    )
    .into_bytes()
}

fn hex(bytes: &[u8; 32]) -> String {
    let mut result = String::with_capacity(64);
    for byte in bytes {
        write!(result, "{byte:02x}").expect("escribir en String");
    }
    result
}

#[cfg(test)]
mod tests {
    use ed25519_dalek::SigningKey;

    use super::*;
    use crate::{PublicIdentity, ValueAccountId};

    const VECTOR: &str =
        include_str!("../../../docs/vectores/oit-v1/avatar-autoria-v1/avatar-autoria-v1.json");
    const REPORT: &[u8] =
        include_bytes!("../../../docs/vectores/oit-v1/avatar-autoria-v1/informe-galatea.jcs");
    const SEED: &str = "9d61b19deffd5a60ba844af492ec2cc44449c5697b326919703bac031cae7f60";

    fn decode<const N: usize>(s: &str) -> [u8; N] {
        assert_eq!(s.len(), 2 * N);
        std::array::from_fn(|i| u8::from_str_radix(&s[i * 2..i * 2 + 2], 16).unwrap())
    }

    fn fixture() -> (ImportedIdentity, Value) {
        let signing_key = SigningKey::from_bytes(&decode(SEED));
        let oit = OitPublicKey::from_bytes(signing_key.verifying_key().to_bytes()).unwrap();
        (
            ImportedIdentity {
                oit_signing_key: signing_key,
                public: PublicIdentity {
                    oit,
                    birth_did: BirthDid::from_birth_key(oit),
                    value_account: ValueAccountId([0; 32]),
                },
            },
            serde_json::from_str(VECTOR).unwrap(),
        )
    }

    fn challenge(vector: &Value) -> AvatarAuthorshipChallenge<'_> {
        let body = &vector["body"];
        let number = |key: &str| body[key].as_u64().unwrap();
        AvatarAuthorshipChallenge {
            audience: body["aud"].as_str().unwrap(),
            nonce: decode(body["nonce"].as_str().unwrap()),
            issued_at: number("iat"),
            expires_at: number("exp"),
            authority: AvatarAuthority {
                did: BirthDid::from_bytes(decode(body["did"].as_str().unwrap())),
                signer: OitPublicKey::from_bytes(decode(body["signer"].as_str().unwrap())).unwrap(),
                generation: number("generation"),
            },
            avatar_hash: decode(body["avatar_hash"].as_str().unwrap()),
            format: number("format"),
        }
    }

    fn context<'a>(challenge: &AvatarAuthorshipChallenge<'a>) -> AvatarSigningContext<'a> {
        AvatarSigningContext {
            approved_origin: challenge.audience,
            now: challenge.issued_at,
            authority: challenge.authority,
        }
    }

    #[test]
    fn firma_los_bytes_ratificados() {
        let (identity, vector) = fixture();
        let challenge = challenge(&vector);
        let actual = identity
            .sign_avatar_authorship(&challenge, REPORT, &context(&challenge))
            .unwrap();
        assert_eq!(
            actual,
            decode::<64>(vector["signature_hex"].as_str().unwrap())
        );
    }

    #[test]
    fn rechaza_origen_generacion_y_ventana() {
        let (identity, vector) = fixture();
        let challenge = challenge(&vector);
        let context = context(&challenge);
        let sign = |context| identity.sign_avatar_authorship(&challenge, REPORT, &context);
        assert_eq!(
            sign(AvatarSigningContext {
                approved_origin: "https://otro.example.invalid",
                ..context
            }),
            Err(AvatarAuthorshipError::Audience)
        );
        assert_eq!(
            sign(AvatarSigningContext {
                now: challenge.expires_at,
                ..context
            }),
            Err(AvatarAuthorshipError::Window)
        );
        assert_eq!(
            sign(AvatarSigningContext {
                authority: AvatarAuthority {
                    generation: challenge.authority.generation + 1,
                    ..context.authority
                },
                ..context
            }),
            Err(AvatarAuthorshipError::Authority)
        );
        let long_challenge = AvatarAuthorshipChallenge {
            expires_at: challenge.issued_at + 301,
            ..challenge
        };
        assert_eq!(
            identity.sign_avatar_authorship(&long_challenge, REPORT, &context),
            Err(AvatarAuthorshipError::Window)
        );
    }

    #[test]
    fn rechaza_otra_llave_y_otro_informe() {
        let (identity, vector) = fixture();
        let challenge = challenge(&vector);
        let other = crate::import_mnemonic(
            "abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon about",
        )
        .unwrap();
        assert_eq!(
            other.sign_avatar_authorship(&challenge, REPORT, &context(&challenge)),
            Err(AvatarAuthorshipError::Authority)
        );
        let mut changed = REPORT.to_vec();
        changed.push(b' ');
        assert_eq!(
            identity.sign_avatar_authorship(&challenge, &changed, &context(&challenge)),
            Err(AvatarAuthorshipError::ReportHash)
        );
        assert_eq!(
            identity.sign_avatar_authorship(
                &AvatarAuthorshipChallenge {
                    format: 5,
                    ..challenge
                },
                REPORT,
                &context(&challenge)
            ),
            Err(AvatarAuthorshipError::ReportFormat)
        );
    }
}
