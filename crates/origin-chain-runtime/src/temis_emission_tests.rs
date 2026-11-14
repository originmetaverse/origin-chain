//! Conservación del reparto con ED y autor Aura del runtime real, sin nodo.

use frame_support::traits::fungible::{Inspect, Mutate};
use frame_support::traits::{FindAuthor, Hooks};
use frame_support::{assert_noop, assert_ok};
use parity_scale_codec::Encode;
use sp_runtime::BuildStorage;

fn estado() -> sp_io::TestExternalities {
    let s = crate::genesis_config_presets::development_config_genesis()
        .build_storage()
        .expect("génesis dev");
    s.into()
}

fn preparar(pool: u128) -> [crate::ChainAccountId; 4] {
    crate::System::set_block_number(1);
    crate::System::deposit_log(sp_runtime::DigestItem::PreRuntime(
        sp_consensus_aura::AURA_ENGINE_ID,
        sp_consensus_aura::Slot::from(0u64).encode(),
    ));
    let autor = crate::genesis_config_presets::development_config_genesis()
        .sudo
        .key
        .expect("Alice");
    let digest = crate::System::digest();
    let encontrado = <<crate::Runtime as origin_chain_emission::Config>::FindAuthor as FindAuthor<_>>::find_author(
        digest.logs.iter().filter_map(|d| d.as_pre_runtime()));
    assert_eq!(
        encontrado,
        Some(autor.clone()),
        "el instrumento encuentra el autor Aura real"
    );
    let cuentas = [
        crate::Emission::ecosystem_account(),
        autor,
        crate::Emission::treasury_account(),
        crate::Emission::subsidy_account(),
    ];
    <crate::Balances as Mutate<_>>::set_balance(&cuentas[0], pool);
    for c in &cuentas[1..] {
        <crate::Balances as Mutate<_>>::set_balance(c, 100 * crate::configs::OGC);
    }
    cuentas
}

fn saldos(c: &[crate::ChainAccountId; 4]) -> [u128; 4] {
    core::array::from_fn(|i| <crate::Balances as Inspect<_>>::balance(&c[i]))
}

/// El canal del consumidor (Charon): un indexador o un wallet que reconstruye
/// los saldos sumando los eventos de Balances del bloque. Lo que mueve el
/// reparto tiene que verse UNA vez: si un mismo pago sale como `Deposit` y
/// además como `Transfer`, el indexador lo cuenta dos veces.
fn movido_segun_los_eventos(c: &[crate::ChainAccountId; 4]) -> [i128; 4] {
    use pallet_balances::Event as B;
    let mut d = [0i128; 4];
    let mut sumar = |quien: &crate::ChainAccountId, cuanto: u128, signo: i128| {
        if let Some(i) = c.iter().position(|x| x == quien) {
            d[i] += signo * cuanto as i128;
        }
    };
    for e in crate::System::events() {
        if let crate::RuntimeEvent::Balances(ev) = e.event {
            match ev {
                B::Transfer { from, to, amount } => {
                    sumar(&from, amount, -1);
                    sumar(&to, amount, 1);
                }
                B::Deposit { who, amount } | B::Minted { who, amount } => sumar(&who, amount, 1),
                B::Withdraw { who, amount } | B::Burned { who, amount } => sumar(&who, amount, -1),
                B::DustLost { account, amount } => sumar(&account, amount, -1),
                _ => {}
            }
        }
    }
    d
}

fn cuadran_los_eventos(c: &[crate::ChainAccountId; 4], pre: [u128; 4], post: [u128; 4], que: &str) {
    let real: [i128; 4] = core::array::from_fn(|i| post[i] as i128 - pre[i] as i128);
    assert_eq!(
        movido_segun_los_eventos(c),
        real,
        "{que}: los eventos de Balances reconstruyen [pool, autor, tesoro, subsidio]"
    );
}

