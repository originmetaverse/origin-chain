//! # Tests E2E del `OriginFeeAdapter` — FIX-6 Stage 2a (V2-CA3 cerrado)
//!
//! Ejercitan el fee-path VIVO contra balances reales en el mock runtime:
//! withdraw con subsidio del pool `og/subsy`, refund post-dispatch, entitlement
//! blocked en el tx-pool, tier profiles on-chain, tip passthrough.

#![cfg(test)]

use crate::mock::*;
use crate::pallet::TierProfile;
use crate::{FreeSubsidyUsage, SubsidyUsage, ENTITLEMENT_BLOCKED_TX_CODE};
use frame_support::dispatch::{DispatchInfo, PostDispatchInfo};
use frame_support::traits::fungible::Inspect;
use frame_support::{assert_noop, assert_ok};
use origin_chain_types::{ChainAction, HardwareTier, SubscriptionTier};
use pallet_transaction_payment::OnChargeTransaction;
use sp_runtime::transaction_validity::{InvalidTransaction, TransactionValidityError};

type Adapter = MockFeeAdapter;
type Li = <Adapter as OnChargeTransaction<Test>>::LiquidityInfo;

/// Wrapper cualificado — el trait es genérico sobre T (E0283 sin esto).
fn withdraw(
    who: &sp_runtime::AccountId32,
    call: &RuntimeCall,
    fee: u128,
    tip: u128,
) -> Result<Li, TransactionValidityError> {
    <Adapter as OnChargeTransaction<Test>>::withdraw_fee(who, call, &info(), fee, tip)
}

fn can_withdraw(
    who: &sp_runtime::AccountId32,
    call: &RuntimeCall,
    fee: u128,
    tip: u128,
) -> Result<(), TransactionValidityError> {
    <Adapter as OnChargeTransaction<Test>>::can_withdraw_fee(who, call, &info(), fee, tip)
}

fn settle(
    who: &sp_runtime::AccountId32,
    corrected_fee: u128,
    tip: u128,
    li: Li,
) -> Result<(), TransactionValidityError> {
    <Adapter as OnChargeTransaction<Test>>::correct_and_deposit_fee(
        who,
        &info(),
        &post_info(),
        corrected_fee,
        tip,
        li,
    )
}

fn info() -> DispatchInfo {
    DispatchInfo::default()
}

fn post_info() -> PostDispatchInfo {
    PostDispatchInfo::default()
}

fn balance_of(who: &sp_runtime::AccountId32) -> u128 {
    <Balances as Inspect<_>>::balance(who)
}

fn write_call() -> RuntimeCall {
    // remark → fallback Write en el MockClassifier
    RuntimeCall::System(frame_system::Call::remark { remark: alloc::vec![] })
}

fn transfer_call() -> RuntimeCall {
    RuntimeCall::Balances(pallet_balances::Call::transfer_keep_alive {
        dest: bob_account(),
        value: 1,
    })
}

fn compute_call() -> RuntimeCall {
    // remark_with_event → Compute (mapping artificial del mock)
    RuntimeCall::System(frame_system::Call::remark_with_event { remark: alloc::vec![] })
}

fn set_profile(who: sp_runtime::AccountId32, hw: HardwareTier, sub: SubscriptionTier) {
    assert_ok!(Fees::set_tier_profile(RuntimeOrigin::root(), who, hw, sub));
}

// ─── Tier profiles on-chain ──────────────────────────────────────────

#[test]
fn default_profile_es_desktop_free_conservador() {
    new_test_ext().execute_with(|| {
        let profile = Fees::tier_profile(alice_account());
        assert_eq!(
            profile,
            TierProfile {
                hw: HardwareTier::Desktop,
                sub: SubscriptionTier::Free
            },
            "default conservador: nadie entra al subsidio fuerte sin Root"
        );
    });
}

