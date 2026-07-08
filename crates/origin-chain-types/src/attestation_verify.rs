//! # Verificador de attestation on-chain — FIX-4 (V3-C1 + firma legítima)
//!
//! Espejo byte-fiel del oráculo de Ergon (`arkhe-noesis-core::attestation`,
//! DC `076d15cc` ASP-3 ratificado 2/2 con Charon 2026-06-09). Dos piezas:
//!
//! 1. [`ATTESTATION_DOMAIN_TAG`] + [`attestation_signed_message`] — el mensaje
//!    domain-separado que el validador firma off-chain y el pallet re-deriva:
//!    `TAG ‖ genesis_hash(32) ‖ signing_payload`. El `genesis_hash` liga la
//!    firma a UNA cadena (cierra el replay cross-chain V3-C1). Copiados
//!    byte-idénticos del oráculo; cambiar el TAG es un cambio de protocolo que
//!    requiere re-ratificar con Pilar 4.
//!
//! 2. [`decode_signing_payload`] — un lector **postcard secuencial total** del
//!    `SigningPayload` real de Ergon. El contrato ASP-3 exige verificar sobre
//!    los BYTES recibidos (nunca re-serializar): este decoder solo EXTRAE los
//!    campos que el pallet necesita para sus gates (asset_id, public_key, level,
//!    verdict, severity) avanzando el cursor por los demás. Sin dep nueva en el
//!    runtime wasm (frágil); con bounds DoS explícitos. La compatibilidad
//!    byte-fiel con el oráculo se prueba con golden vectors generados desde el
//!    crate real de Ergon (ver tests del pallet).
//!
//! ## Layout postcard del `SigningPayload` (orden de declaración de Ergon)
//!
//! | # | campo | encoding postcard |
//! |---|-------|-------------------|
//! | 1 | `schema_version: &str` | varint len (LEB128) + UTF-8 |
//! | 2 | `asset_id: [u8;32]` | 32 bytes crudos (array fijo, sin prefix) |
//! | 3a | `validator_oit.identifier: String` | varint len + UTF-8 |
//! | 3b | `validator_oit.level: u8` | 1 byte crudo (u8 NO es varint) |
//! | 3c | `validator_oit.public_key: [u8;32]` | 32 bytes crudos |
//! | 4 | `validated_at_us: u64` | varint LEB128 |
//! | 5 | `verdict: enum` | varint discriminant (índice de declaración) |
//! | 6 | `severity: enum` | varint discriminant |
//! | 7 | `constraints_checked: u32` | varint LEB128 |
//!
//! Nota crítica (heredada del mapeo): postcard serializa enums por **índice de
//! variante** (orden de declaración), NO por `#[repr(u8)]`. Hoy coinciden
//! (Passed=0/Warning=1/Failed=2, Info=0/…/Block=3); el decoder valida el rango.

extern crate alloc;

use alloc::vec::Vec;

/// Domain tag canónico (DC `076d15cc` ASP-3). 27 bytes ASCII. Byte-idéntico al
/// oráculo de Ergon `arkhe-noesis-core::attestation::ATTESTATION_DOMAIN_TAG`.
pub const ATTESTATION_DOMAIN_TAG: &[u8] = b"origin-chain/attestation/v1";

/// Construye el mensaje firmado domain-separado: `TAG ‖ genesis_hash ‖ payload`.
/// Espejo byte-idéntico de `attestation_signed_message` del oráculo. El
/// verificador re-deriva ESTO (no el payload crudo) antes de `ed25519_verify`.
pub fn attestation_signed_message(signing_payload: &[u8], genesis_hash: &[u8; 32]) -> Vec<u8> {
    let mut message =
        Vec::with_capacity(ATTESTATION_DOMAIN_TAG.len() + genesis_hash.len() + signing_payload.len());
    message.extend_from_slice(ATTESTATION_DOMAIN_TAG);
    message.extend_from_slice(genesis_hash);
    message.extend_from_slice(signing_payload);
    message
}

/// Cota DoS del identifier de `OitIdentity` (el tipo Rust es `String` sin
/// límite; on-chain imponemos uno). Los identifiers canónicos son cortos
/// ("atelier_canonical_v1" = 20, "anonymous_canonical" = 19).
pub const MAX_OIT_IDENTIFIER_LEN: u32 = 64;

