//! # Mock runtime para tests + benchmark test-suite de `pallet-origin-emission`
//!
//! Extraído del inline `mod tests` (v0.0.x) a `pub mod mock` para que
//! `impl_benchmark_test_suite!` (benchmarking.rs) pueda reusar `Test` +
//! `new_test_ext` — mismo patrón que provenance/fees/agent-identity. Los tests de
//! `lib.rs` importan de aquí (`use crate::mock::*`).

#![cfg(test)]

use crate as origin_chain_emission;
use frame_support::traits::FindAuthor;
use frame_support::{construct_runtime, derive_impl, parameter_types, PalletId};
use sp_runtime::traits::AccountIdConversion;
use sp_runtime::{AccountId32, BuildStorage};

/// Mock block type.
pub type Block = frame_system::mocking::MockBlock<Test>;

construct_runtime!(
    pub enum Test {
        System: frame_system,
        Balances: pallet_balances,
        Emission: origin_chain_emission,
    }
);

#[derive_impl(frame_system::config_preludes::TestDefaultConfig)]
impl frame_system::Config for Test {
    type Block = Block;
    type AccountId = AccountId32;
    type Lookup = sp_runtime::traits::IdentityLookup<Self::AccountId>;
    type AccountData = pallet_balances::AccountData<u128>;
}

#[derive_impl(pallet_balances::config_preludes::TestDefaultConfig)]
impl pallet_balances::Config for Test {
    type AccountStore = System;
    type Balance = u128;
    /// 10 y no el 1 del preludio: con un ED de 1, ninguna parte del reparto puede quedarse por
    /// debajo del ED sin ser 0, y los caminos de devolución y de rollback del hook no existirían
    /// en el mock (sí en el runtime, con un ED de 0,001 OGC). Lo exigen sus benchmarks.
    type ExistentialDeposit = frame_support::traits::ConstU128<10>;
}

/// El pre-digest que deja el mock para decir «este bloque no tiene autor».
pub const SIN_AUTOR: sp_runtime::ConsensusEngineId = *b"nadi";

/// FindAuthor de prueba: ALICE es la autora del bloque, salvo que el digest traiga
/// [`SIN_AUTOR`] (lo que pone el benchmark del camino sin autor).
pub struct MockFindAuthor;
impl FindAuthor<AccountId32> for MockFindAuthor {
    fn find_author<'a, I>(digests: I) -> Option<AccountId32>
    where
        I: 'a + IntoIterator<Item = (sp_runtime::ConsensusEngineId, &'a [u8])>,
    {
        if digests.into_iter().any(|(id, _)| id == SIN_AUTOR) {
            return None;
        }
        Some(AccountId32::new([1u8; 32]))
    }
}

/// El ayudante de benchmarks del mock: la autora es ALICE, y «sin autor» es [`SIN_AUTOR`].
#[cfg(feature = "runtime-benchmarks")]
pub struct MockAutor;
#[cfg(feature = "runtime-benchmarks")]
impl crate::BenchmarkHelper<AccountId32> for MockAutor {
    fn preparar_autor() -> AccountId32 {
        author()
    }
    fn sin_autor() {
        System::deposit_log(sp_runtime::DigestItem::PreRuntime(SIN_AUTOR, Vec::new()));
    }
}

parameter_types! {
    pub const BlockRewardCfg: u128 = 1_000;
    pub const AuthorShareBpsCfg: u16 = 7_000; // 70%
    pub const TreasuryShareBpsCfg: u16 = 2_000; // 20% (subsidy = 10% residual)
    pub const EcosystemPid: PalletId = PalletId(*b"og/ecosy");
    pub const TreasuryPid: PalletId = PalletId(*b"og/gvtry");
    pub const SubsidyPid: PalletId = PalletId(*b"og/subsy");
}

impl crate::Config for Test {
    type RuntimeEvent = RuntimeEvent;
    type Currency = Balances;
    type FindAuthor = MockFindAuthor;
    type BlockReward = BlockRewardCfg;
    type AuthorShareBps = AuthorShareBpsCfg;
    type TreasuryShareBps = TreasuryShareBpsCfg;
    type EcosystemPalletId = EcosystemPid;
    type TreasuryPalletId = TreasuryPid;
    type SubsidyPalletId = SubsidyPid;
    type WeightInfo = ();
    #[cfg(feature = "runtime-benchmarks")]
    type BenchmarkHelper = MockAutor;
}

/// Cuenta del pool Ecosystem (fuente finita de la emisión).
pub fn ecosystem_account() -> AccountId32 {
    EcosystemPid::get().into_account_truncating()
}

/// Fondea el pool Ecosystem con `pool_balance` en génesis (la fuente finita
/// de la que se libera; sin esto, transfer no mueve nada — techo duro).
pub fn new_test_ext_with_pool(pool_balance: u128) -> sp_io::TestExternalities {
    let mut storage = frame_system::GenesisConfig::<Test>::default()
        .build_storage()
        .expect("genesis builds");
    pallet_balances::GenesisConfig::<Test> {
        balances: vec![(ecosystem_account(), pool_balance)],
        ..Default::default()
    }
    .assimilate_storage(&mut storage)
    .expect("balances genesis");
    let mut ext: sp_io::TestExternalities = storage.into();
    ext.execute_with(|| System::set_block_number(1));
    ext
}

/// Default: pool amplio (1M) — cubre miles de bloques sin agotarse.
pub fn new_test_ext() -> sp_io::TestExternalities {
    new_test_ext_with_pool(1_000_000)
}

/// Autor del bloque (ALICE) usado por los tests de split.
pub fn author() -> AccountId32 {
    AccountId32::new([1u8; 32])
}
