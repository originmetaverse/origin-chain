//! # Mock runtime canonical para integration tests v0.0.18
//!
//! Provee mock minimal `Test` runtime composition (`System` + `Provenance` solo)
//! para E2E tests dispatchable + storage + event assertions per PROV-3 flow
//! 6-step canonical:
//!
//! 1. PROV-4 Ed25519 signature verification
//! 2. PROV-5 validator OIT level >= 3 institutional
//! 3. PROV-6 is_anchorable check (verdict + severity)
//! 4. PROV-2 ValidationAttestation → AssetAttestation conversion
//! 5. PROV-2 StorageMap insert
//! 6. PROV-7 AssetAttested event emission
//!
//! ## Cross-reference canonical
//!
//! - DC `ORIGIN_PROVENANCE_PALLET_V1` PROV-1..8 sub-decisions
//! - `tests_integration.rs` 5 scenarios canonical E2E
//! - `lib.rs::pallet::attest_asset` dispatchable impl real

#![cfg(test)]

use crate as origin_chain_provenance;
use frame_support::derive_impl;
use sp_runtime::BuildStorage;

/// Mock block type canonical para tests.
type Block = frame_system::mocking::MockBlock<Test>;

frame_support::construct_runtime!(
    pub enum Test {
        System: frame_system,
        Provenance: origin_chain_provenance,
    }
);

#[derive_impl(frame_system::config_preludes::TestDefaultConfig)]
impl frame_system::Config for Test {
    type Block = Block;
    type AccountId = sp_runtime::AccountId32;
    type Lookup = sp_runtime::traits::IdentityLookup<Self::AccountId>;
}

impl origin_chain_provenance::Config for Test {
    type RuntimeEvent = RuntimeEvent;
}

/// Test externalities builder canonical.
///
/// Returns new `sp_io::TestExternalities` con frame_system genesis configurado
/// y block_number set to 1 (PROV-7 events requieren block_number > 0 para
/// proper testing canonical).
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

/// Test signing key seed canonical (deterministic Ed25519 keypair).
///
/// Per ed25519-dalek pattern: seed [7u8; 32] produces deterministic verifying_key.
/// Used across integration tests para reproducible signing.
pub const TEST_SIGNING_SEED: [u8; 32] = [7u8; 32];

/// Test origin account canonical (32-byte zero pattern).
pub fn alice_origin() -> RuntimeOrigin {
    RuntimeOrigin::signed(sp_runtime::AccountId32::new([1u8; 32]))
}

/// Test origin account canonical (BOB pattern).
pub fn bob_origin() -> RuntimeOrigin {
    RuntimeOrigin::signed(sp_runtime::AccountId32::new([2u8; 32]))
}
