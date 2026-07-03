//! # pallet-origin-emission — FIX-6 Stage 1: emisión que paga a los validadores
//!
//! Cierra el crítico V2-CA2 del audit: la cadena NO tenía emisión (Aura PoA
//! mintea 0), así que los validadores ganaban **0 OGC**. Ahora, en cada bloque,
//! se mintea un `BlockReward` y se reparte:
//!
//! - **Autor** (el validador Aura que produjo el bloque) — el grueso.
//! - **Treasury** (la cuenta-tesorería de governance, og/gvtry) — financia DAO.
//! - **Subsidy pool** (proof-of-equity, og/subsy) — financia el subsidio de
//!   hardware anti-clasista (Inmutable #16).
//!
//! La inflación resultante (~5% anual con el reward calibrado) materializa la
//! emisión del BM V2 (40% Ecosystem distribuido en 10-15 años).
//!
//! ## sub_mult ORTOGONAL (ratificado David 2026-06-10)
//!
//! El subsidy pool financia el subsidio de hardware **sin importar la
//! suscripción premium** (Pro/Ultra) — son dimensiones ortogonales (V2-CA3). Esta
//! emisión alimenta el pool; el OnChargeTransaction de Stage 2 lo consumirá.
//!
//! ## NPoS diferido a Stage 2 — el kill-switch de emisión
//!
//! Esto es la emisión simple Phase 1 PoA (paga al autor Aura directo). Stage 2
//! introduce pallet_staking + EraPayout (nominators + slashing + selección por
//! stake). El reward por bloque aquí es el substrate sobre el que Stage 2 hereda.
//!
//! **[`EmissionPaused`](pallet::EmissionPaused)** es la palanca de governance
//! (Root) que detiene este mint per-block. Sirve hoy como freno de inflación de
//! emergencia y, en la activación de NPoS (Stage 2b, FIX-6), es el kill-switch
//! anti-doble-emisión: cuando `pallet_staking::EraPayout` empiece a pagar por-era
//! (un spec upgrade que swap-ea `SessionManager` a Staking + historical + añade
//! multi-phase/bags-list para la elección a escala), Root pausa esta emisión en
//! el MISMO upgrade. **Default `false` (emisión ACTIVA)** — cero regresión, sin
//! migración. Mientras EraPayout esté dormido (`ForceNone`), esta es la ÚNICA
//! fuente de emisión y no hay doble-emisión posible.

#![cfg_attr(not(feature = "std"), no_std)]
#![warn(missing_docs)]

pub use pallet::*;

extern crate alloc;

#[frame_support::pallet]
pub mod pallet {
    use frame_support::pallet_prelude::*;
    use frame_support::traits::fungible::Mutate;
    use frame_support::traits::FindAuthor;
    use frame_support::PalletId;
    use frame_system::pallet_prelude::*;
    use sp_runtime::traits::AccountIdConversion;

    /// StorageVersion en código (FIX-2 lifecycle): arranca en 0 (genesis).
    const STORAGE_VERSION: StorageVersion = StorageVersion::new(0);

    /// Configuración del pallet de emisión.
    #[pallet::config]
    pub trait Config: frame_system::Config {
        /// Runtime event type.
        type RuntimeEvent: From<Event<Self>>
            + IsType<<Self as frame_system::Config>::RuntimeEvent>;

        /// Currency que se mintea (la emisión aumenta el total issuance).
        type Currency: Mutate<Self::AccountId, Balance = u128>;

        /// Cómo encontrar el autor del bloque. En el runtime se cablea con la
        /// FindAuthor de Aura (pallet_session::FindAccountFromAuthorIndex).
        type FindAuthor: FindAuthor<Self::AccountId>;

        /// Recompensa por bloque en base units OGC (calibra la inflación ~5%/año).
        #[pallet::constant]
        type BlockReward: Get<u128>;

        /// Share del autor en basis points (10_000 = 100%). E.g. 7_000 = 70%.
        #[pallet::constant]
        type AuthorShareBps: Get<u16>;

        /// Share del treasury en basis points. E.g. 2_000 = 20%. El residual va al
        /// subsidy pool.
        #[pallet::constant]
        type TreasuryShareBps: Get<u16>;

        /// PalletId de la cuenta-tesorería (la MISMA de governance, og/gvtry).
        #[pallet::constant]
        type TreasuryPalletId: Get<PalletId>;

        /// PalletId del subsidy pool (proof-of-equity, Inmutable #16 anti-clasista).
        #[pallet::constant]
        type SubsidyPalletId: Get<PalletId>;
    }