#[test]
fn query_fee_for_account_usa_el_tier_profile_real_on_chain() {
    new_test_ext().execute_with(|| {
        let base = 1_000u64;
        let action = origin_chain_types::ChainAction::Write;

        // Sin perfil asignado → default conservador Desktop+Free (igual que
        // query_fee con Desktop+Free, NO caller-supplied).
        let default_fee =
            Fees::query_fee(action, base, HardwareTier::Desktop, SubscriptionTier::Free);
        assert_eq!(
            Fees::query_fee_for_account(action, base, &alice_account()),
            default_fee,
            "account sin perfil usa el default Desktop+Free"
        );

        // Con perfil EmbeddedArm+Free → query_fee_for_account refleja el piso #16
        // (subsidy alta), distinto del default Desktop.
        set_profile(
            alice_account(),
            HardwareTier::EmbeddedArm,
            SubscriptionTier::Free,
        );
        let arm_fee =
            Fees::query_fee(action, base, HardwareTier::EmbeddedArm, SubscriptionTier::Free);
        assert_eq!(
            Fees::query_fee_for_account(action, base, &alice_account()),
            arm_fee,
            "account con perfil EmbeddedArm usa ese tier real"
        );
        assert!(
            arm_fee < default_fee,
            "EmbeddedArm (piso #16) paga menos que el default Desktop"
        );
    });
}

#[test]
fn set_tier_profile_es_root_only() {
    new_test_ext().execute_with(|| {
        // Signed origin → BadOrigin (cierra el tier-fraud del audit V2).
        assert_noop!(
            Fees::set_tier_profile(
                alice_origin(),
                alice_account(),
                HardwareTier::EmbeddedArm,
                SubscriptionTier::Free
            ),
            sp_runtime::DispatchError::BadOrigin
        );
        // Root sí puede + evento auditable.
        set_profile(
            alice_account(),
            HardwareTier::EmbeddedArm,
            SubscriptionTier::Pro,
        );
        assert_eq!(
            Fees::tier_profile(alice_account()),
            TierProfile {
                hw: HardwareTier::EmbeddedArm,
                sub: SubscriptionTier::Pro
            }
        );
        System::assert_has_event(RuntimeEvent::Fees(crate::Event::TierProfileSet {
            who: alice_account(),
            hw: HardwareTier::EmbeddedArm,
            sub: SubscriptionTier::Pro,
        }));
    });
}

// ─── Withdraw: el usuario paga su fracción, el pool cubre el subsidio ──

#[test]
fn desktop_free_write_usuario_75_pool_25() {
    new_funded_ext(1_000_000).execute_with(|| {
        let alice = alice_account();
        let pool = Fees::subsidy_account();
        let alice_pre = balance_of(&alice);
        let pool_pre = balance_of(&pool);

        // Desktop+Free Write: subsidy 2500 bp → user 75%, pool 25%.
        let li = withdraw(&alice, &write_call(), 10_000, 0)
            .expect("withdraw ok");

        assert_eq!(balance_of(&alice), alice_pre - 7_500, "usuario paga 75%");
        assert_eq!(balance_of(&pool), pool_pre - 2_500, "pool cubre 25%");

        // Post-dispatch sin cambio de fee → settlement con los mismos montos.
        assert_ok!(settle(&alice, 10_000, 0, li));
        System::assert_has_event(RuntimeEvent::Fees(crate::Event::TransactionFeeSettled {
            who: alice_account(),
            action: ChainAction::Write,
            user_paid: 7_500,
            pool_covered: 2_500,
        }));
        // AccountFees ahora refleja dinero REALMENTE cobrado.
        let history = Fees::fee_history_of(alice_account()).expect("history");
        assert_eq!(history.total_paid, 7_500);
        assert_eq!(history.action_count, 1);
    });
}

#[test]
fn embedded_arm_transfer_paga_10_por_ciento_inmutable_16() {
    new_funded_ext(1_000_000).execute_with(|| {
        let alice = alice_account();
        set_profile(alice.clone(), HardwareTier::EmbeddedArm, SubscriptionTier::Free);
        let alice_pre = balance_of(&alice);

        let li = withdraw(&alice, &transfer_call(), 10_000, 0)
            .expect("withdraw ok");
        assert_eq!(
            balance_of(&alice),
            alice_pre - 1_000,
            "Pi 5 paga 0.1x — Inmutable #16 en el fee-path vivo"
        );
        assert_ok!(settle(&alice, 10_000, 0, li));
    });
}

#[test]
fn subsidio_educacional_100_gratis_para_el_usuario() {
    new_funded_ext(1_000_000).execute_with(|| {
        let alice = alice_account();
        set_profile(alice.clone(), HardwareTier::EmbeddedArm, SubscriptionTier::Free);
        let alice_pre = balance_of(&alice);
        let pool = Fees::subsidy_account();
        let pool_pre = balance_of(&pool);

        // EmbeddedArm + Compute = subsidio 10000 bp (educacional, paso 1
        // OCAFB-5 precede al entitlement Free+Compute=blocked).
        let li = withdraw(&alice, &compute_call(), 10_000, 0)
            .expect("withdraw ok — gratis, no blocked");
        assert_eq!(balance_of(&alice), alice_pre, "usuario NO paga nada");
        assert_eq!(balance_of(&pool), pool_pre - 10_000, "el pool cubre todo");
        assert_ok!(settle(&alice, 10_000, 0, li));
    });
}

