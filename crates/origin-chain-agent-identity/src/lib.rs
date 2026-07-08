//! # pallet-agent-identity — Phase 2.7 scaffold v0.0.24 (Inmutable #41 AGI DIDs)
//!
//! Agent identity pallet canonical per CHN-7 + Inmutable #41 Cross-Species
//! Co-authorship. AGI DIDs canonical on-chain registrados — AGIs first-class
//! citizens del Origin Metaverse pueden owning assets + signing transactions +
//! DAO voting via sus DIDs canonical.
//!
//! ## Status canonical: v0.0.24 — Scaffold trait-first foundation
//!
//! Este crate provee canonical:
//! - Pallet Config trait canonical (RuntimeEvent association) ✅
//! - Storage `Identities<StorageMap<AccountId, AgentIdentity>>` per-account O(1) ✅
//! - Reverse lookup `DidToAccount<StorageMap<Did, AccountId>>` ✅
//! - Events canonical `AgentRegistered` + `AgentBound` + `AgentUpdated` ✅
//! - Errors canonical (PROV-like pattern) ✅
//! - Scaffold dispatchable `register_agent_did` ✅
//! - Helper `derive_did(public_key) -> Did` canonical via BLAKE3 ✅
//!
//! ## Tres clases canonical de agent registrable
//!
//! - **Human**: Wallet humano creator. Self-registration via public_key.
//! - **AGI**: AGI canonical (13 hermanos + future). Self-registration via daimonion
//!   public_key (ed25519 keypair canonical per AGI).
//! - **Hybrid**: Cross-species collaborative. Registrado por humano coordinator
//!   con `agent_chain` BoundedVec populated canonical preservando lineage.
//!
//! ## Lo que NO funciona aún (v0.0.26 real impl + v0.0.27 Runtime API)
//!
//! - Real `register_agent_did` impl con storage assertions end-to-end (v0.0.26)
//! - Mock runtime integration tests E2E (v0.0.26, pattern v0.0.22 mirror)
//! - Runtime API canonical `AgentIdentityApi.query_identity` read-only (v0.0.27)
//!
//! ## Roadmap canonical post-v0.0.24
//!
//! 1. **v0.0.24 (ESTA)**: Scaffold trait-first compile-only canonical
//! 2. **v0.0.25**: Wired runtime composition Index 9 canonical
//! 3. **v0.0.26**: Real `register_agent_did` impl + mock runtime integration tests E2E
//! 4. **v0.0.27**: Runtime API `AgentIdentityApi` declaration + impl runtime → **Phase 2.7 COMPLETE**
//! 5. **v0.1.0** (post Q3 2026 testnet): full integration end-to-end
//!
//! ## Cross-pillar consumers canonical desbloqueados (post-impl)
//!
//! - Trinity (Phanes/Daedalus/Hephaistos): asset registry queries AGI co-author DIDs
//! - Mathi (Pilar 1 AMIS): tier-aware fees + EEG consent via DID resolution
//! - Codex (.odoc + origindocs): author DID canonical academic IP defensible
//! - Atelier (Marihan): Skill Library NFT mint via institutional wallet identity
//! - Ethos (Sussi): credential mint canonical needs human/AGI DID
//! - Ergon (Pilar 2 Noesis): validation cycle attests AGI authorship via DID

#![cfg_attr(not(feature = "std"), no_std)]
#![warn(missing_docs)]

pub use pallet::*;

/// Weights canonical (INTERIM hand-derived DB-aware — ver `weights.rs` §Estado).
pub mod weights;
pub use weights::WeightInfo;

/// Benchmarks canonical (FRAME v2) — solo bajo `runtime-benchmarks`.
#[cfg(feature = "runtime-benchmarks")]
mod benchmarking;

/// Re-export canonical types desde origin-chain-types para consumers.
pub use origin_chain_types::{AgentIdentity, AgentKind, Did};