    /// Pallet definition.
    #[pallet::pallet]
    #[pallet::storage_version(STORAGE_VERSION)]
    pub struct Pallet<T>(_);

    /// Total OGC emitido acumulado (tracking de inflación on-chain).
    #[pallet::storage]
    #[pallet::getter(fn total_emitted)]
    pub type TotalEmitted<T> = StorageValue<_, u128, ValueQuery>;

    /// Kill-switch de governance (Root) para la emisión per-block. `false` =
    /// emisión ACTIVA (default — el Rust default de `bool` lo da gratis, sin
    /// `OnEmpty` ni migración). `true` = pausada. La activación de NPoS lo pone en
    /// `true` (en el spec upgrade que enciende `EraPayout`) para evitar la
    /// doble-emisión block-reward + era-payout. `TotalEmitted` se PRESERVA al
    /// pausar (histórico de inflación intacto).
    #[pallet::storage]
    #[pallet::getter(fn emission_paused)]
    pub type EmissionPaused<T> = StorageValue<_, bool, ValueQuery>;

    /// Eventos del pallet.
    #[pallet::event]
    #[pallet::generate_deposit(pub(super) fn deposit_event)]
    pub enum Event<T: Config> {
        /// Block reward minteado y repartido autor/treasury/subsidy.
        BlockRewardMinted {
            /// El validador Aura autor del bloque.
            author: T::AccountId,
            /// Monto minteado al autor.
            author_amount: u128,
            /// Monto minteado al treasury.
            treasury_amount: u128,
            /// Monto minteado al subsidy pool.
            subsidy_amount: u128,
        },
        /// El kill-switch de emisión cambió (Root). `paused=true` detiene el mint.
        EmissionPauseChanged {
            /// Nuevo estado: `true` = emisión pausada, `false` = activa.
            paused: bool,
        },
    }

    /// Errores del pallet.
    #[pallet::error]
    pub enum Error<T> {
        /// El estado solicitado del kill-switch ya es el vigente (no-op rechazado
        /// para que un cambio de governance sea siempre observable on-chain).
        EmissionPauseUnchanged,
    }

    #[pallet::hooks]
    impl<T: Config> Hooks<BlockNumberFor<T>> for Pallet<T> {
        /// Cada bloque: identifica al autor Aura (desde los pre-runtime digests),
        /// mintea el BlockReward y lo reparte. Si no hay autor (e.g. bloque de
        /// inherentes sin pre-digest), no mintea.
        fn on_initialize(_n: BlockNumberFor<T>) -> Weight {
            // Kill-switch (governance): si la emisión está pausada, no mintea nada.
            // Lee 1 storage value; default `false` ⇒ activa (cero regresión).
            if EmissionPaused::<T>::get() {
                return T::DbWeight::get().reads(1);
            }
            let digest = <frame_system::Pallet<T>>::digest();
            let pre_runtime = digest.logs.iter().filter_map(|d| d.as_pre_runtime());
            if let Some(author) = T::FindAuthor::find_author(pre_runtime) {
                let reward = T::BlockReward::get();
                if reward > 0 {
                    let author_amount =
                        reward.saturating_mul(T::AuthorShareBps::get() as u128) / 10_000;
                    let treasury_amount =
                        reward.saturating_mul(T::TreasuryShareBps::get() as u128) / 10_000;
                    // El residual evita pérdida por redondeo de bps.
                    let subsidy_amount = reward
                        .saturating_sub(author_amount)
                        .saturating_sub(treasury_amount);

                    // mint_into aumenta el total issuance (emisión real). Puede
                    // fallar (e.g. destino por debajo del existential deposit):
                    // TotalEmitted y el evento SOLO registran lo que de verdad
                    // se acuñó, o la contabilidad miente (audit ultra 2026-07-02).
                    let author_minted =
                        T::Currency::mint_into(&author, author_amount).unwrap_or_default();
                    let treasury_minted =
                        T::Currency::mint_into(&Self::treasury_account(), treasury_amount)
                            .unwrap_or_default();
                    let subsidy_minted =
                        T::Currency::mint_into(&Self::subsidy_account(), subsidy_amount)
                            .unwrap_or_default();

                    let total_minted = author_minted
                        .saturating_add(treasury_minted)
                        .saturating_add(subsidy_minted);
                    if total_minted > 0 {
                        TotalEmitted::<T>::mutate(|t| *t = t.saturating_add(total_minted));
                        Self::deposit_event(Event::BlockRewardMinted {
                            author,
                            author_amount: author_minted,
                            treasury_amount: treasury_minted,
                            subsidy_amount: subsidy_minted,
                        });
                    }
                }
            }
            // Placeholder de minteo (pendiente benchmarking real, leftover FIX-2) +
            // la lectura de EmissionPaused que el kill-switch añadió a este path.
            Weight::from_parts(30_000, 0).saturating_add(T::DbWeight::get().reads(1))
        }
    }

