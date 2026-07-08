//! # Weights para `pallet-origin-emission`
//!
//! ## Estado: INTERIM hand-derived (DB-aware) — pendiente regeneración HW
//!
//! Ver `origin-chain-provenance/src/weights.rs` §Estado. Nota: `set_emission_paused`
//! ya era DB-aware antes de esta migración (usaba `T::DbWeight::get().reads_writes(1,1)`
//! directo — el ÚNICO extrinsic del chain que nunca fue DoS-prone). Aquí se mueve
//! ese mismo cálculo detrás del trait `WeightInfo` por consistencia con los demás
//! pallets + para exponerlo a `benchmark pallet`. `benchmarking.rs` es la fuente
//! de verdad de la forma.

#![allow(unused_parens)]
#![allow(unused_imports)]
#![allow(clippy::unnecessary_cast)]

use core::marker::PhantomData;
use frame_support::{traits::Get, weights::constants::RocksDbWeight, weights::Weight};

/// Trait de weights para los extrinsics de `pallet-origin-emission`.
pub trait WeightInfo {
    /// Peso de `set_emission_paused` (Root) — 1 read (guard no-op) + 1 write.
    fn set_emission_paused() -> Weight;
}

/// Weights parametrizados por el `DbWeight` del runtime.
pub struct SubstrateWeight<T>(PhantomData<T>);

impl<T: frame_system::Config> WeightInfo for SubstrateWeight<T> {
    fn set_emission_paused() -> Weight {
        // ensure_root + get(EmissionPaused) [guard no-op] + put(EmissionPaused).
        T::DbWeight::get().reads_writes(1, 1)
    }
}

/// Impl no-op para mocks / tests.
impl WeightInfo for () {
    fn set_emission_paused() -> Weight {
        RocksDbWeight::get().reads_writes(1, 1)
    }
}
