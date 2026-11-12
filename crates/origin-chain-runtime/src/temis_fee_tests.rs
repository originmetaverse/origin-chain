//! Cobro y ejecución nativos en TestExternalities; no arranca nodos ni mide bloques.

use frame_support::dispatch::{GetDispatchInfo, PostDispatchInfo};
use frame_support::traits::fungible::{Inspect, Mutate};
use frame_support::{assert_noop, assert_ok};
use origin_chain_fees::{ChainAction, ClassifyChainAction, HardwareTier, SubscriptionTier};
use pallet_transaction_payment::OnChargeTransaction;
use sp_runtime::BuildStorage;

type Adapter = <crate::Runtime as pallet_transaction_payment::Config>::OnChargeTransaction;

#[test]
fn el_remark_educativo_del_mock_no_se_regala_en_el_runtime() {
    let calls = [
        crate::RuntimeCall::System(frame_system::Call::remark {
            remark: alloc::vec![1],
        }),
        crate::RuntimeCall::System(frame_system::Call::remark_with_event {
            remark: alloc::vec![1],
        }),
    ];
    for call in calls {
        assert_eq!(
            crate::configs::OriginCallClassifier::classify(&call),
            ChainAction::Write
        );
    }
}

#[test]
fn el_subsidio_total_del_fee_externo_no_exige_fondos_en_el_pool() {
    let storage = crate::genesis_config_presets::development_config_genesis()
        .build_storage()
        .expect("génesis dev");
    let mut ext = sp_io::TestExternalities::new(storage);
    ext.execute_with(|| {
        crate::System::set_block_number(1);
        let who = crate::genesis_config_presets::development_config_genesis()
            .sudo
            .key
            .expect("sudo dev");
        let ogc = 10u128.pow(18);
        let pool = crate::Fees::subsidy_account();
        let minimo = <crate::Balances as Inspect<_>>::minimum_balance();
        <crate::Balances as Mutate<_>>::set_balance(&pool, 20 * ogc + minimo);
        assert_noop!(
            crate::Fees::set_tier_profile(
                crate::RuntimeOrigin::signed(who.clone()),
                who.clone(),
                HardwareTier::EmbeddedArm,
                SubscriptionTier::Free
            ),
            sp_runtime::DispatchError::BadOrigin
        );
        assert_ok!(crate::Fees::set_tier_profile(
            crate::RuntimeOrigin::root(),
            who.clone(),
            HardwareTier::EmbeddedArm,
            SubscriptionTier::Free
        ));
        let call = crate::RuntimeCall::Revive(pallet_revive::Call::call {
            dest: sp_core::H160::repeat_byte(42),
            value: 0,
            gas_limit: frame_support::weights::Weight::from_parts(1_000_000, 1_000),
            storage_deposit_limit: 0,
            data: alloc::vec![],
        });
        assert_eq!(
            crate::configs::OriginCallClassifier::classify(&call),
            ChainAction::CallContract
        );
        let info = call.get_dispatch_info();
        let antes = <crate::Balances as Inspect<_>>::balance(&who);
        let emision = <crate::Balances as Inspect<_>>::total_issuance();
        // Sólo el adapter: este caso no despacha Revive ni mide depósito o ejecución.
        for _ in 0..28 {
            assert_ok!(
                <Adapter as OnChargeTransaction<crate::Runtime>>::can_withdraw_fee(
                    &who, &call, &info, ogc, 0
                )
            );
            let li = <Adapter as OnChargeTransaction<crate::Runtime>>::withdraw_fee(
                &who, &call, &info, ogc, 0,
            )
            .expect("fee externo subsidiado");
            assert_ok!(
                <Adapter as OnChargeTransaction<crate::Runtime>>::correct_and_deposit_fee(
                    &who,
                    &info,
                    &PostDispatchInfo::default(),
                    ogc,
                    0,
                    li
                )
            );
        }
        assert_eq!(<crate::Balances as Inspect<_>>::balance(&who), antes);
        assert_eq!(<crate::Balances as Inspect<_>>::balance(&pool), minimo);
        assert_eq!(
            <crate::Balances as Inspect<_>>::total_issuance(),
            emision - 20 * ogc
        );
    });
}