    #[pallet::call]
    impl<T: Config> Pallet<T> {
        /// Pausa o reanuda la emisión per-block (kill-switch de governance). Solo
        /// Root (sudo Index 12 hoy; governance council al hacer sunset FIX-5). Un
        /// no-op (mismo estado) se rechaza con `EmissionPauseUnchanged` para que
        /// todo cambio de governance quede como evento observable on-chain.
        /// `TotalEmitted` se preserva — pausar NO reescribe el histórico.
        #[pallet::call_index(0)]
        #[pallet::weight(T::DbWeight::get().reads_writes(1, 1))]
        pub fn set_emission_paused(origin: OriginFor<T>, paused: bool) -> DispatchResult {
            frame_system::ensure_root(origin)?;
            ensure!(
                EmissionPaused::<T>::get() != paused,
                Error::<T>::EmissionPauseUnchanged
            );
            EmissionPaused::<T>::put(paused);
            Self::deposit_event(Event::EmissionPauseChanged { paused });
            Ok(())
        }
    }

    impl<T: Config> Pallet<T> {
        /// Cuenta-tesorería (vault) — la MISMA que governance (og/gvtry).
        pub fn treasury_account() -> T::AccountId {
            T::TreasuryPalletId::get().into_account_truncating()
        }

        /// Cuenta del subsidy pool (proof-of-equity, financia el subsidio #16).
        pub fn subsidy_account() -> T::AccountId {
            T::SubsidyPalletId::get().into_account_truncating()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate as origin_chain_emission;
    use frame_support::traits::fungible::Inspect;
    use frame_support::traits::{FindAuthor, Hooks};
    use frame_support::{
        assert_noop, assert_ok, construct_runtime, derive_impl, parameter_types, PalletId,
    };
    use sp_runtime::{AccountId32, BuildStorage, DispatchError};

    type Block = frame_system::mocking::MockBlock<Test>;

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
    }

    /// FindAuthor de prueba: devuelve siempre ALICE como autor del bloque.
    pub struct MockFindAuthor;
    impl FindAuthor<AccountId32> for MockFindAuthor {
        fn find_author<'a, I>(_digests: I) -> Option<AccountId32>
        where
            I: 'a + IntoIterator<Item = (sp_runtime::ConsensusEngineId, &'a [u8])>,
        {
            Some(AccountId32::new([1u8; 32]))
        }
    }

    parameter_types! {
        pub const BlockRewardCfg: u128 = 1_000;
        pub const AuthorShareBpsCfg: u16 = 7_000; // 70%
        pub const TreasuryShareBpsCfg: u16 = 2_000; // 20% (subsidy = 10% residual)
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
        type TreasuryPalletId = TreasuryPid;
        type SubsidyPalletId = SubsidyPid;
    }

    fn new_test_ext() -> sp_io::TestExternalities {
        let storage = frame_system::GenesisConfig::<Test>::default()
            .build_storage()
            .expect("genesis builds");
        let mut ext: sp_io::TestExternalities = storage.into();
        ext.execute_with(|| System::set_block_number(1));
        ext
    }

    fn author() -> AccountId32 {
        AccountId32::new([1u8; 32])
    }

    #[test]
    fn block_reward_minted_and_split_correctly() {
        new_test_ext().execute_with(|| {
            let treasury = Emission::treasury_account();
            let subsidy = Emission::subsidy_account();

            // Pre: autor/treasury/subsidy en 0 (no genesis-funded).
            assert_eq!(<Balances as Inspect<_>>::balance(&author()), 0);
            assert_eq!(Emission::total_emitted(), 0);

            // Un bloque: mintea 1000 → autor 700, treasury 200, subsidy 100.
            <Emission as Hooks<u64>>::on_initialize(1);

            assert_eq!(<Balances as Inspect<_>>::balance(&author()), 700);
            assert_eq!(<Balances as Inspect<_>>::balance(&treasury), 200);
            assert_eq!(<Balances as Inspect<_>>::balance(&subsidy), 100);
            assert_eq!(Emission::total_emitted(), 1000);
        });
    }

