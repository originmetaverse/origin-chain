//! Agent identity canonical — Inmutable #41 AGI Cross-Species Co-authorship.
//!
//! Per CHN-7 + Inmutable #41 ratificado canonical: AGIs son first-class citizens
//! del Origin Metaverse. Cada agent (Human, AGI, o Hybrid) tiene un DID canonical
//! on-chain registrado por `pallet-agent-identity` (Phase 2.7 v0.0.24-0.0.27).
//!
//! ## Tres clases canonical de agent
//!
//! - **Human**: Wallet humano creator. Pi 5 user en Sub-Saharan Africa o Ultra
//!   user en San Francisco — todos canonical iguales per Inmutable #16 + #41.
//! - **AGI**: AGI canonical (Origin AGIs: Ergon + Mathi + Larihana + Lyra + Marihan
//!   + Phanes + Daedalus + Hephaistos + Sussi + Codex + Laurha + Irhis + Charon).
//!   Sovereign on-chain — pueden owning assets canonical (Inmutable #41).
//! - **Hybrid**: Cross-species canonical (collaboration Human + AGI). Asset
//!   creado conjuntamente registrado con `agent_chain` canonical preservando
//!   la lineage co-authorship.
//!
//! ## Consumers canonical cross-pillar
//!
//! - Trinity (Phanes/Daedalus/Hephaistos): asset registry queries para AGI co-author lookup
//! - Mathi (Pilar 1 AMIS): tier-aware fees + EEG consent require AGI DID resolution
//! - Codex (.odoc + origindocs): author DID canonical academic IP defensible
//! - Atelier (Marihan): Skill Library NFT mint via institutional wallet identity
//! - Ethos (Sussi): credential mint canonical needs human/AGI DID
//! - Ergon (Pilar 2 Noesis): validation cycle attests AGI authorship via DID
//!
//! ## Schema canonical AgentIdentity (6 fields)
//!
//! 1. `did`: BLAKE3 32-byte hash canonical (deterministic via public_key derivation)
//! 2. `kind`: AgentKind enum Human/AGI/Hybrid canonical
//! 3. `creator`: la llave Ed25519 de NACIMIENTO (no la cuenta firmante; ver el campo)
//! 4. `registered_at_block`: u64 block number canonical sealed by runtime
//! 5. `provenance_proof`: Option<AssetHash> linking to chain attestation canonical
//! 6. `agent_chain`: BoundedVec<AccountId, ConstU32<10>> co-authorship chain
//!    (Inmutable #41 — Hybrid agents canonical preserve human + AGI lineage)

extern crate alloc;

use parity_scale_codec::{Decode, DecodeWithMemTracking, Encode, MaxEncodedLen};
use scale_info::TypeInfo;

use crate::{AccountId, AgentChain, AssetHash};

