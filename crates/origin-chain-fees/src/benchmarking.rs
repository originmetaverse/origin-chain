//! # Benchmarks para `pallet-origin-fees` (FRAME v2)
//!
//! Perfiles, política de subsidio y coste adicional del contador L-20.
//! Los benchmarks del contador aíslan las dos consultas de validate/prepare y
//! la escritura adicional en prepare. La extensión de pago ya cobra su base.

#![cfg(feature = "runtime-benchmarks")]

use super::*;
use frame_benchmarking::v2::*;
use frame_system::pallet_prelude::BlockNumberFor;
use frame_system::RawOrigin;

fn preparar_cupo<T: Config>(used: Option<u32>) -> T::AccountId {
    // La cuenta del contador no está en la whitelist: su acceso debe quedar
    // en el registro de lecturas, escrituras y prueba de storage.
    let who = account("l20", 0, 0);
    let now: BlockNumberFor<T> = 41u32.into();
    frame_system::Pallet::<T>::set_block_number(now);
    FreeSubsidyPolicy::<T>::put(SubsidyPolicy {
        version: 2,
        quota: 100,
        window_blocks: 14_400u32.into(),
        anchor: 40u32.into(),
    });
    if let Some(used) = used {
        FreeSubsidyUsage::<T>::insert(
            &who,
            SubsidyUsage {
                version: 2,
                window: 0u32.into(),
                used,
            },
        );
    }
    who
}

fn consultar_y_consumir<T: Config>(who: &T::AccountId) {
    let _ = Pallet::<T>::next_subsidy_use(who).expect("lectura de validate");
    let usage = Pallet::<T>::next_subsidy_use(who)
        .expect("lectura de prepare")
        .expect("queda una oportunidad");
    FreeSubsidyUsage::<T>::insert(who, usage);
}

#[benchmarks]
mod benchmarks {
    use super::*;

    #[benchmark]
    fn set_tier_profile() {
        // Root asigna el TierProfile de una cuenta (insumo del fee unificado #16).
        let who: T::AccountId = whitelisted_caller();

        #[extrinsic_call]
        set_tier_profile(
            RawOrigin::Root,
            who.clone(),
            HardwareTier::Desktop,
            SubscriptionTier::Free,
        );

        // Post-estado: el perfil quedó explícitamente asentado para la cuenta.
        assert!(TierProfiles::<T>::contains_key(&who));
    }

    #[benchmark]
    fn set_subsidy_policy() {
        let _ = preparar_cupo::<T>(Some(100));
        let duration: BlockNumberFor<T> = 7_200u32.into();

        #[extrinsic_call]
        _(RawOrigin::Root, 50, duration);

        let policy = FreeSubsidyPolicy::<T>::get().expect("política actualizada");
        assert_eq!(policy.version, 3);
        assert_eq!(policy.quota, 50);
        assert_eq!(policy.window_blocks, duration);
        let anchor: BlockNumberFor<T> = 41u32.into();
        assert_eq!(policy.anchor, anchor);
    }

    #[benchmark]
    fn quota_new_account() {
        let who = preparar_cupo::<T>(None);
        assert!(!FreeSubsidyUsage::<T>::contains_key(&who));

        #[block]
        {
            consultar_y_consumir::<T>(&who);
        }

        let state = FreeSubsidyUsage::<T>::get(&who).expect("primera oportunidad");
        let window: BlockNumberFor<T> = 0u32.into();
        assert_eq!((state.version, state.window, state.used), (2, window, 1));
    }

    #[benchmark]
    fn quota_last_gift() {
        let who = preparar_cupo::<T>(Some(99));

        #[block]
        {
            consultar_y_consumir::<T>(&who);
        }

        let state = FreeSubsidyUsage::<T>::get(&who).expect("última oportunidad");
        let window: BlockNumberFor<T> = 0u32.into();
        assert_eq!((state.version, state.window, state.used), (2, window, 100));
    }

    #[benchmark]
    fn quota_exhausted() {
        let who = preparar_cupo::<T>(Some(100));

        #[block]
        {
            assert!(Pallet::<T>::next_subsidy_use(&who)
                .expect("validate")
                .is_none());
            assert!(Pallet::<T>::next_subsidy_use(&who)
                .expect("prepare")
                .is_none());
        }

        let state = FreeSubsidyUsage::<T>::get(&who).expect("cupo agotado");
        let window: BlockNumberFor<T> = 0u32.into();
        assert_eq!((state.version, state.window, state.used), (2, window, 100));
    }

    impl_benchmark_test_suite!(Pallet, crate::mock::new_test_ext(), crate::mock::Test);
}