fn remanente(inicial: u128) {
    let c = preparar(inicial);
    let antes = saldos(&c);
    let emision = <crate::Balances as Inspect<_>>::total_issuance();
    let cap = crate::configs::EmissionBlockReward::get();
    for n in 1..=3 {
        crate::System::set_block_number(n);
        crate::System::reset_events();
        let pre = saldos(&c);
        let acumulado = crate::Emission::total_emitted();
        <crate::Emission as Hooks<crate::BlockNumber>>::on_initialize(n);
        let post = saldos(&c);
        cuadran_los_eventos(&c, pre, post, "remanente");
        let entregado: u128 = (1..4).map(|i| post[i] - pre[i]).sum();
        assert_eq!(
            <crate::Balances as Inspect<_>>::total_issuance(),
            emision,
            "el reparto no quema polvo del pool"
        );
        assert_eq!(
            pre[0] - post[0],
            entregado,
            "todo lo que sale llega a un destinatario"
        );
        assert_eq!(crate::Emission::total_emitted() - acumulado, entregado);
        assert!(
            entregado <= cap,
            "no se eleva el máximo por bloque para absorber polvo"
        );
    }
    assert_eq!(saldos(&c)[0], 0, "el remanente entregable termina de salir");
    assert_eq!(crate::Emission::total_emitted(), inicial);
    let despues = saldos(&c);
    assert_eq!((1..4).map(|i| despues[i] - antes[i]).sum::<u128>(), inicial);
}

#[test]
fn el_reparto_final_menor_que_un_reward_no_quema_polvo() {
    estado().execute_with(|| {
        let ed = <crate::Balances as Inspect<_>>::minimum_balance();
        assert!(ed > 10);
        remanente(ed + ed / 5);
    });
}

#[test]
fn un_reward_mas_un_resto_menor_que_ed_se_libera_sin_quema() {
    estado().execute_with(|| {
        let ed = <crate::Balances as Inspect<_>>::minimum_balance();
        remanente(crate::configs::EmissionBlockReward::get() + ed / 2);
    });
}

#[test]
fn fronteras_de_ed_y_del_reward_conservan_el_reparto() {
    let ed = <crate::Balances as Inspect<_>>::minimum_balance();
    let r = crate::configs::EmissionBlockReward::get();
    for saldo in [
        ed,
        ed + 1,
        10 * ed - 1,
        r - ed / 2,
        r,
        r + 1,
        r + ed - 1,
        2 * r + ed / 2,
    ] {
        estado().execute_with(|| remanente(saldo));
    }
}

#[test]
fn miles_de_bloques_agotan_el_pool_sin_acunar_ni_perder_saldo() {
    estado().execute_with(|| {
        let r = crate::configs::EmissionBlockReward::get();
        let ed = <crate::Balances as Inspect<_>>::minimum_balance();
        let inicial = 4_096 * r + ed / 2;
        let c = preparar(inicial);
        let antes = saldos(&c);
        let issuance = <crate::Balances as Inspect<_>>::total_issuance();
        for n in 1..=4_100 {
            crate::System::set_block_number(n);
            crate::System::reset_events();
            let pre = saldos(&c);
            let emitido = crate::Emission::total_emitted();
            <crate::Emission as Hooks<crate::BlockNumber>>::on_initialize(n);
            let post = saldos(&c);
            cuadran_los_eventos(&c, pre, post, "miles de bloques");
            let entregado: u128 = (1..4).map(|i| post[i] - pre[i]).sum();
            assert_eq!(
                <crate::Balances as Inspect<_>>::total_issuance(),
                issuance,
                "bloque {n}"
            );
            assert_eq!(
                pre[0] - post[0],
                entregado,
                "bloque {n}: conservación del pool"
            );
            assert_eq!(
                crate::Emission::total_emitted() - emitido,
                entregado,
                "bloque {n}: ledger"
            );
            assert!(entregado <= r && crate::Emission::total_emitted() <= inicial);
        }
        assert_eq!(saldos(&c)[0], 0);
        assert_eq!(crate::Emission::total_emitted(), inicial);
        assert_eq!(
            (1..4).map(|i| saldos(&c)[i] - antes[i]).sum::<u128>(),
            inicial
        );
        assert!(crate::Emission::depletion_announced());
    });
}