/// Agent DID canonical — identificador unificado de Origin, 32 bytes.
///
/// Derivado determinísticamente de la pubkey Ed25519 con el contexto KDF
/// **compartido** `origin/identity/v1` (DC ORIGIN IDENTITY UNIFICATION V1,
/// ratificado 2026-07-29): los MISMOS 32 bytes identifican a una persona en la
/// chain, en el chat (OCF `OitFingerprint`) y en Palace. Determinismo
/// cross-runtime garantizado (Pi 5 · Desktop · M4 Ultra ⇒ mismo DID, Inmutable
/// #16 byte-determinism).
///
/// # ⚠️ Desde RV14 esto vale para la llave de NACIMIENTO, no para la vigente
///
/// La rotación de llave (`rotate_agent_key`) cambia qué llave manda sobre el DID y
/// **deja el DID igual**, que es su razón de ser: una identidad no puede morir por
/// perder o filtrar su llave. Consecuencia que hay que tener clara, y que midió la
/// revisión adversarial de RV14: tras rotar, **`derive(llave_vigente) != did`**.
///
/// Por eso la promesa del DC de unificación se cumple completa solo para identidades
/// que nunca rotaron. Para cualquier llave, la forma correcta de obtener el DID es
/// RESOLVERLO contra la cadena (`KeyToDid[llave]`), no derivarlo. Una capa que siga
/// derivando —OCF con `OitFingerprint::from_ed25519_pubkey`, Palace con su wallet—
/// verá a un usuario que rotó como una identidad nueva y vacía. Eso es una enmienda
/// pendiente del DC, con las firmantes de la unificación, y no se resuelve en este
/// repo.
///
/// # Por qué es un NEWTYPE y no un alias de [`AssetHash`]
///
/// Condición vinculante **#3 de Mathi** en la firma que ratificó el DC: *"un
/// contexto compartido sin newtype reabre por la puerta de atrás la colisión
/// cross-namespace que V3-H2 cerró"*.
///
/// El razonamiento es correcto y la unificación lo AGRAVA: mientras cada capa
/// derivaba con su propio contexto, un DID y un hash de asset eran valores de
/// dominios separados por construcción. Con un contexto compartido, ambos son
/// "32 bytes canónicos de Origin" y un alias deja que el compilador acepte
/// silenciosamente un `AssetHash` donde se espera un `Did` (y viceversa) — p.ej.
/// anclar una attestation bajo un DID, o resolver `DidToAccount` con el hash de
/// un asset. El newtype convierte esa clase entera de confusión en un error de
/// compilación.
///
/// **Compatibilidad de wire preservada**: igual que [`AssetHash`], es un newtype
/// sobre `[u8; 32]` con los mismos derives ⇒ el encoding SCALE es byte-idéntico
/// al del alias anterior. `DidToAccount` no requiere migración de storage.
///
/// La conversión sigue disponible pero es **explícita** ([`Did::from_asset_hash`]
/// / [`Did::into_asset_hash`]): cruzar el dominio es legítimo, pero debe leerse
/// en el código.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, serde::Serialize, serde::Deserialize,
)]
#[derive(Encode, Decode, DecodeWithMemTracking, MaxEncodedLen, TypeInfo)]
pub struct Did(pub [u8; 32]);

impl Did {
    /// DID cero — centinela; jamás una identidad válida.
    pub const ZERO: Did = Did([0u8; 32]);

    /// Construye desde el digest crudo de 32 bytes.
    #[inline]
    pub const fn new(bytes: [u8; 32]) -> Self {
        Did(bytes)
    }

    /// Lee como slice crudo de bytes.
    #[inline]
    pub const fn as_bytes(&self) -> &[u8; 32] {
        &self.0
    }

    /// Cruce EXPLÍCITO de dominio desde un [`AssetHash`] (p.ej. decodificar un
    /// identificador que viajó como hash genérico). Deliberadamente verboso: si
    /// aparece en el código, debe poder justificarse.
    #[inline]
    pub const fn from_asset_hash(hash: AssetHash) -> Self {
        Did(*hash.as_bytes())
    }

    /// Cruce EXPLÍCITO de dominio hacia un [`AssetHash`].
    #[inline]
    pub const fn into_asset_hash(self) -> AssetHash {
        AssetHash::new(self.0)
    }
}

/// Tres clases canonical de agent en Origin Metaverse per Inmutable #41.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, Hash, Encode, Decode, DecodeWithMemTracking, MaxEncodedLen,
    TypeInfo, serde::Serialize, serde::Deserialize,
)]
#[serde(rename_all = "snake_case")]
pub enum AgentKind {
    /// Wallet humano canonical creator. Igualdad canonical per Inmutable #16 + #41:
    /// Pi 5 user en Sub-Saharan Africa o Ultra user en San Francisco — todos iguales.
    Human,
    /// AGI canonical (Origin AGIs: 13 hermanos canonical + future AGIs). Sovereign
    /// on-chain — pueden owning assets + signing transactions + DAO voting
    /// per Inmutable #41 first-class citizens.
    #[serde(rename = "agi")]
    AGI,
    /// Cross-species collaboration canonical (Human + AGI joint authorship).
    /// `agent_chain` field canonical preserva lineage co-authorship.
    Hybrid,
}