#[test]
fn pro_multiplica_hacia_arriba_ortogonal() {
    new_funded_ext(1_000_000).execute_with(|| {
        let alice = alice_account();
        let pool = Fees::subsidy_account();
        set_profile(alice.clone(), HardwareTier::Desktop, SubscriptionTier::Pro);
        let alice_pre = balance_of(&alice);
        let pool_pre = balance_of(&pool);

        // Desktop+Pro Write: usuario 10_000 × 0.75 × 1.5 = 11_250 (el premium
        // paga MÁS). El pool cubre 10_000 × 0.25 = 2_500 — IDÉNTICO a Desktop
        // Free (anti-regresivo): el premium lo paga el usuario, NO el commons.
        let li = withdraw(&alice, &write_call(), 10_000, 0).expect("withdraw ok");
        assert_eq!(balance_of(&alice), alice_pre - 11_250, "usuario premium paga MÁS");
        assert_eq!(
            balance_of(&pool),
            pool_pre - 2_500,
            "el pool cubre lo MISMO que para un Free — ortogonal a la suscripción"
        );
        assert_ok!(settle(&alice, 10_000, 0, li));
        System::assert_has_event(RuntimeEvent::Fees(crate::Event::TransactionFeeSettled {
            who: alice_account(),
            action: ChainAction::Write,
            user_paid: 11_250,
            pool_covered: 2_500,
        }));
    });
}

// ─── Entitlement gate en el tx-pool ──────────────────────────────────

#[test]
fn free_compute_blocked_rechaza_la_tx() {
    new_funded_ext(1_000_000).execute_with(|| {
        let alice = alice_account(); // Desktop+Free default
        let expected: TransactionValidityError =
            InvalidTransaction::Custom(ENTITLEMENT_BLOCKED_TX_CODE).into();

        let withdraw = withdraw(&alice, &compute_call(), 10_000, 0);
        assert_eq!(withdraw.err().expect("debe rechazar"), expected);

        // can_withdraw_fee (tx-pool) — MISMA transformación, mismo rechazo.
        let can = can_withdraw(&alice, &compute_call(), 10_000, 0);
        assert_eq!(can.err().expect("debe rechazar en pool"), expected);
    });
}

// ─── Pool seco: el usuario NUNCA degrada ─────────────────────────────

#[test]
fn pool_seco_no_degrada_al_usuario() {
    new_funded_ext(0).execute_with(|| {
        let alice = alice_account();
        set_profile(alice.clone(), HardwareTier::EmbeddedArm, SubscriptionTier::Free);
        let alice_pre = balance_of(&alice);

        // Pool en 0: el usuario paga SOLO su fracción (1_000), sin error.
        let li = withdraw(&alice, &transfer_call(), 10_000, 0)
            .expect("withdraw ok aunque el pool esté seco");
        assert_eq!(balance_of(&alice), alice_pre - 1_000);

        assert_ok!(settle(&alice, 10_000, 0, li));
        // Settlement honesto: pool_covered = 0.
        System::assert_has_event(RuntimeEvent::Fees(crate::Event::TransactionFeeSettled {
            who: alice_account(),
            action: ChainAction::Transfer,
            user_paid: 1_000,
            pool_covered: 0,
        }));
    });
}

// ─── Refund path (gotcha v43: el call no viaja al refund) ────────────

#[test]
fn refund_devuelve_el_sobrante_a_usuario_y_pool() {
    new_funded_ext(1_000_000).execute_with(|| {
        let alice = alice_account();
        let pool = Fees::subsidy_account();
        let alice_pre = balance_of(&alice);
        let pool_pre = balance_of(&pool);

        // Withdraw con fee 10_000 (user 7_500 / pool 2_500)...
        let li = withdraw(&alice, &write_call(), 10_000, 0)
            .expect("withdraw ok");
        // ...el dispatch real costó 4_000 (user 3_000 / pool 1_000).
        assert_ok!(settle(&alice, 4_000, 0, li));
        assert_eq!(
            balance_of(&alice),
            alice_pre - 3_000,
            "usuario termina pagando la MISMA fracción del fee corregido"
        );
        assert_eq!(
            balance_of(&pool),
            pool_pre - 1_000,
            "el pool recupera su sobrante también"
        );
        System::assert_has_event(RuntimeEvent::Fees(crate::Event::TransactionFeeSettled {
            who: alice_account(),
            action: ChainAction::Write,
            user_paid: 3_000,
            pool_covered: 1_000,
        }));
    });
}