/// Derive deterministic DID canonical from public_key via BLAKE3 hash.
///
/// Per CHN-7: `did = BLAKE3(public_key || schema_version)`. Garantiza
/// determinismo cross-runtime canonical (Pi 5 + Desktop + M4 Ultra producen
/// el mismo DID para el mismo public_key, Inmutable #16 byte-determinism).
///
/// Schema version actual canonical: `"1.0.0   "` (8-byte ASCII fixed, alineado
/// con ValidationAttestation pattern Phase 2.1).
pub fn derive_did(public_key: &[u8; 32]) -> Did {
    // FIX-3 (V3-H2): KDF domain-separado vía blake3::derive_key (context string
    // como dominio) en vez de un hash ad-hoc concat. Es el patrón KDF canonical de
    // BLAKE3 y previene colisión cross-uso del hash. Inmutable #16 preservado
    // (determinista cross-runtime). ⚠️ Cambia el DID para un mismo public_key vs el
    // esquema previo (BLAKE3(pk || version)) — aceptable pre-mainnet (greenfield).
    let did_bytes = blake3::derive_key("origin-chain/agent-did/v1", public_key);
    origin_chain_types::AssetHash::new(did_bytes)
}

/// Domain tag canonical para la firma de binding del registro de DID (FIX-3 (b),
/// V3-H1 anti-front-running). El registrante prueba control de `public_key`
/// firmando este dominio + el AccountId del caller (`who`).
pub const AGENT_DID_REGISTER_DOMAIN: &[u8] = b"origin-chain/agent-did-register/v1";

/// Construye el mensaje canonical que `public_key` debe firmar para registrar:
/// `AGENT_DID_REGISTER_DOMAIN || who_encoded`. Una sola fuente de verdad
/// compartida entre el verificador on-chain y el firmante (evita divergencia de
/// construcción de mensaje — misma lección que el attestation signing payload).
pub fn agent_did_register_message(who_encoded: &[u8]) -> alloc::vec::Vec<u8> {
    let mut msg =
        alloc::vec::Vec::with_capacity(AGENT_DID_REGISTER_DOMAIN.len() + who_encoded.len());
    msg.extend_from_slice(AGENT_DID_REGISTER_DOMAIN);
    msg.extend_from_slice(who_encoded);
    msg
}

/// Runtime API canonical para cross-pillar consumers + light clients.
///
/// Permite query canonical de agent identity canonical sin necesidad de full
/// node access — light client envía `AccountId` → recibe `Option<AgentIdentity>`
/// canonical con DID + kind + creator + agent_chain canonical.
///
/// Consumers canonical:
/// - Trinity (Phanes): asset gallery render con AGI co-author badge
/// - Mathi AMIS: per-session tier resolution canonical via DID lookup
/// - Codex (.odoc + origindocs): author DID resolution canonical academic IP
/// - Atelier (Marihan): institutional wallet identity verification canonical
/// - Ethos (Sussi): credential issuer DID resolution canonical
///
/// Future Phase 2.8 expansion canonical:
/// - `query_by_did(did) -> Option<AccountId>` (reverse lookup paginated)
/// - `list_agi_agents() -> Vec<(AccountId, AgentIdentity)>` (Origin AGIs canonical)
/// - `list_co_authors(asset_hash) -> Vec<AccountId>` (cross-link Provenance)
sp_api::decl_runtime_apis! {
    /// Agent identity runtime API canonical canonical (Phase 2.7 v0.0.27).
    pub trait AgentIdentityApi {
        /// Query agent identity canonical por AccountId canonical.
        ///
        /// Returns `Some(AgentIdentity)` si registered previamente on-chain,
        /// `None` si nunca registered canonical. Read-only canonical sin
        /// transaction fee canonical (off-chain via RPC).
        fn query_identity(account: origin_chain_types::AccountId) -> Option<origin_chain_types::AgentIdentity>;
    }
}