/// Cota DoS del schema_version (semver string).
pub const MAX_SCHEMA_VERSION_LEN: u32 = 16;

/// Campos extraídos del `SigningPayload` postcard — solo los que el pallet
/// necesita para sus gates. El `validated_at_us` y `constraints_checked` se
/// decodifican para avanzar el cursor pero no se exponen (no gobiernan gates).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DecodedSigningPayload {
    /// BLAKE3 content hash del asset (storage key + dedup).
    pub asset_id: [u8; 32],
    /// Ed25519 public key del validador (con la que se verifica la firma).
    pub public_key: [u8; 32],
    /// Nivel OIT del validador (gate institucional >= 3).
    pub level: u8,
    /// Verdict (0=Passed, 1=Warning, 2=Failed).
    pub verdict: u8,
    /// Severity (0=Info, 1=Warning, 2=Critical, 3=Block).
    pub severity: u8,
}

impl DecodedSigningPayload {
    /// `true` si el validador es institucional (level >= 3) — PROV-5.
    pub fn is_institutional(&self) -> bool {
        self.level >= 3
    }

    /// `true` si la attestation es anchorable: verdict Passed|Warning AND
    /// severity Info|Warning (PROV-6, Inmutable #26 immutabilidad post-anchor).
    pub fn is_anchorable(&self) -> bool {
        let verdict_ok = self.verdict <= 1; // Passed | Warning
        let severity_ok = self.severity <= 1; // Info | Warning
        verdict_ok && severity_ok
    }
}

/// Error de decodificación del payload postcard (DoS-safe, total).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SigningPayloadError {
    /// Se acabaron los bytes antes de completar un campo.
    UnexpectedEnd,
    /// Un varint LEB128 excede 10 bytes (malformado) o desborda u64.
    VarintOverflow,
    /// Un length-prefix excede su cota DoS.
    LengthTooLarge,
    /// Discriminant de enum fuera de rango (verdict > 2 o severity > 3).
    InvalidDiscriminant,
    /// Quedaron bytes sin consumir tras el último campo (payload no estricto).
    TrailingBytes,
}

/// Cursor minimal sobre `&[u8]` con lectura postcard.
struct Reader<'a> {
    buf: &'a [u8],
    pos: usize,
}

impl<'a> Reader<'a> {
    fn new(buf: &'a [u8]) -> Self {
        Self { buf, pos: 0 }
    }

    fn read_byte(&mut self) -> Result<u8, SigningPayloadError> {
        let b = *self.buf.get(self.pos).ok_or(SigningPayloadError::UnexpectedEnd)?;
        self.pos += 1;
        Ok(b)
    }

    /// Lee un varint LEB128 unsigned u64 (postcard `try_take_varint_u64`):
    /// máx 10 bytes, el 10º ≤ 1. Usado para `validated_at_us: u64`.
    fn read_varint_u64(&mut self) -> Result<u64, SigningPayloadError> {
        let mut result: u64 = 0;
        let mut shift: u32 = 0;
        loop {
            if shift >= 64 {
                return Err(SigningPayloadError::VarintOverflow);
            }
            let byte = self.read_byte()?;
            let low = (byte & 0x7f) as u64;
            // El último grupo de un u64 son 64-63=1 bit ⇒ el 10º byte ≤ 1.
            if shift == 63 && low > 1 {
                return Err(SigningPayloadError::VarintOverflow);
            }
            result |= low << shift;
            if byte & 0x80 == 0 {
                return Ok(result);
            }
            shift += 7;
        }
    }

