use super::*;
use frame_support::{
    assert_noop, assert_ok,
    dispatch::GetDispatchInfo,
    storage::{with_transaction, TransactionOutcome},
    traits::{fungible::Mutate, StorageVersion},
};
use origin_chain_fees::{
    EffectiveFeeQuote, FeeOutcome, FreeSubsidyPolicy, FreeSubsidyUsage, HardwareTier,
    SubscriptionTier,
};
use pallet_transaction_payment::OnChargeTransaction;
use parity_scale_codec::Encode;
use sp_core::{sr25519, Pair, H160};
use sp_runtime::{
    generic::{Era, SignedPayload},
    traits::Header as _,
    transaction_validity::{InvalidTransaction, TransactionValidityError},
    BuildStorage,
};

fn dev_state() -> sp_io::TestExternalities {
    genesis_config_presets::development_config_genesis()
        .build_storage()
        .unwrap()
        .into()
}

fn wallet(pair: &sr25519::Pair, call: RuntimeCall, nonce: u32, tip: u128) -> UncheckedExtrinsic {
    let genesis = System::block_hash(0);
    let extensions: TxExtension = (
        frame_system::CheckNonZeroSender::new(),
        frame_system::CheckSpecVersion::new(),
        frame_system::CheckTxVersion::new(),
        frame_system::CheckGenesis::new(),
        frame_system::CheckEra::from(Era::Immortal),
        frame_system::CheckNonce::from(nonce),
        frame_system::CheckWeight::new(),
        pallet_transaction_payment::ChargeTransactionPayment::from(tip),
        frame_metadata_hash_extension::CheckMetadataHash::new(false),
        frame_system::WeightReclaim::new(),
    );
    let implicit = (
        (),
        VERSION.spec_version,
        VERSION.transaction_version,
        genesis,
        genesis,
        (),
        (),
        (),
        None,
        (),
    );
    let payload = SignedPayload::from_raw(call, extensions, implicit);
    let signature = payload.using_encoded(|bytes| pair.sign(bytes));
    let (call, extensions, _) = payload.deconstruct();
    UncheckedExtrinsic::new_signed(
        call,
        MultiAddress::Id(pair.public().into()),
        signature.into(),
        extensions,
    )
}

fn call_contract(dest: H160) -> RuntimeCall {
    RuntimeCall::Revive(pallet_revive::Call::call {
        dest,
        value: 0,
        gas_limit: frame_support::weights::Weight::from_parts(5_000_000_000, 128 * 1024),
        storage_deposit_limit: 0,
        data: alloc::vec![],
    })
}

#[test]
fn l20_uses_certified_weights_for_payment_and_policy() {
    use frame_support::weights::Weight;
    use pallet_transaction_payment::WeightInfo;

    let base =
        pallet_transaction_payment::weights::SubstrateWeight::<Runtime>::charge_transaction_payment(
        );
    // La última oportunidad es el camino más caro tras contar DB: 27,666 + 3×25 + 100 µs.
    assert_eq!(
        configs::OriginPaymentWeight::charge_transaction_payment(),
        base.saturating_add(Weight::from_parts(202_666_000, 3_525))
    );
    let setter = RuntimeCall::Fees(origin_chain_fees::Call::set_subsidy_policy {
        quota: 100,
        window_blocks: 14_400,
    });
    // Incluye la política y el evento: 29,241 + 5×25 + 3×100 µs.
    assert_eq!(
        setter.get_dispatch_info().call_weight,
        Weight::from_parts(454_241_000, 1_654)
    );
}