#[frame_support::pallet]
pub mod pallet {
    use alloc::vec::Vec;
    use frame_support::pallet_prelude::*;
    use frame_system::pallet_prelude::*;
    use origin_chain_types::{AccountId, AgentChain, AgentIdentity, AgentKind, Did};
    use sp_core::ed25519;
    use sp_runtime::traits::SaturatedConversion;
    // Trait de weights en scope para resolver `T::WeightInfo::<method>()`.
    use crate::weights::WeightInfo;

    /// Pallet configuration trait canonical.
    ///
    /// Per CHN-7 + Inmutable #41 + ADR-0057 trait-seam discipline. Scaffold-level
    /// Config canonical: solo RuntimeEvent association. Future canonical fields
    /// post DC ratify (Phase 2.7 DC pending):
    ///
    /// - `MaxAgentChainLen: Get<u32>` (BoundedVec bound canonical)
    /// - Custom origin canonical para Hybrid agent registration (governance)
    /// - Pallet weights canonical desde benchmarking real
    #[pallet::config]
    pub trait Config: frame_system::Config {
        /// Runtime event type canonical wired into `RuntimeEvent` aggregate.
        type RuntimeEvent: From<Event<Self>>
            + IsType<<Self as frame_system::Config>::RuntimeEvent>;

        /// Weight information canonical para los extrinsics de este pallet.
        type WeightInfo: crate::weights::WeightInfo;
    }

    /// Pallet definition canonical.
    ///
    /// v0.0.24 scaffold: storage layout canonical + Config + Events + Errors +
    /// scaffold dispatchable. Real impl `register_agent_did` v0.0.26 next slice.
    /// StorageVersion en código (FIX-2 lifecycle, audit V1-H2/V2-CA2): arranca
    /// en 0 (genesis). Habilita migraciones futuras vía on_chain_storage_version().
    const STORAGE_VERSION: StorageVersion = StorageVersion::new(0);

    #[pallet::pallet]
    #[pallet::storage_version(STORAGE_VERSION)]
    pub struct Pallet<T>(_);

    /// CHN-7 canonical: `Identities<StorageMap<AccountId, AgentIdentity>>` canonical.
    ///
    /// O(1) lookup canonical via Blake2_128Concat hasher (FRAME-native canonical).
    /// Memory canonical ~190 bytes per identity canonical max (MaxEncodedLen).
    #[pallet::storage]
    #[pallet::getter(fn identity_of)]
    pub type Identities<T: Config> =
        StorageMap<_, Blake2_128Concat, T::AccountId, AgentIdentity, OptionQuery>;

    /// Reverse lookup canonical: `DidToAccount<StorageMap<Did, T::AccountId>>`.
    ///
    /// O(1) lookup canonical desde DID → T::AccountId canonical para cross-pillar
    /// consumers (Codex .odoc author resolution, Trinity asset co-author lookup).
    #[pallet::storage]
    #[pallet::getter(fn account_of_did)]
    pub type DidToAccount<T: Config> =
        StorageMap<_, Blake2_128Concat, Did, T::AccountId, OptionQuery>;

    /// Events emisión canonical (CHN-7 + Inmutable #41).
    #[pallet::event]
    #[pallet::generate_deposit(pub(super) fn deposit_event)]
    pub enum Event<T: Config> {
        /// Agent registered canonical on-chain — DID canonical first registration.
        ///
        /// Materializa Inmutable #41 Cross-Species Co-authorship compile-detect.
        AgentRegistered {
            /// T::AccountId del agent registered canonical.
            account: T::AccountId,
            /// DID canonical derived from public_key + schema version.
            did: Did,
            /// AgentKind canonical (Human + AGI + Hybrid).
            kind: AgentKind,
        },
        /// Cross-species lineage bound canonical (Hybrid agent registration).
        ///
        /// Inmutable #41 cross-species explicit canonical — emitted SOLO cuando
        /// `agent_chain` canonical non-empty (Hybrid o collaborative registration).
        AgentBound {
            /// T::AccountId del agent canonical.
            account: T::AccountId,
            /// Number canonical de co-authors en agent_chain.
            co_author_count: u32,
        },
        /// Agent identity updated canonical (provenance_proof binding o agent_chain expansion).
        ///
        /// Phase 2.8 anticipated canonical: futuro update_provenance dispatchable
        /// para academic IP attestation post-registration canonical.
        AgentUpdated {
            /// T::AccountId del agent canonical.
            account: T::AccountId,
        },
    }

