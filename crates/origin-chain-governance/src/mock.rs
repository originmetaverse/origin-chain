//! # Mock runtime canonical para integration tests v0.0.30
//!
//! Pattern v0.0.18 (Provenance) + v0.0.22 (Fees) + v0.0.26 (AgentIdentity) mirror.

#![cfg(test)]

use crate as origin_chain_governance;
use frame_support::derive_impl;
use sp_runtime::BuildStorage;

/// Mock block type canonical para tests.
type Block = frame_system::mocking::MockBlock<Test>;

frame_support::construct_runtime!(
    pub enum Test {
        System: frame_system,
        Balances: pallet_balances,
        Governance: origin_chain_governance,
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

frame_support::parameter_types! {
    /// FIX-6: PalletId de la cuenta-tesorería del mock.
    pub const TestTreasuryPalletId: frame_support::PalletId =
        frame_support::PalletId(*b"og/gvtry");
}

impl origin_chain_governance::Config for Test {
    type RuntimeEvent = RuntimeEvent;
    type Currency = Balances;
    type TreasuryPalletId = TestTreasuryPalletId;
}

/// Test externalities builder canonical (block_number=1).
pub fn new_test_ext() -> sp_io::TestExternalities {
    let mut storage = frame_system::GenesisConfig::<Test>::default()
        .build_storage()
        .expect("genesis canonical builds");
    // FIX-6: fondea cuentas para los tests de tesorería real (transfers OGC).
    pallet_balances::GenesisConfig::<Test> {
        balances: vec![
            (alice_account(), 100_000_000),
            (bob_account(), 100_000_000),
            (charlie_account(), 100_000_000),
        ],
        ..Default::default()
    }
    .assimilate_storage(&mut storage)
    .expect("balances genesis builds");
    let mut ext: sp_io::TestExternalities = storage.into();
    ext.execute_with(|| {
        System::set_block_number(1);
    });
    ext
}

/// Test origin canonical ALICE.
pub fn alice_origin() -> RuntimeOrigin {
    RuntimeOrigin::signed(sp_runtime::AccountId32::new([1u8; 32]))
}

/// Test account canonical ALICE.
pub fn alice_account() -> sp_runtime::AccountId32 {
    sp_runtime::AccountId32::new([1u8; 32])
}

/// Test origin canonical BOB.
pub fn bob_origin() -> RuntimeOrigin {
    RuntimeOrigin::signed(sp_runtime::AccountId32::new([2u8; 32]))
}

/// Test account canonical BOB.
pub fn bob_account() -> sp_runtime::AccountId32 {
    sp_runtime::AccountId32::new([2u8; 32])
}

/// Test origin canonical CHARLIE.
pub fn charlie_origin() -> RuntimeOrigin {
    RuntimeOrigin::signed(sp_runtime::AccountId32::new([3u8; 32]))
}

/// Test account canonical CHARLIE.
pub fn charlie_account() -> sp_runtime::AccountId32 {
    sp_runtime::AccountId32::new([3u8; 32])
}

/// Helper canonical: advance block_number to N (for voting period tests).
pub fn run_to_block(n: u64) {
    System::set_block_number(n);
}