#[test]
fn l20_policy_upgrade_and_immediate_root_reset() {
    dev_state().execute_with(|| {
        System::set_block_number(39);
        FreeSubsidyPolicy::<Runtime>::kill();
        StorageVersion::new(1).put::<Fees>();
        let mut previous = VERSION;
        previous.spec_version = 24;
        frame_system::LastRuntimeUpgrade::<Runtime>::put(
            frame_system::LastRuntimeUpgradeInfo::from(previous),
        );
        Executive::initialize_block(&Header::new(
            40,
            Default::default(),
            Default::default(),
            Default::default(),
            Default::default(),
        ));
        let policy = FreeSubsidyPolicy::<Runtime>::get().unwrap();
        assert_eq!(
            (
                policy.version,
                policy.quota,
                policy.window_blocks,
                policy.anchor
            ),
            (1, 100, 14_400, 40)
        );
        let who = ChainAccountId::new([3; 32]);
        assert_noop!(
            Fees::set_subsidy_policy(RuntimeOrigin::signed(who.clone()), 4, 9),
            sp_runtime::DispatchError::BadOrigin
        );
        assert_noop!(
            Fees::set_subsidy_policy(RuntimeOrigin::root(), 4, 0),
            origin_chain_fees::Error::<Runtime>::InvalidSubsidyPolicy
        );
        FreeSubsidyUsage::<Runtime>::insert(
            &who,
            origin_chain_fees::SubsidyUsage {
                version: 1,
                window: 0,
                used: 100,
            },
        );
        assert_ok!(Fees::set_subsidy_policy(RuntimeOrigin::root(), 4, 9));
        assert_eq!(FreeSubsidyUsage::<Runtime>::get(&who).unwrap().used, 100);
        assert_ok!(Fees::set_tier_profile(
            RuntimeOrigin::root(),
            who.clone(),
            HardwareTier::EmbeddedArm,
            SubscriptionTier::Free
        ));
        assert_eq!(
            Fees::query_fee_for_account(origin_chain_fees::ChainAction::CallContract, 10_000, &who),
            0
        );
        System::set_block_number(41);
        assert_ok!(Fees::set_subsidy_policy(RuntimeOrigin::root(), 4, 9));
        Executive::execute_on_runtime_upgrade();
        let policy = FreeSubsidyPolicy::<Runtime>::get().unwrap();
        assert_eq!(
            (
                policy.version,
                policy.quota,
                policy.window_blocks,
                policy.anchor
            ),
            (2, 4, 9, 40)
        );
    });
}

#[test]
fn l20_quote_matches_charging_and_keeps_free_entitlement() {
    type Adapter = configs::OriginTransactionFees;
    dev_state().execute_with(|| {
        let pair = sr25519::Pair::from_string("//Alice", None).unwrap();
        let who = ChainAccountId::from(pair.public());
        let pool = Fees::subsidy_account();
        Balances::set_balance(&pool, 100 * configs::OGC);
        System::set_block_number(1);
        assert_ok!(Fees::set_tier_profile(
            RuntimeOrigin::root(),
            who.clone(),
            HardwareTier::EmbeddedArm,
            SubscriptionTier::Free
        ));
        let tip = 17;
        let xt = wallet(&pair, call_contract(H160::repeat_byte(4)), 0, tip);
        let info = xt.get_dispatch_info();
        let fee = TransactionPayment::compute_fee(xt.encoded_size() as u32, &info, tip);
        let net = fee - tip;
        for used in [1, 99] {
            FreeSubsidyUsage::<Runtime>::insert(
                &who,
                origin_chain_fees::SubsidyUsage {
                    version: 1,
                    window: 0,
                    used,
                },
            );
            assert_eq!(
                quote_wallet_fee(&xt),
                Ok(EffectiveFeeQuote {
                    outcome: FeeOutcome::Charge {
                        user: tip,
                        pool: net
                    },
                    cupo_restante: 100 - used,
                    ventana_termina_en: Some(14_400),
                    version_politica: 1,
                    maximo: Some(net / 10 + tip),
                })
            );
        }
        let maximo_dentro_del_cupo = quote_wallet_fee(&xt).unwrap().maximo;
        assert_eq!(FreeSubsidyUsage::<Runtime>::get(&who).unwrap().used, 99);

        let credit = <Adapter as OnChargeTransaction<Runtime>>::withdraw_fee(
            &who,
            &xt.function,
            &info,
            fee,
            tip,
        )
        .unwrap();
        <Adapter as OnChargeTransaction<Runtime>>::correct_and_deposit_fee(
            &who,
            &info,
            &Default::default(),
            fee,
            tip,
            credit,
        )
        .unwrap();
        let user = net / 10 + tip;
        let subsidy = net * 9 / 10;
        assert_eq!(
            quote_wallet_fee(&xt).map(|quote| quote.outcome),
            Ok(FeeOutcome::Charge {
                user,
                pool: subsidy
            })
        );
        let before = (Balances::free_balance(&who), Balances::free_balance(&pool));
        let credit = <Adapter as OnChargeTransaction<Runtime>>::withdraw_fee(
            &who,
            &xt.function,
            &info,
            fee,
            tip,
        )
        .unwrap();
        assert_eq!(
            (
                before.0 - Balances::free_balance(&who),
                before.1 - Balances::free_balance(&pool)
            ),
            (user, subsidy)
        );
        assert_eq!(
            maximo_dentro_del_cupo,
            Some(before.0 - Balances::free_balance(&who)),
            "el máximo dentro del cupo coincide con el retiro de la 101"
        );
        let corrected_net = 4_000;
        <Adapter as OnChargeTransaction<Runtime>>::correct_and_deposit_fee(
            &who,
            &info,
            &Default::default(),
            corrected_net + tip,
            tip,
            credit,
        )
        .unwrap();
        assert_eq!(
            (
                before.0 - Balances::free_balance(&who),
                before.1 - Balances::free_balance(&pool)
            ),
            (400 + tip, 3_600)
        );
        assert_eq!(FreeSubsidyUsage::<Runtime>::get(&who).unwrap().used, 100);

        assert_ok!(Fees::set_tier_profile(
            RuntimeOrigin::root(),
            who.clone(),
            HardwareTier::Desktop,
            SubscriptionTier::Free
        ));
        assert_eq!(
            quote_wallet_fee(&xt),
            Ok(EffectiveFeeQuote {
                outcome: FeeOutcome::Blocked,
                cupo_restante: 0,
                ventana_termina_en: Some(14_400),
                version_politica: 1,
                maximo: None,
            })
        );
        assert_ok!(Fees::set_tier_profile(
            RuntimeOrigin::root(),
            who.clone(),
            HardwareTier::EmbeddedAI,
            SubscriptionTier::Free
        ));
        System::set_block_number(14_399);
        assert_eq!(quote_wallet_fee(&xt).unwrap().cupo_restante, 0);
        System::set_block_number(14_400);
        assert_eq!(
            quote_wallet_fee(&xt),
            Ok(EffectiveFeeQuote {
                outcome: FeeOutcome::Charge {
                    user: tip,
                    pool: net
                },
                cupo_restante: 100,
                ventana_termina_en: Some(28_800),
                version_politica: 1,
                maximo: Some(user),
            })
        );
        System::set_block_number(u32::MAX);
        let ultima_ventana = quote_wallet_fee(&xt).unwrap();
        assert_eq!(ultima_ventana.ventana_termina_en, None);
        assert_eq!(ultima_ventana.cupo_restante, 100);
        let key = FreeSubsidyUsage::<Runtime>::hashed_key_for(&who);
        sp_io::storage::set(&key, &[0xff]);
        assert!(quote_wallet_fee(&xt).is_err());
    });
}