// ─── Tip: ni se subsidia ni se multiplica ────────────────────────────

#[test]
fn tip_pasa_integro_sin_subsidio_ni_multiplicador() {
    new_funded_ext(1_000_000).execute_with(|| {
        let alice = alice_account();
        set_profile(alice.clone(), HardwareTier::EmbeddedArm, SubscriptionTier::Free);
        let alice_pre = balance_of(&alice);
        let pool = Fees::subsidy_account();
        let pool_pre = balance_of(&pool);

        // fee 10_500 incluye tip 500 → net 10_000: user 1_000 + tip 500.
        let li = withdraw(&alice, &transfer_call(), 10_500, 500)
            .expect("withdraw ok");
        assert_eq!(
            balance_of(&alice),
            alice_pre - 1_500,
            "fracción subsidiada 1_000 + tip íntegro 500"
        );
        assert_eq!(
            balance_of(&pool),
            pool_pre - 9_000,
            "el pool cubre solo el net, jamás el tip"
        );
        assert_ok!(settle(&alice, 10_500, 500, li));
        System::assert_has_event(RuntimeEvent::Fees(crate::Event::TransactionFeeSettled {
            who: alice_account(),
            action: ChainAction::Transfer,
            user_paid: 1_000,
            pool_covered: 9_000,
        }));
    });
}

// ─── Edge: fee 0 no toca cuentas (paridad FungibleAdapter) ───────────

#[test]
fn fee_cero_no_toca_la_cuenta() {
    new_funded_ext(1_000).execute_with(|| {
        let alice = alice_account();
        let alice_pre = balance_of(&alice);

        let li =
            withdraw(&alice, &write_call(), 0, 0).expect("withdraw ok");
        assert_eq!(balance_of(&alice), alice_pre, "cero retiro");
        assert_ok!(can_withdraw(&alice, &write_call(), 0, 0));
        assert_ok!(settle(&alice, 0, 0, li));
    });
}

extern crate alloc;

#[test]
fn l20_el_retiro_aplica_el_techo_y_la_devolucion_lo_conserva() {
    new_funded_ext(100_000).execute_with(|| {
        let who = alice_account();
        let pool = Fees::subsidy_account();
        set_profile(
            who.clone(),
            HardwareTier::EmbeddedArm,
            SubscriptionTier::Free,
        );
        let tip = 17;
        let net_and_corrected = (10_000, 4_000);
        let split_at_ceiling = ((1_000, 9_000), (400, 3_600));
        let cases = [
            (compute_call(), 100, net_and_corrected, split_at_ceiling),
            (transfer_call(), 100, net_and_corrected, split_at_ceiling),
            (transfer_call(), 99, net_and_corrected, split_at_ceiling),
            (compute_call(), 99, (0, 0), ((0, 0), (0, 0))),
        ];
        for (call, used, (net, corrected_net), (initial, final_fee)) in cases {
            let usage = SubsidyUsage {
                version: 1,
                window: 0u64,
                used,
            };
            FreeSubsidyUsage::<Test>::insert(&who, usage);
            let before = (balance_of(&who), balance_of(&pool));
            assert_ok!(can_withdraw(&who, &call, net + tip, tip));
            let credit = withdraw(&who, &call, net + tip, tip).expect("retiro admitido");
            assert_eq!(
                (before.0 - balance_of(&who), before.1 - balance_of(&pool)),
                (initial.0 + tip, initial.1),
                "L-20 aplica el techo y preserva el subsidio parcial"
            );
            assert_ok!(settle(&who, corrected_net + tip, tip, credit));
            assert_eq!(
                (before.0 - balance_of(&who), before.1 - balance_of(&pool)),
                (final_fee.0 + tip, final_fee.1)
            );
            assert_eq!(FreeSubsidyUsage::<Test>::get(&who).unwrap().used, used);
        }
    });
}