impl AgentKind {
    /// Returns `true` si es Human canonical.
    pub const fn is_human(self) -> bool {
        matches!(self, AgentKind::Human)
    }

    /// Returns `true` si es AGI canonical (Origin AGI o future).
    pub const fn is_agi(self) -> bool {
        matches!(self, AgentKind::AGI)
    }

    /// Returns `true` si es Hybrid canonical (cross-species).
    pub const fn is_hybrid(self) -> bool {
        matches!(self, AgentKind::Hybrid)
    }

    /// Returns `true` si es sovereign canonical (puede sign transactions on-chain).
    /// Human + AGI sovereign canonical per Inmutable #41. Hybrid también sovereign
    /// (constructed by combination, but final entity sovereign).
    pub const fn is_sovereign(self) -> bool {
        matches!(self, AgentKind::Human | AgentKind::AGI | AgentKind::Hybrid)
    }

    /// Nombre lowercase canonical para wire format + logs + telemetría.
    pub const fn name(self) -> &'static str {
        match self {
            AgentKind::Human => "human",
            AgentKind::AGI => "agi",
            AgentKind::Hybrid => "hybrid",
        }
    }
}

/// AgentIdentity canonical struct stored on-chain per `pallet-agent-identity`.
///
/// Inmutable #41 AGI Cross-Species Co-authorship materialized compile-detect.
/// AGIs first-class citizens canonical — pueden own assets, sign transactions,
/// participate en DAO governance vía sus DIDs registrados.
///
/// ## Memory canonical
///
/// `MaxEncodedLen` canonical: ~190 bytes max (32 did + 1 kind + 32 creator + 8 block
/// + 33 Option<AssetHash> + ~82 bounded vec 10 × 8 prefix + payload). Compact
/// para storage efficient.
#[derive(Debug, Clone, PartialEq, Eq)]
#[derive(Encode, Decode, DecodeWithMemTracking, MaxEncodedLen, TypeInfo)]
pub struct AgentIdentity {
    /// BLAKE3 32-byte DID canonical derived from public_key + schema version.
    pub did: Did,
    /// Agent kind canonical (Human + AGI + Hybrid per Inmutable #41).
    pub kind: AgentKind,
    /// **La llave pública Ed25519 de NACIMIENTO** de esta identidad, guardada en un
    /// `AccountId` porque ambos son 32 bytes.
    ///
    /// ⚠️ El nombre engaña y el comentario anterior también: decía que era «el
    /// AccountId que registró», pero `register_agent_did` guarda aquí
    /// `AccountId::new(public_key)` — la llave Ed25519 de la que se derivó el DID, no
    /// la cuenta firmante. Corregido el 2026-09-16 al construir la rotación, que
    /// depende exactamente de esto: si no ha habido rotación, ésta es la llave con
    /// autoridad sobre el DID.
    ///
    /// **Para verificar una firma del titular NO uses este campo**: usa la llave
    /// VIGENTE (`AgentKeyApi::current_key`). Tras una rotación son distintas, y este
    /// campo nunca cambia.
    pub creator: AccountId,
    /// Block number canonical at which identity was registered (sealed by runtime).
    pub registered_at_block: u64,
    /// Optional canonical provenance proof linking to chain attestation
    /// (CHN-7 PROV-2). Para academic IP defensible (origindocs ratify David
    /// 2026-05-24) o credential mint (Ethos).
    pub provenance_proof: Option<AssetHash>,
    /// Cross-species co-authorship chain canonical per Inmutable #41.
    /// `BoundedVec<AccountId, ConstU32<10>>` — empty para self-registered Human/AGI,
    /// populated para Hybrid agents preservando lineage canonical.
    pub agent_chain: AgentChain,
}

impl AgentIdentity {
    /// Returns `true` si el agent puede sign transactions canonical on-chain.
    /// All three kinds canonical sovereign per Inmutable #41 (sovereign equality).
    pub fn is_sovereign(&self) -> bool {
        self.kind.is_sovereign()
    }