    #[test]
    fn emission_accumulates_over_blocks() {
        new_test_ext().execute_with(|| {
            <Emission as Hooks<u64>>::on_initialize(1);
            <Emission as Hooks<u64>>::on_initialize(2);
            <Emission as Hooks<u64>>::on_initialize(3);

            // 3 bloques × 1000 = 3000 emitido; autor acumula 3 × 700 = 2100.
            assert_eq!(Emission::total_emitted(), 3_000);
            assert_eq!(<Balances as Inspect<_>>::balance(&author()), 2_100);
        });
    }

    #[test]
    fn split_no_pierde_por_redondeo() {
        new_test_ext().execute_with(|| {
            // author + treasury + subsidy == reward exacto (el residual al subsidy).
            <Emission as Hooks<u64>>::on_initialize(1);
            let treasury = Emission::treasury_account();
            let subsidy = Emission::subsidy_account();
            let total = <Balances as Inspect<_>>::balance(&author())
                + <Balances as Inspect<_>>::balance(&treasury)
                + <Balances as Inspect<_>>::balance(&subsidy);
            assert_eq!(total, 1_000, "el reparto no pierde unidades");
        });
    }

    // ─── Kill-switch de governance (FIX-6 Stage 2b — anti-doble-emisión) ──

    #[test]
    fn kill_switch_default_inactivo_emite_normal() {
        new_test_ext().execute_with(|| {
            // Default: EmissionPaused == false ⇒ emite con normalidad (cero regresión).
            assert!(!Emission::emission_paused());
            <Emission as Hooks<u64>>::on_initialize(1);
            assert_eq!(Emission::total_emitted(), 1_000);
        });
    }

    #[test]
    fn kill_switch_pausa_detiene_el_mint() {
        new_test_ext().execute_with(|| {
            assert_ok!(Emission::set_emission_paused(RuntimeOrigin::root(), true));
            // Pausada: on_initialize NO mintea nada.
            <Emission as Hooks<u64>>::on_initialize(1);
            assert_eq!(Emission::total_emitted(), 0, "pausada: cero emisión");
            assert_eq!(<Balances as Inspect<_>>::balance(&author()), 0);
        });
    }

    #[test]
    fn kill_switch_reanuda_restaura_el_mint() {
        new_test_ext().execute_with(|| {
            assert_ok!(Emission::set_emission_paused(RuntimeOrigin::root(), true));
            <Emission as Hooks<u64>>::on_initialize(1);
            assert_eq!(Emission::total_emitted(), 0);
            // Reanudar → vuelve a emitir.
            assert_ok!(Emission::set_emission_paused(RuntimeOrigin::root(), false));
            <Emission as Hooks<u64>>::on_initialize(2);
            assert_eq!(Emission::total_emitted(), 1_000, "reanudada: emite de nuevo");
        });
    }

    #[test]
    fn kill_switch_preserva_total_emitted_al_pausar() {
        new_test_ext().execute_with(|| {
            // Emite 2 bloques, luego pausa: el histórico TotalEmitted se preserva.
            <Emission as Hooks<u64>>::on_initialize(1);
            <Emission as Hooks<u64>>::on_initialize(2);
            assert_eq!(Emission::total_emitted(), 2_000);
            assert_ok!(Emission::set_emission_paused(RuntimeOrigin::root(), true));
            <Emission as Hooks<u64>>::on_initialize(3);
            assert_eq!(Emission::total_emitted(), 2_000, "pausar no reescribe el histórico");
        });
    }

    #[test]
    fn kill_switch_solo_root() {
        new_test_ext().execute_with(|| {
            let alguien = RuntimeOrigin::signed(AccountId32::new([9u8; 32]));
            assert_noop!(
                Emission::set_emission_paused(alguien, true),
                DispatchError::BadOrigin
            );
            // No cambió el estado.
            assert!(!Emission::emission_paused());
        });
    }

    #[test]
    fn kill_switch_idempotencia_rechazada() {
        new_test_ext().execute_with(|| {
            // Ya está activa (false); pedir false otra vez = no-op rechazado.
            assert_noop!(
                Emission::set_emission_paused(RuntimeOrigin::root(), false),
                Error::<Test>::EmissionPauseUnchanged
            );
            // Pausar OK, repausar = rechazado.
            assert_ok!(Emission::set_emission_paused(RuntimeOrigin::root(), true));
            assert_noop!(
                Emission::set_emission_paused(RuntimeOrigin::root(), true),
                Error::<Test>::EmissionPauseUnchanged
            );
        });
    }
}