#[test]
fn temis_validar_repetidamente_no_cobra_ni_escribe_storage() {
    new_funded_ext(20_000).execute_with(|| {
        let alice = alice_account();
        set_profile(
            alice.clone(),
            HardwareTier::EmbeddedArm,
            SubscriptionTier::Free,
        );
        let antes = sp_io::storage::root(sp_core::storage::StateVersion::V1);
        for _ in 0..256 {
            assert_ok!(can_withdraw(&alice, &compute_call(), 10_000, 0));
            assert_ok!(can_withdraw(&alice, &transfer_call(), 10_000, 0));
        }
        assert_eq!(
            sp_io::storage::root(sp_core::storage::StateVersion::V1),
            antes,
            "validar no consume subsidio ni modifica el ledger"
        );
    });
}

#[test]
fn temis_refund_conserva_dinero_con_pool_parcial_y_tips() {
    // Oráculo de fracciones concretas, no una segunda llamada a unified_fee.
    let casos = [
        (
            HardwareTier::Desktop,
            SubscriptionTier::Free,
            false,
            7_500,
            2_500,
        ),
        (
            HardwareTier::Desktop,
            SubscriptionTier::Pro,
            false,
            11_250,
            2_500,
        ),
        (
            HardwareTier::EmbeddedArm,
            SubscriptionTier::Free,
            false,
            1_000,
            9_000,
        ),
        (
            HardwareTier::EmbeddedArm,
            SubscriptionTier::Free,
            true,
            0,
            10_000,
        ),
        (
            HardwareTier::Ultra,
            SubscriptionTier::Ultra,
            false,
            20_000,
            0,
        ),
    ];
    for (hw, sub, compute, user_bp, pool_bp) in casos {
        for fondos in [0, 1, 17, 1_000, 1_000_000] {
            for corregido in [0, 1, 17, 3_333, 4_000, 10_000] {
                for tip in [0, 37] {
                    new_funded_ext(fondos).execute_with(|| {
                        let alice = alice_account();
                        let pool = Fees::subsidy_account();
                        set_profile(alice.clone(), hw, sub);
                        let usuario_antes = balance_of(&alice);
                        let pool_antes = balance_of(&pool);
                        let emision_antes = <Balances as Inspect<_>>::total_issuance();
                        let disponible =
                            pool_antes.saturating_sub(<Balances as Inspect<_>>::minimum_balance());
                        let usuario = corregido * user_bp / 10_000;
                        let subsidio = disponible.min(corregido * pool_bp / 10_000);
                        let call = if compute {
                            compute_call()
                        } else if hw == HardwareTier::EmbeddedArm {
                            transfer_call()
                        } else {
                            write_call()
                        };
                        let li = withdraw(&alice, &call, 10_000 + tip, tip).expect("retiro");
                        assert_ok!(settle(&alice, corregido + tip, tip, li));
                        assert_eq!(balance_of(&alice), usuario_antes - usuario - tip);
                        assert_eq!(balance_of(&pool), pool_antes - subsidio);
                        assert_eq!(
                            <Balances as Inspect<_>>::total_issuance(),
                            emision_antes - usuario - tip - subsidio,
                            "el refund no acuña ni quema más que los cobros finales"
                        );
                        System::assert_has_event(RuntimeEvent::Fees(
                            crate::Event::TransactionFeeSettled {
                                who: alice,
                                action: if compute {
                                    ChainAction::Compute
                                } else if hw == HardwareTier::EmbeddedArm {
                                    ChainAction::Transfer
                                } else {
                                    ChainAction::Write
                                },
                                user_paid: usuario,
                                pool_covered: subsidio,
                            },
                        ));
                    });
                }
            }
        }
    }
}

#[test]
fn temis_cambiar_el_perfil_durante_dispatch_no_cambia_el_refund() {
    new_funded_ext(20_000).execute_with(|| {
        let alice = alice_account();
        let pool = Fees::subsidy_account();
        let antes = (balance_of(&alice), balance_of(&pool));
        let li = withdraw(&alice, &write_call(), 10_000, 0).expect("retiro Desktop");
        set_profile(
            alice.clone(),
            HardwareTier::EmbeddedArm,
            SubscriptionTier::Free,
        );
        assert_ok!(settle(&alice, 4_000, 0, li));
        assert_eq!(balance_of(&alice), antes.0 - 3_000);
        assert_eq!(
            balance_of(&pool),
            antes.1 - 1_000,
            "se devuelve usando los factores del retiro, no el perfil nuevo"
        );
    });
}