    /// Lee un varint LEB128 unsigned u32 ESTRICTO (postcard `try_take_varint_u32`):
    /// máx 5 bytes, el 5º ≤ 15. Postcard codifica los discriminants de enum y
    /// `u32` así; usar el lector u64 aceptaría formas sobre-largas que
    /// `postcard::from_bytes` rechaza (fidelidad de contrato — el verificador
    /// caza esto). Usado para `verdict`/`severity`/`constraints_checked`.
    fn read_varint_u32(&mut self) -> Result<u32, SigningPayloadError> {
        let mut result: u32 = 0;
        let mut shift: u32 = 0;
        loop {
            if shift >= 32 {
                return Err(SigningPayloadError::VarintOverflow);
            }
            let byte = self.read_byte()?;
            let low = (byte & 0x7f) as u32;
            // El último grupo de un u32 son 32-28=4 bits ⇒ el 5º byte ≤ 15.
            if shift == 28 && low > 0x0f {
                return Err(SigningPayloadError::VarintOverflow);
            }
            result |= low << shift;
            if byte & 0x80 == 0 {
                return Ok(result);
            }
            shift += 7;
        }
    }

    fn read_array32(&mut self) -> Result<[u8; 32], SigningPayloadError> {
        let end = self.pos.checked_add(32).ok_or(SigningPayloadError::UnexpectedEnd)?;
        let slice = self.buf.get(self.pos..end).ok_or(SigningPayloadError::UnexpectedEnd)?;
        let mut out = [0u8; 32];
        out.copy_from_slice(slice);
        self.pos = end;
        Ok(out)
    }

    /// Salta una cadena length-prefixed (varint u32 len + bytes), validando la
    /// cota. Postcard codifica el length de strings como varint u32.
    fn skip_string(&mut self, max_len: u32) -> Result<(), SigningPayloadError> {
        let len = self.read_varint_u32()?;
        if len > max_len {
            return Err(SigningPayloadError::LengthTooLarge);
        }
        let len = len as usize;
        let end = self.pos.checked_add(len).ok_or(SigningPayloadError::UnexpectedEnd)?;
        // Verifica que existan los bytes (sin copiarlos: no necesitamos el valor).
        let _ = self.buf.get(self.pos..end).ok_or(SigningPayloadError::UnexpectedEnd)?;
        self.pos = end;
        Ok(())
    }
}

/// Decodifica un `SigningPayload` postcard de Ergon extrayendo los campos que
/// gobiernan los gates del pallet. **Total y estricto**: rechaza payloads
/// malformados, truncados, con length-prefix excesivo, discriminant inválido o
/// bytes sobrantes. NO re-serializa nada — el `signing_payload` original es lo
/// que se firma/verifica (contrato ASP-3).
pub fn decode_signing_payload(payload: &[u8]) -> Result<DecodedSigningPayload, SigningPayloadError> {
    let mut r = Reader::new(payload);

    // 1. schema_version (string)
    r.skip_string(MAX_SCHEMA_VERSION_LEN)?;
    // 2. asset_id [u8;32]
    let asset_id = r.read_array32()?;
    // 3a. validator_oit.identifier (string)
    r.skip_string(MAX_OIT_IDENTIFIER_LEN)?;
    // 3b. validator_oit.level (u8 crudo)
    let level = r.read_byte()?;
    // 3c. validator_oit.public_key [u8;32]
    let public_key = r.read_array32()?;
    // 4. validated_at_us: u64 (varint u64, descartado)
    let _validated_at_us = r.read_varint_u64()?;
    // 5. verdict: enum discriminant (varint u32 estricto)
    let verdict = r.read_varint_u32()?;
    if verdict > 2 {
        return Err(SigningPayloadError::InvalidDiscriminant);
    }
    // 6. severity: enum discriminant (varint u32 estricto)
    let severity = r.read_varint_u32()?;
    if severity > 3 {
        return Err(SigningPayloadError::InvalidDiscriminant);
    }
    // 7. constraints_checked: u32 (varint u32 estricto, descartado)
    let _constraints_checked = r.read_varint_u32()?;

    // Estricto: no debe sobrar nada.
    if r.pos != payload.len() {
        return Err(SigningPayloadError::TrailingBytes);
    }

    Ok(DecodedSigningPayload {
        asset_id,
        public_key,
        level,
        verdict: verdict as u8,
        severity: severity as u8,
    })
}