#[test]
fn pausa_y_ausencia_de_autor_no_mueven_dinero() {
    estado().execute_with(|| {
        let c = preparar(100 * crate::configs::OGC);
        let antes = saldos(&c);
        assert_noop!(
            crate::Emission::set_emission_paused(crate::RuntimeOrigin::signed(c[1].clone()), true),
            sp_runtime::DispatchError::BadOrigin
        );
        assert_ok!(crate::Emission::set_emission_paused(
            crate::RuntimeOrigin::root(),
            true
        ));
        <crate::Emission as Hooks<crate::BlockNumber>>::on_initialize(1);
        assert_eq!(saldos(&c), antes);
        assert_eq!(crate::Emission::total_emitted(), 0);
        assert_ok!(crate::Emission::set_emission_paused(
            crate::RuntimeOrigin::root(),
            false
        ));
        crate::System::initialize(&2, &Default::default(), &Default::default());
        <crate::Emission as Hooks<crate::BlockNumber>>::on_initialize(2);
        assert_eq!(saldos(&c), antes);
        assert_eq!(crate::Emission::total_emitted(), 0);
    });
}

#[test]
fn si_no_cabe_devolver_una_fraccion_se_revierte_todo_el_reparto() {
    estado().execute_with(|| {
        let ed = <crate::Balances as Inspect<_>>::minimum_balance();
        let c = preparar(ed + ed / 5);
        for cuenta in &c[2..] {
            <crate::Balances as Mutate<_>>::set_balance(cuenta, 0);
        }
        let antes = saldos(&c);
        let issuance = <crate::Balances as Inspect<_>>::total_issuance();
        crate::System::reset_events();
        <crate::Emission as Hooks<crate::BlockNumber>>::on_initialize(1);
        assert_eq!(
            saldos(&c),
            antes,
            "ni el autor cobra si la devolución perdería polvo"
        );
        assert_eq!(<crate::Balances as Inspect<_>>::total_issuance(), issuance);
        assert_eq!(crate::Emission::total_emitted(), 0);
        cuadran_los_eventos(&c, antes, saldos(&c), "revertido");
        assert!(!crate::System::events().iter().any(|e| matches!(
            e.event,
            crate::RuntimeEvent::Balances(pallet_balances::Event::Transfer { .. })
        )));
        crate::System::assert_has_event(crate::RuntimeEvent::Emission(
            origin_chain_emission::Event::BlockRewardDeferred {
                reward: ed + ed / 5,
            },
        ));
    });
}

#[test]
fn las_fracciones_no_entregables_vuelven_al_pool_y_se_pueden_reintentar() {
    estado().execute_with(|| {
        let ed = <crate::Balances as Inspect<_>>::minimum_balance();
        let c = preparar(4 * ed);
        for cuenta in &c[2..] {
            <crate::Balances as Mutate<_>>::set_balance(cuenta, 0);
        }
        let antes = saldos(&c);
        let issuance = <crate::Balances as Inspect<_>>::total_issuance();
        crate::System::reset_events();
        <crate::Emission as Hooks<crate::BlockNumber>>::on_initialize(1);
        cuadran_los_eventos(&c, antes, saldos(&c), "devolución parcial");
        let a = 4 * ed * crate::configs::EmissionAuthorShareBps::get() as u128 / 10_000;
        let t = 4 * ed * crate::configs::EmissionTreasuryShareBps::get() as u128 / 10_000;
        assert!(
            a >= ed && t < ed && 4 * ed - a - t < ed,
            "el escenario requiere autor entregable y otras dos fracciones bajo ED"
        );
        assert_eq!(saldos(&c), [4 * ed - a, antes[1] + a, 0, 0]);
        assert_eq!(crate::Emission::total_emitted(), a);
        assert_eq!(<crate::Balances as Inspect<_>>::total_issuance(), issuance);
        // La devolución ya no cabe por debajo de ED: otro intento no pierde saldo.
        let retenido = saldos(&c);
        <crate::Emission as Hooks<crate::BlockNumber>>::on_initialize(2);
        assert_eq!(saldos(&c), retenido);
        // Fondear los destinos es preparación del ensayo, no emisión. Luego sí se entrega.
        for cuenta in &c[2..] {
            <crate::Balances as Mutate<_>>::set_balance(cuenta, ed);
        }
        let issuance = <crate::Balances as Inspect<_>>::total_issuance();
        let pre = saldos(&c);
        crate::System::reset_events();
        <crate::Emission as Hooks<crate::BlockNumber>>::on_initialize(3);
        cuadran_los_eventos(&c, pre, saldos(&c), "reintento");
        assert_eq!(saldos(&c)[0], 0);
        assert_eq!(crate::Emission::total_emitted(), 4 * ed);
        assert_eq!(<crate::Balances as Inspect<_>>::total_issuance(), issuance);
    });
}