#[test]
fn l20_quote_must_be_refreshed_after_policy_change_in_same_block() {
    type Adapter = configs::OriginTransactionFees;
    dev_state().execute_with(|| {
        let pair = sr25519::Pair::from_string("//Alice", None).unwrap();
        let who = ChainAccountId::from(pair.public());
        let pool = Fees::subsidy_account();
        Balances::set_balance(&pool, 100 * configs::OGC);
        System::set_block_number(40);
        assert_ok!(Fees::set_tier_profile(
            RuntimeOrigin::root(),
            who.clone(),
            HardwareTier::EmbeddedArm,
            SubscriptionTier::Free
        ));
        FreeSubsidyUsage::<Runtime>::insert(
            &who,
            origin_chain_fees::SubsidyUsage {
                version: 1,
                window: 0,
                used: 100,
            },
        );
        let xt = wallet(&pair, call_contract(H160::repeat_byte(4)), 0, 0);
        let info = xt.get_dispatch_info();
        let net = TransactionPayment::compute_fee(xt.encoded_size() as u32, &info, 0);
        let old = quote_wallet_fee(&xt).unwrap();
        assert_eq!(
            old,
            EffectiveFeeQuote {
                outcome: FeeOutcome::Charge {
                    user: net / 10,
                    pool: net * 9 / 10,
                },
                cupo_restante: 0,
                ventana_termina_en: Some(14_400),
                version_politica: 1,
                maximo: Some(net / 10),
            }
        );
        assert_eq!(FreeSubsidyPolicy::<Runtime>::get().unwrap().version, 1);

        assert_ok!(Fees::set_subsidy_policy(RuntimeOrigin::root(), 4, 9));
        let policy = FreeSubsidyPolicy::<Runtime>::get().unwrap();
        assert_eq!(
            (System::block_number(), policy.anchor, policy.version),
            (40, 40, 2)
        );
        let fresh = quote_wallet_fee(&xt).unwrap();
        assert_ne!(
            old, fresh,
            "W0 debe volver a cotizar tras cambiar la política"
        );
        let before = (Balances::free_balance(&who), Balances::free_balance(&pool));
        let credit = <Adapter as OnChargeTransaction<Runtime>>::withdraw_fee(
            &who,
            &xt.function,
            &info,
            net,
            0,
        )
        .unwrap();
        let charged = FeeOutcome::Charge {
            user: before.0 - Balances::free_balance(&who),
            pool: before.1 - Balances::free_balance(&pool),
        };
        assert_eq!(fresh.outcome, charged);
        assert_eq!(
            (
                fresh.cupo_restante,
                fresh.ventana_termina_en,
                fresh.version_politica,
                fresh.maximo
            ),
            (4, Some(49), 2, old.maximo)
        );
        assert_eq!(charged, FeeOutcome::Charge { user: 0, pool: net });
        let usage = FreeSubsidyUsage::<Runtime>::get(&who).unwrap();
        assert_eq!((usage.version, usage.window, usage.used), (2, 0, 1));
        <Adapter as OnChargeTransaction<Runtime>>::correct_and_deposit_fee(
            &who,
            &info,
            &Default::default(),
            net,
            0,
            credit,
        )
        .unwrap();
    });
}