#[test]
fn un_contrato_aprobado_sin_escrituras_ejecuta_con_pool_lleno_o_agotado() {
    use polkavm_common::program::asm;
    use sp_runtime::traits::Dispatchable;
    type Rv = pallet_revive::Pallet<crate::Runtime>;
    let storage = crate::genesis_config_presets::development_config_genesis()
        .build_storage()
        .expect("génesis dev");
    let mut ext = sp_io::TestExternalities::new(storage);
    ext.execute_with(|| {
        crate::System::set_block_number(1);
        let who = crate::genesis_config_presets::development_config_genesis()
            .sudo
            .key
            .expect("sudo dev");
        let ogc = 10u128.pow(18);
        let gas = frame_support::weights::Weight::from_parts(5_000_000_000, 2 * 1024 * 1024);
        let mut b = polkavm_common::writer::ProgramBlobBuilder::new_64bit();
        b.add_export_by_basic_block(0, b"deploy");
        b.add_export_by_basic_block(0, b"call");
        b.set_code(&[asm::ret()], &[]);
        let codigo = b.into_vec().expect("programa mínimo");
        let hash = sp_core::H256(sp_io::hashing::keccak_256(&codigo));
        <crate::Balances as Mutate<_>>::set_balance(
            &crate::configs::CuentaDeContratos::get(),
            100 * ogc,
        );
        assert_ok!(Rv::upload_code(
            crate::RuntimeOrigin::root(),
            codigo,
            100 * ogc
        ));
        assert_ok!(Rv::map_account(crate::RuntimeOrigin::signed(who.clone())));
        assert_ok!(Rv::instantiate(
            crate::RuntimeOrigin::signed(who.clone()),
            0,
            gas,
            100 * ogc,
            hash,
            alloc::vec![],
            None
        ));
        let contrato = crate::System::events()
            .into_iter()
            .find_map(|e| match e.event {
                crate::RuntimeEvent::Revive(pallet_revive::Event::Instantiated {
                    contract,
                    ..
                }) => Some(contract),
                _ => None,
            })
            .expect("contrato instanciado");
        assert_ok!(crate::Fees::set_tier_profile(
            crate::RuntimeOrigin::root(),
            who.clone(),
            HardwareTier::EmbeddedArm,
            SubscriptionTier::Free
        ));
        let pool = crate::Fees::subsidy_account();
        let minimo = <crate::Balances as Inspect<_>>::minimum_balance();
        for fondos in [100 * ogc + minimo, minimo] {
            <crate::Balances as Mutate<_>>::set_balance(&pool, fondos);
            let antes = <crate::Balances as Inspect<_>>::balance(&who);
            let emision = <crate::Balances as Inspect<_>>::total_issuance();
            let call = crate::RuntimeCall::Revive(pallet_revive::Call::call {
                dest: contrato,
                value: 0,
                gas_limit: gas,
                storage_deposit_limit: 0,
                data: alloc::vec![],
            });
            let info = call.get_dispatch_info();
            // Longitud de ensayo fija: se ejercitan compute_fee/compute_actual_fee reales,
            // pero no la codificación ni validación de un extrinsic firmado por Executive.
            let fee = crate::TransactionPayment::compute_fee(256, &info, 0);
            assert!(fee > 0);
            assert_ok!(
                <Adapter as OnChargeTransaction<crate::Runtime>>::can_withdraw_fee(
                    &who, &call, &info, fee, 0
                )
            );
            let li = <Adapter as OnChargeTransaction<crate::Runtime>>::withdraw_fee(
                &who, &call, &info, fee, 0,
            )
            .expect("retiro");
            let resultado = call.dispatch(crate::RuntimeOrigin::signed(who.clone()));
            assert_ok!(&resultado);
            let post = resultado.expect("ejecución correcta");
            assert!(post.actual_weight.expect("peso medido").ref_time() > 0);
            let corregido = crate::TransactionPayment::compute_actual_fee(256, &info, &post, 0);
            assert!(corregido > 0 && corregido <= fee);
            assert_ok!(
                <Adapter as OnChargeTransaction<crate::Runtime>>::correct_and_deposit_fee(
                    &who, &info, &post, corregido, 0, li
                )
            );
            let cubierto = if fondos == minimo { 0 } else { corregido };
            assert_eq!(<crate::Balances as Inspect<_>>::balance(&who), antes);
            assert_eq!(
                <crate::Balances as Inspect<_>>::balance(&pool),
                fondos - cubierto
            );
            assert_eq!(
                <crate::Balances as Inspect<_>>::total_issuance(),
                emision - cubierto
            );
        }
    });
}
