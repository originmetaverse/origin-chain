//! Pesos de `origin_chain_validators`.
//!
//! El trait y la implementación `()` (cero) para el mock. Los pesos que cobra el runtime salen
//! del banco de referencia (frame-omni-bencher en la Raspberry Pi 5) y se escriben aquí como
//! `SubstrateWeight`: NUNCA a mano. Un test del runtime reprueba si el runtime cobra cero.

#![allow(unused_parens)]
#![allow(unused_imports)]

use core::marker::PhantomData;
use frame_support::{
    traits::Get,
    weights::{constants::RocksDbWeight, Weight},
};

/// Lo que cuesta cada llamada del pallet.
pub trait WeightInfo {
    fn add_validator() -> Weight;
    fn remove_validator() -> Weight;
    fn forzar_rotacion() -> Weight;
}

/// Sólo para pruebas: todo cuesta cero.
impl WeightInfo for () {
    fn add_validator() -> Weight {
        Weight::zero()
    }
    fn remove_validator() -> Weight {
        Weight::zero()
    }
    fn forzar_rotacion() -> Weight {
        Weight::zero()
    }
}
