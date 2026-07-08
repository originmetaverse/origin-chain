//! # Weights para `pallet-agent-identity`
//!
//! ## Estado: INTERIM hand-derived (DB-aware, DoS-safe) — pendiente regeneración HW
//!
//! Ver `origin-chain-provenance/src/weights.rs` §Estado para el racional completo.
//! Números conservadores DB-aware vía `T::DbWeight` (cierran el DoS de proof_size=0
//! del placeholder); `benchmarking.rs` es la fuente de verdad de la forma.

#![allow(unused_parens)]
#![allow(unused_imports)]
#![allow(clippy::unnecessary_cast)]

use core::marker::PhantomData;
use frame_support::{traits::Get, weights::constants::RocksDbWeight, weights::Weight};

/// Trait de weights para los extrinsics de `pallet-agent-identity`.
pub trait WeightInfo {
    /// Peso de `register_agent_did` — 2-3 reads + verify Ed25519 + derive_did + 2 writes.
    fn register_agent_did() -> Weight;
}

/// Weights parametrizados por el `DbWeight` del runtime.
pub struct SubstrateWeight<T>(PhantomData<T>);

impl<T: frame_system::Config> WeightInfo for SubstrateWeight<T> {
    fn register_agent_did() -> Weight {
        // Compute: Ed25519 verify (dominante) + derive_did (BLAKE3) + decode +
        // build BoundedVec agent_chain. Storage: contains_key(Identities) +
        // contains_key(DidToAccount) + block_number = 3 reads; insert(Identities)
        // + insert(DidToAccount) = 2 writes.
        Weight::from_parts(50_000_000, 0)
            .saturating_add(T::DbWeight::get().reads(3_u64))
            .saturating_add(T::DbWeight::get().writes(2_u64))
    }
}

/// Impl no-op para mocks / tests.
impl WeightInfo for () {
    fn register_agent_did() -> Weight {
        Weight::from_parts(50_000_000, 0)
            .saturating_add(RocksDbWeight::get().reads(3_u64))
            .saturating_add(RocksDbWeight::get().writes(2_u64))
    }
}
