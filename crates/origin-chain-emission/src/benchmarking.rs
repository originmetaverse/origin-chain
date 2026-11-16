//! # Benchmarks para `pallet-origin-emission` (FRAME v2)
//!
//! Fuente de verdad de la forma del weight de `set_emission_paused` (kill-switch de governance) y
//! del HOOK `on_initialize`, que libera la recompensa de cada bloque. Verificados por
//! `impl_benchmark_test_suite!` en el mock (`cargo test -p origin-chain-emission --features
//! runtime-benchmarks`). Números canónicos gated por HW/omni-bencher (ver `weights.rs`).
//!
//! ## El hook, camino por camino (la matriz de Temis, 13-nov)
//!
//! Qué camino toma el hook depende del pool y de si hay autor, así que cada uno se mide aparte y
//! el hook cobra el máximo de los caminos con autor ([`Pallet::peso_con_autor`]). Cada benchmark
//! comprueba al final que de verdad tomó su camino: un benchmark que mide otro camino del que
//! dice es una certificación falsa con números exactos.
//!
//! El peor caso de cada uno: el tesoro y el subsidio sin crear (cada entrega crea su cuenta) y el
//! autor ya existente, como en la red, donde el autor es un validador con saldo. Las cantidades
//! se expresan en el depósito existencial (`ed`) y la recompensa (`r`) del runtime que se mide,
//! para que el camino sea el mismo en el mock y en el runtime real.

#![cfg(feature = "runtime-benchmarks")]

use super::*;
use crate::BenchmarkHelper;
use frame_benchmarking::v2::*;
use frame_support::traits::fungible::{Inspect, Mutate};
use frame_support::traits::{Get, Hooks};
use frame_system::RawOrigin;

fn ed<T: Config>() -> u128 {
    T::Currency::minimum_balance()
}

fn r<T: Config>() -> u128 {
    T::BlockReward::get()
}

fn pool<T: Config>() -> T::AccountId {
    Pallet::<T>::ecosystem_account()
}

fn saldo_pool<T: Config>() -> u128 {
    T::Currency::balance(&pool::<T>())
}

/// El reparto de `cantidad` en (autor, tesoro, subsidio), como lo hace `release`.
fn partes<T: Config>(cantidad: u128) -> (u128, u128, u128) {
    let a = cantidad.saturating_mul(T::AuthorShareBps::get() as u128) / 10_000;
    let t = cantidad.saturating_mul(T::TreasuryShareBps::get() as u128) / 10_000;
    (a, t, cantidad - a - t)
}

/// Deja el pool con `cantidad` exacta (0 = la cuenta no existe), el tesoro y el subsidio sin
/// crear, el autor con saldo y el agotamiento sin anunciar. Devuelve el autor.
fn preparar<T: Config>(cantidad: u128) -> T::AccountId {
    let autor = T::BenchmarkHelper::preparar_autor();
    let _ = T::Currency::set_balance(&Pallet::<T>::treasury_account(), 0);
    let _ = T::Currency::set_balance(&Pallet::<T>::subsidy_account(), 0);
    let _ = T::Currency::set_balance(&pool::<T>(), cantidad);
    if T::Currency::balance(&autor) < ed::<T>() {
        let _ = T::Currency::set_balance(&autor, ed::<T>());
    }
    DepletionAnnounced::<T>::kill();
    assert_eq!(
        saldo_pool::<T>(),
        cantidad,
        "preparar: el pool no quedó con lo pedido"
    );
    autor
}

#[benchmarks]
mod benchmarks {
    use super::*;

    #[benchmark]
    fn set_emission_paused() {
        // `EmissionPaused` arranca en `false` (default); pausar (`true`) es un
        // cambio real → pasa el guard anti-no-op del extrinsic.
        #[extrinsic_call]
        set_emission_paused(RawOrigin::Root, true);

        // Post-estado: la emisión quedó pausada.
        assert!(EmissionPaused::<T>::get());
    }

    /// La emisión pausada: una lectura y se vuelve.
    #[benchmark]
    fn on_initialize_pausado() {
        preparar::<T>(100 * r::<T>());
        EmissionPaused::<T>::put(true);
        let antes = TotalEmitted::<T>::get();
        let n = frame_system::Pallet::<T>::block_number();

        #[block]
        {
            Pallet::<T>::on_initialize(n);
        }

        assert_eq!(TotalEmitted::<T>::get(), antes, "pausado: no libera");
        assert_eq!(saldo_pool::<T>(), 100 * r::<T>());
    }

    /// Sin autor (un bloque sin pre-digest): lee el digest y no libera.
    #[benchmark]
    fn on_initialize_sin_autor() {
        let _ = T::Currency::set_balance(&pool::<T>(), 100 * r::<T>());
        T::BenchmarkHelper::sin_autor();
        let antes = TotalEmitted::<T>::get();
        let n = frame_system::Pallet::<T>::block_number();

        #[block]
        {
            Pallet::<T>::on_initialize(n);
        }

        assert_eq!(TotalEmitted::<T>::get(), antes, "sin autor: no libera");
        assert_eq!(saldo_pool::<T>(), 100 * r::<T>());
    }

    /// Normal: el pool cubre la recompensa entera y se reparte en tres.
    #[benchmark]
    fn on_initialize_normal() {
        let inicial = 100 * r::<T>() + ed::<T>();
        preparar::<T>(inicial);
        let antes = TotalEmitted::<T>::get();
        let n = frame_system::Pallet::<T>::block_number();

        #[block]
        {
            Pallet::<T>::on_initialize(n);
        }

        assert_eq!(
            TotalEmitted::<T>::get() - antes,
            r::<T>(),
            "normal: libera la recompensa entera"
        );
        assert_eq!(saldo_pool::<T>(), inicial - r::<T>());
        assert!(!DepletionAnnounced::<T>::get());
    }