#[test]
fn los_eventos_de_balances_registran_lo_entregado_una_sola_vez() {
    estado().execute_with(|| {
        let c = preparar(100 * crate::configs::OGC);
        let antes = saldos(&c);
        crate::System::reset_events();
        <crate::Emission as Hooks<crate::BlockNumber>>::on_initialize(1);
        let despues = saldos(&c);
        let reward = crate::configs::EmissionBlockReward::get();
        let a = reward * crate::configs::EmissionAuthorShareBps::get() as u128 / 10_000;
        let t = reward * crate::configs::EmissionTreasuryShareBps::get() as u128 / 10_000;
        assert_eq!(
            [
                despues[1] - antes[1],
                despues[2] - antes[2],
                despues[3] - antes[3]
            ],
            [a, t, reward - a - t],
            "se conservan las proporciones configuradas"
        );
        // Charon: los de `Balanced`, en orden, y ningún `Transfer` que los duplique.
        use pallet_balances::Event as B;
        let de_balances: alloc::vec::Vec<_> = crate::System::events()
            .into_iter()
            .filter_map(|e| match e.event {
                crate::RuntimeEvent::Balances(ev) => Some(ev),
                _ => None,
            })
            .collect();
        assert_eq!(
            de_balances,
            alloc::vec![
                B::Withdraw {
                    who: c[0].clone(),
                    amount: reward
                },
                B::Deposit {
                    who: c[1].clone(),
                    amount: a
                },
                B::Deposit {
                    who: c[2].clone(),
                    amount: t
                },
                B::Deposit {
                    who: c[3].clone(),
                    amount: reward - a - t
                },
            ],
            "un retiro del pool y un depósito por destinatario"
        );
        cuadran_los_eventos(&c, antes, despues, "reparto normal");
        crate::System::assert_has_event(crate::RuntimeEvent::Emission(
            origin_chain_emission::Event::BlockRewardReleased {
                author: c[1].clone(),
                author_amount: despues[1] - antes[1],
                treasury_amount: despues[2] - antes[2],
                subsidy_amount: despues[3] - antes[3],
            },
        ));
    });
}

#[test]
fn el_autor_que_es_el_pool_no_registra_un_pago_ficticio() {
    estado().execute_with(|| {
        let c = preparar(100 * crate::configs::OGC);
        pallet_session::Validators::<crate::Runtime>::put(alloc::vec![c[0].clone()]);
        let antes = saldos(&c);
        let r = crate::configs::EmissionBlockReward::get();
        let a = r * crate::configs::EmissionAuthorShareBps::get() as u128 / 10_000;
        <crate::Emission as Hooks<crate::BlockNumber>>::on_initialize(1);
        assert_eq!(antes[0] - saldos(&c)[0], r - a);
        assert_eq!(
            crate::Emission::total_emitted(),
            r - a,
            "una transferencia a la misma fuente no es dinero liberado"
        );
    });
}

#[test]
fn un_pool_con_saldo_congelado_no_libera_lo_que_no_puede_gastar() {
    use frame_support::traits::fungible::MutateFreeze;
    estado().execute_with(|| {
        let ed = <crate::Balances as Inspect<_>>::minimum_balance();
        let c = preparar(4 * ed);
        let razon: crate::RuntimeFreezeReason =
            origin_chain_governance::FreezeReason::GovernanceVote.into();
        assert_ok!(<crate::Balances as MutateFreeze<_>>::set_freeze(
            &razon,
            &c[0],
            3 * ed
        ));
        let issuance = <crate::Balances as Inspect<_>>::total_issuance();
        <crate::Emission as Hooks<crate::BlockNumber>>::on_initialize(1);
        assert!(saldos(&c)[0] >= 3 * ed);
        assert_eq!(<crate::Balances as Inspect<_>>::total_issuance(), issuance);
        assert_eq!(4 * ed - saldos(&c)[0], crate::Emission::total_emitted());
    });
}