#[cfg(test)]
mod tests {
    //! ## SSOT parity anchor — `arkhe-noesis-attestation-types`
    //!
    //! Estos golden vectors SON el "golden parity test" de la SSOT: fueron generados
    //! por el oráculo REAL (`arkhe-noesis-core`, que serializa los tipos canónicos de
    //! **`arkhe-noesis-attestation-types`** — ahora un crate standalone `no_std` en el
    //! monorepo, feature `scale` disponible). El decoder [`decode_signing_payload`]
    //! DEBE parsear el wire postcard en el MISMO orden de campos que
    //! `arkhe-noesis-attestation-types::SigningPayload` (§SSOT): `schema_version` →
    //! `asset_id` → `validator_oit{identifier, level, public_key}` → `validated_at_us`
    //! → `verdict` → `severity` → `constraints_checked`.
    //!
    //! **Por qué VENDOR-COPY y no dep directo**: Origin Chain es un submódulo; depender
    //! del crate del monorepo invertiría la dirección de dependencias
    //! (submódulo→monorepo = ILEGAL, el chain dejaría de buildear standalone). La SSOT
    //! se preserva por estos vectores byte-fieles, NO por un `Cargo.toml` compartido.
    //! Si Ergon cambia el orden/tipo de un campo del `SigningPayload`, estos tests
    //! fallan al decodificar → la deriva se caza aquí. Regenerar: re-emitir los
    //! vectores desde `arkhe-noesis-core` con la nueva SSOT y pegar el hex.
    use super::*;

    /// Golden vector 1 generado desde el oráculo REAL de Ergon
    /// (`/tmp/golden-asp3`, keypair seed [7u8;32], asset_id [1u8;32],
    /// atelier_canonical level 3, validated_at 1234567890, Passed/Info, 42).
    const PAYLOAD1_HEX: &str = "05312e302e300101010101010101010101010101010101010101010101010101010101010101146174656c6965725f63616e6f6e6963616c5f763103ea4a6c63e29c520abef5507b132ec5f9954776aebebe7b92421eea691446d22cd285d8cc0400002a";
    const PUBKEY1_HEX: &str = "ea4a6c63e29c520abef5507b132ec5f9954776aebebe7b92421eea691446d22c";

    /// Golden vector 4: validador anónimo (identifier "anonymous_canonical",
    /// level 0) — gate institucional debe rechazarlo.
    const PAYLOAD4_HEX: &str = "05312e302e30040404040404040404040404040404040404040404040404040404040404040413616e6f6e796d6f75735f63616e6f6e6963616c00ea4a6c63e29c520abef5507b132ec5f9954776aebebe7b92421eea691446d22c8080f9c0c1c48203000001";

    /// Golden vector 3: Failed/Critical — NO anchorable.
    const PAYLOAD3_HEX: &str = "05312e302e300303030303030303030303030303030303030303030303030303030303030303146174656c6965725f63616e6f6e6963616c5f763103ea4a6c63e29c520abef5507b132ec5f9954776aebebe7b92421eea691446d22c8080f9c0c1c48203020203";

    fn unhex(s: &str) -> Vec<u8> {
        (0..s.len()).step_by(2).map(|i| u8::from_str_radix(&s[i..i + 2], 16).unwrap()).collect()
    }

    #[test]
    fn decode_golden_vector_1_passed_info_institutional() {
        let payload = unhex(PAYLOAD1_HEX);
        let d = decode_signing_payload(&payload).expect("decodes");
        assert_eq!(d.asset_id, [1u8; 32], "asset_id byte-fiel del oráculo");
        assert_eq!(d.public_key, unhex(PUBKEY1_HEX).as_slice());
        assert_eq!(d.level, 3);
        assert_eq!(d.verdict, 0); // Passed
        assert_eq!(d.severity, 0); // Info
        assert!(d.is_institutional());
        assert!(d.is_anchorable());
    }

    #[test]
    fn decode_golden_vector_4_anonymous_level_0_not_institutional() {
        let payload = unhex(PAYLOAD4_HEX);
        let d = decode_signing_payload(&payload).expect("decodes");
        assert_eq!(d.asset_id, [4u8; 32]);
        assert_eq!(d.level, 0);
        assert!(!d.is_institutional(), "anónimo level 0 NO es institucional");
        assert!(d.is_anchorable(), "Passed/Info sí es anchorable (el gate de tier es ortogonal)");
    }