#[test]
fn l20_builder_rolls_back_rejected_candidate_and_keeps_included_dispatch_error() {
    dev_state().execute_with(|| {
        let pair = sr25519::Pair::from_string("//Alice", None).unwrap();
        let who = ChainAccountId::from(pair.public());
        let pool = Fees::subsidy_account();
        Executive::initialize_block(&Header::new(
            1,
            Default::default(),
            Default::default(),
            H256::repeat_byte(9),
            Default::default(),
        ));
        assert_ok!(Fees::set_tier_profile(
            RuntimeOrigin::root(),
            who.clone(),
            HardwareTier::EmbeddedArm,
            SubscriptionTier::Free
        ));
        Balances::set_balance(&pool, 100 * configs::OGC);
        FreeSubsidyUsage::<Runtime>::insert(
            &who,
            origin_chain_fees::SubsidyUsage {
                version: 1,
                window: 0,
                used: 99,
            },
        );
        let snapshot = || {
            (
                sp_io::storage::root(sp_runtime::StateVersion::V1),
                System::account_nonce(&who),
                Balances::free_balance(&pool),
                Balances::free_balance(&who),
                <Balances as frame_support::traits::fungible::Inspect<_>>::total_issuance(),
                FreeSubsidyUsage::<Runtime>::get(&who).unwrap().used,
            )
        };
        let before = snapshot();
        let xt = wallet(&pair, call_contract(H160::repeat_byte(4)), 0, 17);
        // La capa del constructor envuelve todo el candidato, incluida la preparación y dispatch.
        let rejected: Result<(), sp_runtime::DispatchError> = with_transaction(|| {
            let dispatched = Executive::apply_extrinsic(xt.clone()).expect("extrinsic válido");
            assert!(dispatched.is_err(), "el destino del contrato no existe");
            assert_eq!(snapshot().5, 100);
            TransactionOutcome::Rollback(Err(sp_runtime::DispatchError::Other(
                "candidato descartado",
            )))
        });
        assert!(rejected.is_err());
        assert_eq!(snapshot(), before);

        let dispatched = Executive::apply_extrinsic(xt).expect("extrinsic válido");
        assert!(dispatched.is_err());
        assert_eq!((snapshot().1, snapshot().5), (1, 100));

        Balances::set_balance(&who, configs::MILLI_OGC);
        let before = snapshot();
        let xt = wallet(&pair, call_contract(H160::repeat_byte(4)), 1, 0);
        let rejected = with_transaction(|| {
            let result = Executive::apply_extrinsic(xt);
            assert_eq!(
                result,
                Err(TransactionValidityError::Invalid(
                    InvalidTransaction::Payment
                ))
            );
            TransactionOutcome::Rollback(Ok::<_, sp_runtime::DispatchError>(result))
        });
        assert!(rejected.unwrap().is_err());
        assert_eq!(snapshot(), before);
    });
}