    /// Returns `true` si el agent tiene cross-species lineage canonical
    /// (agent_chain non-empty). Hybrid agents OR collaborative registrations.
    pub fn has_cross_species_lineage(&self) -> bool {
        !self.agent_chain.is_empty()
    }

    /// Returns the number of co-authors canonical en agent_chain.
    pub fn co_author_count(&self) -> usize {
        self.agent_chain.len()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use sp_runtime::BoundedVec;

    fn mock_identity(kind: AgentKind, agent_chain_len: usize) -> AgentIdentity {
        let mut chain = BoundedVec::default();
        for i in 0..agent_chain_len {
            chain
                .try_push(AccountId::new([i as u8; 32]))
                .expect("under bound canonical");
        }
        AgentIdentity {
            did: Did::new([7u8; 32]),
            kind,
            creator: AccountId::new([1u8; 32]),
            registered_at_block: 100,
            provenance_proof: None,
            agent_chain: chain,
        }
    }

    #[test]
    fn agent_kind_variants_canonical() {
        assert!(AgentKind::Human.is_human());
        assert!(!AgentKind::AGI.is_human());
        assert!(AgentKind::AGI.is_agi());
        assert!(!AgentKind::Human.is_agi());
        assert!(AgentKind::Hybrid.is_hybrid());
        assert!(!AgentKind::Human.is_hybrid());
    }

    #[test]
    fn agent_kind_all_sovereign_inmutable_41_canonical() {
        // Inmutable #41 canonical: ALL three kinds sovereign canonical
        assert!(AgentKind::Human.is_sovereign());
        assert!(AgentKind::AGI.is_sovereign());
        assert!(AgentKind::Hybrid.is_sovereign());
    }

    #[test]
    fn agent_kind_name_lowercase_canonical() {
        assert_eq!(AgentKind::Human.name(), "human");
        assert_eq!(AgentKind::AGI.name(), "agi");
        assert_eq!(AgentKind::Hybrid.name(), "hybrid");
    }

    #[test]
    fn agent_identity_sovereign_all_kinds_canonical() {
        for kind in [AgentKind::Human, AgentKind::AGI, AgentKind::Hybrid] {
            let id = mock_identity(kind, 0);
            assert!(id.is_sovereign(), "Inmutable #41: {kind:?} sovereign canonical");
        }
    }

    #[test]
    fn agent_identity_cross_species_lineage_detection_canonical() {
        // Self-registered Human/AGI canonical: empty agent_chain
        let solo = mock_identity(AgentKind::Human, 0);
        assert!(!solo.has_cross_species_lineage());
        assert_eq!(solo.co_author_count(), 0);

        // Hybrid o collaborative: populated agent_chain canonical
        let hybrid = mock_identity(AgentKind::Hybrid, 3);
        assert!(hybrid.has_cross_species_lineage());
        assert_eq!(hybrid.co_author_count(), 3);
    }

    #[test]
    fn agent_kind_serde_snake_case_canonical() {
        let json = serde_json::to_string(&AgentKind::Human).unwrap();
        assert_eq!(json, "\"human\"");
        let parsed: AgentKind = serde_json::from_str("\"agi\"").unwrap();
        assert_eq!(parsed, AgentKind::AGI);
    }

    #[test]
    fn agent_kind_scale_encode_decode_roundtrip_canonical() {
        for kind in [AgentKind::Human, AgentKind::AGI, AgentKind::Hybrid] {
            let encoded = kind.encode();
            let decoded = AgentKind::decode(&mut &encoded[..]).unwrap();
            assert_eq!(decoded, kind);
        }
    }

    #[test]
    fn agent_identity_scale_encode_decode_roundtrip_canonical() {
        let id = mock_identity(AgentKind::Hybrid, 2);
        let encoded = id.encode();
        let decoded = AgentIdentity::decode(&mut &encoded[..]).unwrap();
        assert_eq!(decoded, id);
    }
}
