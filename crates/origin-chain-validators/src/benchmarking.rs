//! Benchmarks de `origin_chain_validators` (FRAME v2), en su peor caso: el conjunto lleno o casi
//! lleno, porque `contains` y `position` recorren la lista.

use super::*;
use alloc::vec::Vec;
use frame_benchmarking::v2::*;
use frame_support::{
    traits::{EnsureOrigin, Get},
    BoundedVec,
};
use parity_scale_codec::Decode;
use sp_runtime::traits::TrailingZeroInput;

fn con_llaves<T: Config>(who: &T::AccountId) {
    let keys = <T as pallet_session::Config>::Keys::decode(&mut TrailingZeroInput::zeroes())
        .expect("unas llaves de ceros decodifican");
    pallet_session::NextKeys::<T>::insert(who, keys);
}

fn llenar<T: Config>(n: u32) -> Vec<T::AccountId> {
    let v: Vec<T::AccountId> = (0..n).map(|i| account("validador", i, 0)).collect();
    for w in &v {
        con_llaves::<T>(w);
    }
    Validators::<T>::put(BoundedVec::try_from(v.clone()).expect("n <= MaxValidators"));
    v
}

#[benchmarks]
mod benchmarks {
    use super::*;

    #[benchmark]
    fn add_validator() -> Result<(), BenchmarkError> {
        llenar::<T>(T::MaxValidators::get() - 1);
        let nuevo: T::AccountId = account("nuevo", 0, 0);
        con_llaves::<T>(&nuevo);
        let origin =
            T::AdminOrigin::try_successful_origin().map_err(|_| BenchmarkError::Weightless)?;

        #[extrinsic_call]
        _(origin as T::RuntimeOrigin, nuevo.clone());

        assert!(Validators::<T>::get().contains(&nuevo));
        assert!(CambioPendiente::<T>::get());
        Ok(())
    }

    #[benchmark]
    fn remove_validator() -> Result<(), BenchmarkError> {
        let v = llenar::<T>(T::MaxValidators::get());
        let ultimo = v.last().expect("MaxValidators >= 1").clone();
        let origin =
            T::AdminOrigin::try_successful_origin().map_err(|_| BenchmarkError::Weightless)?;

        #[extrinsic_call]
        _(origin as T::RuntimeOrigin, ultimo.clone());

        assert!(!Validators::<T>::get().contains(&ultimo));
        Ok(())
    }

    /// El peor caso: la guarda de la finalidad recorre todas sus lecturas y la deja pasar.
    #[benchmark]
    fn forzar_rotacion() -> Result<(), BenchmarkError> {
        let ahora = frame_system::Pallet::<T>::block_number();
        T::Finalidad::peor_caso_libre(ahora);
        assert!(
            !T::Finalidad::ocupada(ahora),
            "el peor caso tiene que dejar rotar"
        );
        let origin =
            T::AdminOrigin::try_successful_origin().map_err(|_| BenchmarkError::Weightless)?;

        #[extrinsic_call]
        _(origin as T::RuntimeOrigin);

        assert!(RotacionForzadaEn::<T>::get().is_some());
        Ok(())
    }

    impl_benchmark_test_suite!(
        Pallet,
        crate::mock::new_test_ext(alloc::vec![1]),
        crate::mock::Test
    );
}
