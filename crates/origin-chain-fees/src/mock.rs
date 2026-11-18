//! # Mock runtime canonical para integration tests
//!
//! v0.0.22: mock minimal (`System` + `Fees`) para E2E del dispatchable
//! `compute_fee_for_action` (OCAFB-5 flow).
//!
//! FIX-6 Stage 2a (v0.0.58): extendido con `Balances` + `TransactionPayment`
//! para los tests del `OriginFeeAdapter` (OnChargeTransaction custom): cobros
//! reales con subsidio del pool `og/subsy`, refund path, entitlement blocked,
//! tier profiles on-chain.
//!
//! Pattern v0.0.18 mirror: construct_runtime! + derive_impl + new_test_ext.

#![cfg(test)]

use crate as origin_chain_fees;
use frame_support::traits::fungible::Mutate;
use frame_support::{derive_impl, parameter_types, PalletId};
use origin_chain_types::ChainAction;
use sp_runtime::BuildStorage;

/// Mock block type canonical para tests.
type Block = frame_system::mocking::MockBlock<Test>;

frame_support::construct_runtime!(
    pub enum Test {
        System: frame_system,
        Balances: pallet_balances,
        TransactionPayment: pallet_transaction_payment,
        Fees: origin_chain_fees,
    }
);

#[derive_impl(frame_system::config_preludes::TestDefaultConfig)]
impl frame_system::Config for Test {
    type Block = Block;
    type AccountId = sp_runtime::AccountId32;
    type Lookup = sp_runtime::traits::IdentityLookup<Self::AccountId>;
    type AccountData = pallet_balances::AccountData<u128>;
}

#[derive_impl(pallet_balances::config_preludes::TestDefaultConfig)]
impl pallet_balances::Config for Test {
    type AccountStore = System;
    type Balance = u128;
}

/// Clasificador del mock: mapea calls del Test runtime a ChainAction para
/// ejercer las filas de la matriz OCAFB sin un runtime real:
/// - Balances transfer* → Transfer
/// - System::remark_with_event → Compute (mapping ARTIFICIAL de test — ejerce
///   el entitlement gate Free+Compute=Blocked y el subsidio educacional)
/// - todo lo demás → Write (fallback conservador, igual que el runtime real)
pub struct MockClassifier;
impl origin_chain_fees::ClassifyChainAction<RuntimeCall> for MockClassifier {
    fn classify(call: &RuntimeCall) -> ChainAction {
        match call {
            RuntimeCall::Balances(
                pallet_balances::Call::transfer_allow_death { .. }
                | pallet_balances::Call::transfer_keep_alive { .. }
                | pallet_balances::Call::transfer_all { .. },
            ) => ChainAction::Transfer,
            RuntimeCall::System(frame_system::Call::remark_with_event { .. }) => {
                ChainAction::Compute
            }
            _ => ChainAction::Write,
        }
    }
}

/// El adapter bajo test: fee unificado + burn (OU = `()` per CHN-2 gas 100%).
pub type MockFeeAdapter = origin_chain_fees::OriginFeeAdapter<Balances, (), MockClassifier>;

#[derive_impl(pallet_transaction_payment::config_preludes::TestDefaultConfig)]
impl pallet_transaction_payment::Config for Test {
    type RuntimeEvent = RuntimeEvent;
    type OnChargeTransaction = MockFeeAdapter;
    type WeightToFee = frame_support::weights::IdentityFee<u128>;
    type LengthToFee = frame_support::weights::IdentityFee<u128>;
}

parameter_types! {
    /// MISMO PalletId del runtime real (og/subsy) — el literal vive una sola
    /// vez por contexto; los tests verifican contra esta cuenta derivada.
    pub const MockSubsidyPalletId: PalletId = PalletId(*b"og/subsy");
}

impl origin_chain_fees::Config for Test {
    type RuntimeEvent = RuntimeEvent;
    type SubsidyPalletId = MockSubsidyPalletId;
    type WeightInfo = ();
}

/// Test externalities builder canonical (pattern v0.0.18 mirror).
///
/// Returns new `sp_io::TestExternalities` con frame_system genesis configurado
/// y block_number set to 1 (events requieren block_number > 0).
pub fn new_test_ext() -> sp_io::TestExternalities {
    let mut storage = frame_system::GenesisConfig::<Test>::default()
        .build_storage()
        .expect("genesis canonical builds");
    crate::GenesisConfig::<Test>::default()
        .assimilate_storage(&mut storage)
        .expect("fees genesis builds");
    let mut ext: sp_io::TestExternalities = storage.into();
    ext.execute_with(|| {
        System::set_block_number(1);
    });
    ext
}

/// Builder FIX-6 Stage 2a: genesis + ALICE/BOB fondeadas + subsidy pool
/// fondeado con `pool_balance` (simula la alimentación de la emisión Stage 1).
pub fn new_funded_ext(pool_balance: u128) -> sp_io::TestExternalities {
    let mut ext = new_test_ext();
    ext.execute_with(|| {
        Balances::set_balance(&alice_account(), 1_000_000_000);
        Balances::set_balance(&bob_account(), 1_000_000_000);
        if pool_balance > 0 {
            Balances::set_balance(&Fees::subsidy_account(), pool_balance);
        }
    });
    ext
}

/// Test origin account canonical (ALICE pattern, [1u8; 32] AccountId32).
pub fn alice_origin() -> RuntimeOrigin {
    RuntimeOrigin::signed(sp_runtime::AccountId32::new([1u8; 32]))
}

/// Test account canonical ALICE (AccountId32 value para storage assertions).
pub fn alice_account() -> sp_runtime::AccountId32 {
    sp_runtime::AccountId32::new([1u8; 32])
}

/// Test origin account canonical (BOB pattern, [2u8; 32] AccountId32).
pub fn bob_origin() -> RuntimeOrigin {
    RuntimeOrigin::signed(sp_runtime::AccountId32::new([2u8; 32]))
}

/// Test account canonical BOB (AccountId32 value para storage assertions).
pub fn bob_account() -> sp_runtime::AccountId32 {
    sp_runtime::AccountId32::new([2u8; 32])
}
