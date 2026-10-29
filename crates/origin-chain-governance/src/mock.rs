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
    // RV15: governance congela el OGC que respalda un voto.
    type FreezeIdentifier = RuntimeFreezeReason;
    type MaxFreezes = frame_support::traits::VariantCountOf<RuntimeFreezeReason>;
}

frame_support::parameter_types! {
    /// FIX-6: PalletId de la cuenta-tesorería del mock.
    pub const TestTreasuryPalletId: frame_support::PalletId =
        frame_support::PalletId(*b"og/gvtry");
    /// RV17: quórum del voto ordinario del mock. Por defecto, un bond más una unidad:
    /// el mínimo que acepta `integrity_test`, para que las pruebas que no van de
    /// quórum aprueben con un voto pequeño. Las que sí van de quórum lo suben con
    /// `VoteQuorum::set`.
    pub static VoteQuorum: u128 = crate::pallet::MIN_PROPOSAL_STAKE + 1;
}

impl origin_chain_governance::Config for Test {
    type RuntimeEvent = RuntimeEvent;
    type Currency = Balances;
    type RuntimeFreezeReason = RuntimeFreezeReason;
    // Bajo a propósito: el límite de votos vivos tiene que poder probarse.
    type MaxActiveVotes = frame_support::traits::ConstU32<4>;
    // RV16: quórum mínimo de override del mock = DOS bonds (2.000 OGC). Por encima del
    // bond a propósito, como en el runtime (100M OGC frente a 1.000): con el quórum
    // igual al bond, el proponente revertía solo con el bond devuelto (revisión de RV16).
    type MinOverrideQuorum =
        frame_support::traits::ConstU128<{ 2 * crate::pallet::MIN_PROPOSAL_STAKE }>;
    type VoteQuorum = VoteQuorum;
    type TreasuryPalletId = TestTreasuryPalletId;
    type WeightInfo = ();
}

/// Balance inicial de cada cuenta de test. Audit 2026-07-04: debe ser
/// >= MIN_PROPOSAL_STAKE (10^21) para que el BOND REAL de submit_proposal no
/// falle por fondos; con margen para bonds + treasury deposits simultáneos.
pub const INITIAL_BALANCE: u128 = crate::pallet::MIN_PROPOSAL_STAKE * 10;

/// Test externalities builder canonical (block_number=1).
pub fn new_test_ext() -> sp_io::TestExternalities {
    let mut storage = frame_system::GenesisConfig::<Test>::default()
        .build_storage()
        .expect("genesis canonical builds");
    // FIX-6 + bond audit 2026-07-04: fondea cuentas para tesorería real Y para el
    // bond del stake de propuesta (>= MIN_PROPOSAL_STAKE).
    pallet_balances::GenesisConfig::<Test> {
        balances: vec![
            (alice_account(), INITIAL_BALANCE),
            (bob_account(), INITIAL_BALANCE),
            (charlie_account(), INITIAL_BALANCE),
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
