//! # Mock runtime canonical para integration tests v0.0.26
//!
//! Pattern v0.0.18 (Provenance) + v0.0.22 (Fees) mirror — construct_runtime! +
//! derive_impl + new_test_ext + helpers canonical.

#![cfg(test)]

use crate as origin_chain_agent_identity;
use frame_support::derive_impl;
use sp_runtime::BuildStorage;

/// Mock block type canonical para tests.
type Block = frame_system::mocking::MockBlock<Test>;

frame_support::construct_runtime!(
    pub enum Test {
        System: frame_system,
        AgentIdentity: origin_chain_agent_identity,
    }
);

#[derive_impl(frame_system::config_preludes::TestDefaultConfig)]
impl frame_system::Config for Test {
    type Block = Block;
    type AccountId = sp_runtime::AccountId32;
    type Lookup = sp_runtime::traits::IdentityLookup<Self::AccountId>;
}

impl origin_chain_agent_identity::Config for Test {
    type RuntimeEvent = RuntimeEvent;
}

/// Test externalities builder canonical (pattern v0.0.18/v0.0.22 mirror).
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

/// Test origin canonical ALICE.
pub fn alice_origin() -> RuntimeOrigin {
    RuntimeOrigin::signed(sp_runtime::AccountId32::new([1u8; 32]))
}

/// Test account canonical ALICE (AccountId32 value para storage assertions).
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

/// Test pubkey canonical ALICE (deterministic).
pub const ALICE_PUBKEY: [u8; 32] = [11u8; 32];

/// Test pubkey canonical BOB (deterministic).
pub const BOB_PUBKEY: [u8; 32] = [22u8; 32];

/// Test pubkey canonical CHARLIE (Hybrid co-author lineage testing).
pub const CHARLIE_PUBKEY: [u8; 32] = [33u8; 32];
