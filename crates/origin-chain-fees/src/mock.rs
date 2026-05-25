//! # Mock runtime canonical para integration tests v0.0.22
//!
//! Provee mock minimal `Test` runtime composition (`System` + `Fees` solo) para
//! E2E tests dispatchable + storage + event assertions per OCAFB-5 compute_fee
//! flow canonical:
//!
//! 1. ensure_signed canonical
//! 2. Vendor compute_fee canonical (3-step formula OCAFB-5)
//! 3. Handle entitlement blocked (u64::MAX → Error::EntitlementLocked + event)
//! 4. AccountFees<StorageMap> update canonical saturating arithmetic
//! 5. Emit FeeCharged event canonical
//!
//! Pattern v0.0.18 mirror (Phase 2.1 mock runtime integration tests). Mismo
//! pattern construct_runtime! + derive_impl + new_test_ext + helpers.

#![cfg(test)]

use crate as origin_chain_fees;
use frame_support::derive_impl;
use sp_runtime::BuildStorage;

/// Mock block type canonical para tests.
type Block = frame_system::mocking::MockBlock<Test>;

frame_support::construct_runtime!(
    pub enum Test {
        System: frame_system,
        Fees: origin_chain_fees,
    }
);

#[derive_impl(frame_system::config_preludes::TestDefaultConfig)]
impl frame_system::Config for Test {
    type Block = Block;
    type AccountId = sp_runtime::AccountId32;
    type Lookup = sp_runtime::traits::IdentityLookup<Self::AccountId>;
}

impl origin_chain_fees::Config for Test {
    type RuntimeEvent = RuntimeEvent;
}

/// Test externalities builder canonical (pattern v0.0.18 mirror).
///
/// Returns new `sp_io::TestExternalities` con frame_system genesis configurado
/// y block_number set to 1 (events requieren block_number > 0).
pub fn new_test_ext() -> sp_io::TestExternalities {
    let mut ext: sp_io::TestExternalities = frame_system::GenesisConfig::<Test>::default()
        .build_storage()
        .expect("genesis canonical builds")
        .into();
    ext.execute_with(|| {
        System::set_block_number(1);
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