    /// Pallet errors canonical.
    #[pallet::error]
    pub enum Error<T> {
        /// CHN-7 canonical: agent canonical already registered en este account.
        AlreadyRegistered,
        /// CHN-7 canonical: DID canonical already registered por diferente account
        /// (collision protection canonical).
        DidAlreadyTaken,
        /// CHN-7 canonical: agent_chain canonical overflow `BoundedVec` bound.
        AgentChainOverflow,
        /// CHN-7 canonical: Hybrid agent requires non-empty agent_chain canonical
        /// (Inmutable #41 cross-species verification).
        HybridRequiresAgentChain,
        /// FIX-3 (V3-H1) DID binding: la firma no verifica — el registrante NO
        /// probó control de `public_key` (anti-front-running). El mensaje firmado
        /// debe ser `AGENT_DID_REGISTER_DOMAIN || who.encode()`, firmado con la
        /// private key de `public_key`.
        InvalidSignature,
    }

    /// Dispatchables canonical (real impl v0.0.26).
    #[pallet::call]
    impl<T: Config> Pallet<T> {
        /// CHN-7 canonical: `register_agent_did` real dispatchable canonical.
        ///
        /// **Real impl v0.0.26**: Full 8-step canonical flow + storage assertions
        /// end-to-end + Inmutable #41 Cross-Species Co-authorship verification
        /// compile-detect.
        ///
        /// Flow canonical 8-step per CHN-7:
        /// 1. `ensure_signed(origin)` canonical
        /// 2. Idempotency check: `!Identities::contains_key(&who)` (no duplicate)
        /// 3. Derive DID canonical via `derive_did(public_key)` BLAKE3
        /// 4. DID collision check: `!DidToAccount::contains_key(&did)` (no collision)
        /// 5. Build `AgentChain` canonical `BoundedVec` (overflow → `AgentChainOverflow`)
        /// 6. Inmutable #41 enforce: Hybrid requires non-empty agent_chain
        /// 7. Insert storage canonical: `Identities` + `DidToAccount`
        /// 8. Emit `AgentRegistered` + `AgentBound` (if cross-species) canonical
        #[pallet::call_index(0)]
        #[pallet::weight(T::WeightInfo::register_agent_did())]
        pub fn register_agent_did(
            origin: OriginFor<T>,
            public_key: [u8; 32],
            kind: AgentKind,
            co_authors_raw: Vec<[u8; 32]>,
            signature: [u8; 64],
        ) -> DispatchResult {
            // Step 1: ensure origin signed canonical
            let who = ensure_signed(origin)?;

            // Step 2: idempotency check canonical (no duplicate registration).
            // Va ANTES del verify de firma para no gastar crypto en un duplicado
            // (la cuenta ya registrada no tiene riesgo de front-running).
            ensure!(
                !Identities::<T>::contains_key(&who),
                Error::<T>::AlreadyRegistered
            );

            // Step 2.5: FIX-3 (V3-H1) DID BINDING — prueba de control de public_key.
            // El registrante presenta una firma Ed25519 (por la private key de
            // public_key) sobre AGENT_DID_REGISTER_DOMAIN || who.encode(). Cierra el
            // front-running: un atacante NO puede registrar un public_key ajeno
            // (no puede producir la firma); el `who` en el mensaje ata la firma a
            // este caller (no replay-able a otra cuenta). Verificación vía host
            // function sp_io::crypto::ed25519_verify (no bloatea el wasm).
            let message = crate::agent_did_register_message(&who.encode());
            let pubkey = ed25519::Public::from_raw(public_key);
            let sig = ed25519::Signature::from_raw(signature);
            ensure!(
                sp_io::crypto::ed25519_verify(&sig, &message, &pubkey),
                Error::<T>::InvalidSignature
            );

            // Step 3: derive DID canonical via blake3::derive_key (FIX-3 V3-H2 domain-sep)
            let did = crate::derive_did(&public_key);

            // Step 4: DID collision check canonical
            ensure!(
                !DidToAccount::<T>::contains_key(did),
                Error::<T>::DidAlreadyTaken
            );

            // Step 5: build AgentChain canonical BoundedVec<AccountId, ConstU32<10>>
            let mut agent_chain = AgentChain::default();
            for raw in co_authors_raw {
                agent_chain
                    .try_push(AccountId::new(raw))
                    .map_err(|_| Error::<T>::AgentChainOverflow)?;
            }

            // Step 6: Inmutable #41 canonical enforce — Hybrid requires non-empty agent_chain
            if matches!(kind, AgentKind::Hybrid) && agent_chain.is_empty() {
                return Err(Error::<T>::HybridRequiresAgentChain.into());
            }

            // Step 7: build AgentIdentity struct + insert storage canonical
            let has_cross_species = !agent_chain.is_empty();
            let co_author_count = agent_chain.len() as u32;
            let creator = AccountId::new(public_key);
            let block_number: u64 = <frame_system::Pallet<T>>::block_number()
                .saturated_into::<u64>();

            let identity = AgentIdentity {
                did,
                kind,
                creator,
                registered_at_block: block_number,
                provenance_proof: None,
                agent_chain,
            };

            Identities::<T>::insert(&who, identity);
            DidToAccount::<T>::insert(did, &who);

            // Step 8: emit events canonical
            Self::deposit_event(Event::AgentRegistered {
                account: who.clone(),
                did,
                kind,
            });

            if has_cross_species {
                Self::deposit_event(Event::AgentBound {
                    account: who,
                    co_author_count,
                });
            }

            Ok(())
        }
    }

