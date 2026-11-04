//! Runtime de prueba: System + Balances + Session + este pallet, con sesiones de 5 bloques.
//! El `SessionHandler` de prueba anota el conjunto ACTIVO que recibiría el consenso.

use crate as origin_chain_validators;
use frame_support::{
    derive_impl, parameter_types,
    traits::{ConstU32, ConstU64, Hooks},
};
use frame_system::EnsureRoot;
use sp_runtime::{
    impl_opaque_keys,
    testing::UintAuthorityId,
    traits::{ConvertInto, OpaqueKeys},
    BuildStorage, KeyTypeId, RuntimeAppPublic,
};

type Block = frame_system::mocking::MockBlock<Test>;

frame_support::construct_runtime!(
    pub enum Test {
        System: frame_system,
        Balances: pallet_balances,
        Session: pallet_session,
        Validators: origin_chain_validators,
    }
);

impl_opaque_keys! {
    pub struct MockSessionKeys {
        pub dummy: UintAuthorityId,
    }
}

impl From<UintAuthorityId> for MockSessionKeys {
    fn from(dummy: UintAuthorityId) -> Self {
        Self { dummy }
    }
}

parameter_types! {
    /// Lo que tiene el CONSENSO: como Aura y GRANDPA, sólo cambia cuando la sesión dice
    /// `changed` (revisión adversarial: el mock anterior lo cambiaba siempre y enseñaba lo que
    /// Aura no hace).
    pub static Activos: Vec<u64> = vec![];
    /// ¿Está ocupada la finalidad? Lo fija cada test.
    pub static FinalidadOcupada: bool = false;
}

pub struct TestSessionHandler;
impl pallet_session::SessionHandler<u64> for TestSessionHandler {
    const KEY_TYPE_IDS: &'static [KeyTypeId] = &[UintAuthorityId::ID];
    fn on_genesis_session<T: OpaqueKeys>(validators: &[(u64, T)]) {
        Activos::set(validators.iter().map(|(v, _)| *v).collect());
    }
    fn on_new_session<T: OpaqueKeys>(changed: bool, validators: &[(u64, T)], _queued: &[(u64, T)]) {
        if changed {
            Activos::set(validators.iter().map(|(v, _)| *v).collect());
        }
    }
    fn on_disabled(_: u32) {}
}

#[derive_impl(frame_system::config_preludes::TestDefaultConfig)]
impl frame_system::Config for Test {
    type Block = Block;
    type AccountData = pallet_balances::AccountData<u64>;
}

#[derive_impl(pallet_balances::config_preludes::TestDefaultConfig)]
impl pallet_balances::Config for Test {
    type AccountStore = System;
}

/// Sesiones de 5 bloques para que los tests no esperen 2400.
pub type Periodo = pallet_session::PeriodicSessions<ConstU64<5>, ConstU64<0>>;

impl pallet_session::Config for Test {
    type RuntimeEvent = RuntimeEvent;
    type ValidatorId = u64;
    type ValidatorIdOf = ConvertInto;
    type ShouldEndSession = crate::PeriodicaOForzada<Test, Periodo>;
    type NextSessionRotation = ();
    type SessionManager = Validators;
    type SessionHandler = TestSessionHandler;
    type Keys = MockSessionKeys;
    type DisablingStrategy = ();
    type WeightInfo = ();
    type Currency = Balances;
    type KeyDeposit = ConstU64<0>;
}

pub struct FinalidadDePrueba;
impl crate::Finalidad<u64> for FinalidadDePrueba {
    fn ocupada(_: u64) -> bool {
        FinalidadOcupada::get()
    }
    fn lecturas() -> u64 {
        3
    }
}

impl crate::Config for Test {
    type RuntimeEvent = RuntimeEvent;
    type AdminOrigin = EnsureRoot<u64>;
    type MaxValidators = ConstU32<5>;
    type MinValidators = ConstU32<1>;
    type Finalidad = FinalidadDePrueba;
    type WeightInfo = ();
}

/// Cuentas 1..=9 con saldo; `iniciales` arrancan como validadores con llaves de génesis.
pub fn new_test_ext(iniciales: Vec<u64>) -> sp_io::TestExternalities {
    let mut t = frame_system::GenesisConfig::<Test>::default()
        .build_storage()
        .unwrap();
    pallet_balances::GenesisConfig::<Test> {
        balances: (1..=9).map(|i| (i, 1_000)).collect(),
        dev_accounts: None,
    }
    .assimilate_storage(&mut t)
    .unwrap();
    pallet_session::GenesisConfig::<Test> {
        keys: iniciales
            .iter()
            .map(|&i| (i, i, UintAuthorityId(i).into()))
            .collect(),
        ..Default::default()
    }
    .assimilate_storage(&mut t)
    .unwrap();
    // Después de la sesión: el génesis de este pallet copia el conjunto que ella instaló.
    origin_chain_validators::GenesisConfig::<Test>::default()
        .assimilate_storage(&mut t)
        .unwrap();
    let mut ext = sp_io::TestExternalities::new(t);
    ext.execute_with(|| System::set_block_number(1));
    ext
}

/// Avanza bloque a bloque hasta `n`, pasando por el `on_initialize` de la sesión.
pub fn run_to_block(n: u64) {
    while System::block_number() < n {
        let b = System::block_number() + 1;
        System::set_block_number(b);
        Session::on_initialize(b);
    }
}

/// La cuenta `who` registra sus llaves de sesión, como haría su nodo.
pub fn poner_llaves(who: u64) {
    frame_support::assert_ok!(Session::set_keys(
        RuntimeOrigin::signed(who),
        UintAuthorityId(who).into(),
        vec![]
    ));
}