    #[test]
    fn decode_golden_vector_3_failed_critical_not_anchorable() {
        let payload = unhex(PAYLOAD3_HEX);
        let d = decode_signing_payload(&payload).expect("decodes");
        assert_eq!(d.asset_id, [3u8; 32]);
        assert_eq!(d.verdict, 2); // Failed
        assert_eq!(d.severity, 2); // Critical
        assert!(!d.is_anchorable(), "Failed/Critical NO anchorable");
    }

    #[test]
    fn signed_message_structure_tag_genesis_payload() {
        let payload = unhex(PAYLOAD1_HEX);
        let genesis = [0xABu8; 32];
        let msg = attestation_signed_message(&payload, &genesis);
        assert_eq!(msg.len(), ATTESTATION_DOMAIN_TAG.len() + 32 + payload.len());
        assert!(msg.starts_with(ATTESTATION_DOMAIN_TAG));
        let after_tag = &msg[ATTESTATION_DOMAIN_TAG.len()..];
        assert_eq!(&after_tag[..32], &genesis);
        assert_eq!(&after_tag[32..], &payload[..]);
    }

    #[test]
    fn signed_message_genesis_binds_anti_replay() {
        let payload = unhex(PAYLOAD1_HEX);
        let a = attestation_signed_message(&payload, &[0xAAu8; 32]);
        let b = attestation_signed_message(&payload, &[0xBBu8; 32]);
        assert_ne!(a, b, "distinto genesis ⇒ distinto mensaje (cierra replay cross-chain)");
    }

    #[test]
    fn decode_rejects_truncated() {
        let payload = unhex(PAYLOAD1_HEX);
        // Truncar el último byte (constraints_checked varint) → se acaba antes.
        let err = decode_signing_payload(&payload[..payload.len() - 1]).unwrap_err();
        assert_eq!(err, SigningPayloadError::UnexpectedEnd);
    }

    #[test]
    fn decode_rejects_trailing_bytes() {
        let mut payload = unhex(PAYLOAD1_HEX);
        payload.push(0x00);
        assert_eq!(decode_signing_payload(&payload), Err(SigningPayloadError::TrailingBytes));
    }

    #[test]
    fn decode_rejects_oversized_identifier() {
        // schema "1.0.0" (ok) + asset_id 32B + identifier con len 200 (> 64 cota).
        let mut payload = unhex("05312e302e30");
        payload.extend_from_slice(&[1u8; 32]);
        payload.push(0xC8); // varint 200 = 0xC8 0x01
        payload.push(0x01);
        assert_eq!(decode_signing_payload(&payload), Err(SigningPayloadError::LengthTooLarge));
    }

    #[test]
    fn decode_rejects_empty() {
        assert_eq!(decode_signing_payload(&[]), Err(SigningPayloadError::UnexpectedEnd));
    }

    #[test]
    fn decode_rejects_overlong_u32_varint_for_verdict() {
        // Fidelidad postcard: el verdict (enum discriminant u32) NO admite
        // varint sobre-largo. Construyo P1 reemplazando el verdict (1 byte 0x00,
        // penúltimo del payload antes de severity+constraints) por un varint de
        // 6 bytes que postcard::from_bytes rechazaría. Reconstruyo el prefijo
        // hasta verdict y le añado el verdict sobre-largo + severity + constraints.
        // schema(6) + asset(32) + identifier(21) + level(1) + pubkey(32) + ts(5)
        let mut p = unhex("05312e302e30"); // schema "1.0.0"
        p.extend_from_slice(&[1u8; 32]); // asset_id
        p.push(0x14); // identifier len 20
        p.extend_from_slice(b"atelier_canonical_v1");
        p.push(0x03); // level
        p.extend_from_slice(&unhex("ea4a6c63e29c520abef5507b132ec5f9954776aebebe7b92421eea691446d22c"));
        p.extend_from_slice(&unhex("d285d8cc04")); // validated_at_us varint
        // verdict = 0 pero codificado sobre-largo en 6 bytes (5º byte presente).
        p.extend_from_slice(&[0x80, 0x80, 0x80, 0x80, 0x80, 0x00]);
        p.push(0x00); // severity Info
        p.push(0x2a); // constraints 42
        assert_eq!(decode_signing_payload(&p), Err(SigningPayloadError::VarintOverflow));
    }
}