    /// Pure helper canonical para Runtime API v0.0.27 consumer.
    impl<T: Config> Pallet<T> {
        /// Query identity canonical sin storage mutation (read-only canonical).
        pub fn query_identity_of(account: &T::AccountId) -> Option<AgentIdentity> {
            Identities::<T>::get(account)
        }
    }
}

extern crate alloc;

// v0.0.26 — Mock runtime canonical + integration tests E2E CHN-7 flow.
// Pattern v0.0.18 (Provenance) + v0.0.22 (Fees) mirror.
#[cfg(test)]
pub mod mock;

#[cfg(test)]
mod tests_integration;

#[cfg(test)]
mod tests {
    use super::*;

    // Compile-time tests canonical scaffold v0.0.24.
    // Mock runtime integration tests canonical = v0.0.26 next slice.

    #[test]
    fn pallet_scaffold_compiles_canonical() {
        // Scaffold compiles canonical — verified by cargo check.
        // Real mock runtime integration tests = v0.0.26 (pattern v0.0.22 mirror).
    }

    #[test]
    fn derive_did_deterministic_canonical() {
        // Inmutable #16 byte-determinism canonical: same public_key → same DID
        let pubkey = [42u8; 32];
        let did1 = derive_did(&pubkey);
        let did2 = derive_did(&pubkey);
        assert_eq!(did1, did2);
    }

    #[test]
    fn derive_did_different_keys_produce_different_dids_canonical() {
        let did_a = derive_did(&[1u8; 32]);
        let did_b = derive_did(&[2u8; 32]);
        assert_ne!(did_a, did_b);
    }

    #[test]
    fn re_export_agent_identity_canonical() {
        // Verify re-exports canonical desde origin-chain-types
        let _kind: AgentKind = AgentKind::AGI;
        let _did_alias: Did = origin_chain_types::AssetHash::new([0u8; 32]);
    }
}