    /// La cola que conserva el ED: el pool tiene algo más que una recompensa, pero no una
    /// recompensa más su ED. Libera lo que deja el ED en el pool, sin destruir polvo.
    #[benchmark]
    fn on_initialize_cola() {
        let inicial = r::<T>() + ed::<T>() / 2;
        preparar::<T>(inicial);
        let antes = TotalEmitted::<T>::get();
        let n = frame_system::Pallet::<T>::block_number();

        #[block]
        {
            Pallet::<T>::on_initialize(n);
        }

        assert_eq!(
            saldo_pool::<T>(),
            ed::<T>(),
            "cola: el pool conserva exactamente su ED"
        );
        assert_eq!(TotalEmitted::<T>::get() - antes, inicial - ed::<T>());
    }

    /// El agotamiento: el pool no cubre una recompensa, se libera entero, la cuenta muere y se
    /// anuncia el agotamiento.
    #[benchmark]
    fn on_initialize_agota() {
        let inicial = r::<T>() / 2;
        preparar::<T>(inicial);
        let antes = TotalEmitted::<T>::get();
        let n = frame_system::Pallet::<T>::block_number();

        #[block]
        {
            Pallet::<T>::on_initialize(n);
        }

        assert_eq!(saldo_pool::<T>(), 0, "agota: el pool se libera entero");
        assert_eq!(TotalEmitted::<T>::get() - antes, inicial);
        assert!(DepletionAnnounced::<T>::get(), "agota: se anuncia");
    }

    /// La devolución parcial: el pool se agota, dos de las tres partes no llegan a un ED para
    /// crear su cuenta y vuelven, y la vuelta basta para recrear el pool.
    #[benchmark]
    fn on_initialize_devolucion() {
        let inicial = 9 * ed::<T>() / 2;
        // Las precondiciones del camino, en el runtime que se mide: el pool no cubre una
        // recompensa (se libera entero y muere), el tesoro y el subsidio no llegan a un ED (vuelven)
        // y lo que vuelve sí llega (recrea el pool).
        let (a, t, s) = partes::<T>(inicial);
        assert!(inicial <= r::<T>(), "devolución: el pool debe agotarse");
        assert!(
            t < ed::<T>() && s < ed::<T>(),
            "devolución: dos partes bajo el ED"
        );
        assert!(
            t + s >= ed::<T>(),
            "devolución: lo que vuelve recrea el pool"
        );
        preparar::<T>(inicial);
        let antes = TotalEmitted::<T>::get();
        let n = frame_system::Pallet::<T>::block_number();

        #[block]
        {
            Pallet::<T>::on_initialize(n);
        }

        // Importes EXACTOS: una trayectoria que conservara el ED del pool (retirar menos y repartir
        // otra cosa) también conserva y también deja el pool vivo, y pasaría unas postcondiciones
        // laxas (Temis, 16-nov). Con los importes exactos, no.
        assert_eq!(
            TotalEmitted::<T>::get() - antes,
            a,
            "devolución: llega al autor su parte, exacta"
        );
        assert_eq!(
            saldo_pool::<T>(),
            t + s,
            "devolución: el pool renace con lo devuelto, exacto"
        );
        assert!(DepletionAnnounced::<T>::get());
    }

    /// El rollback entero: el pool se agota, lo que vuelve no llega a un ED y no cabe en el pool
    /// muerto, así que se revierte todo el reparto y se aplaza.
    #[benchmark]
    fn on_initialize_rollback() {
        let inicial = 3 * ed::<T>();
        // Precondiciones: el pool se agota y muere, el tesoro y el subsidio no llegan a un ED, y lo
        // que vuelve tampoco, así que no cabe en el pool muerto y todo se revierte.
        let (_, t, s) = partes::<T>(inicial);
        assert!(inicial <= r::<T>(), "rollback: el pool debe agotarse");
        assert!(
            t < ed::<T>() && s < ed::<T>(),
            "rollback: dos partes bajo el ED"
        );
        assert!(
            t + s < ed::<T>(),
            "rollback: lo que vuelve no recrea el pool"
        );
        preparar::<T>(inicial);
        let antes = TotalEmitted::<T>::get();
        let n = frame_system::Pallet::<T>::block_number();

        #[block]
        {
            Pallet::<T>::on_initialize(n);
        }

        assert_eq!(
            saldo_pool::<T>(),
            inicial,
            "rollback: el pool queda como estaba"
        );
        assert_eq!(TotalEmitted::<T>::get(), antes, "rollback: no libera nada");
        assert!(
            DepletionAnnounced::<T>::get(),
            "rollback: el anuncio va fuera de la capa"
        );
    }

    /// El pool vacío: no hay nada que liberar; sólo se anuncia el agotamiento.
    #[benchmark]
    fn on_initialize_pool_vacio() {
        preparar::<T>(0);
        let antes = TotalEmitted::<T>::get();
        let n = frame_system::Pallet::<T>::block_number();

        #[block]
        {
            Pallet::<T>::on_initialize(n);
        }

        assert_eq!(TotalEmitted::<T>::get(), antes);
        assert!(DepletionAnnounced::<T>::get(), "pool vacío: se anuncia");
    }

    impl_benchmark_test_suite!(Pallet, crate::mock::new_test_ext(), crate::mock::Test);
}
