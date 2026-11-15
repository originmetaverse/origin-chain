//! # pallet-origin-emission — FIX-6 Stage 1: emisión que paga a los validadores
//!
//! Cierra el crítico V2-CA2 del audit: la cadena NO tenía emisión (Aura PoA
//! mintea 0), así que los validadores ganaban **0 OGC**. En cada bloque se
//! **libera** un `BlockReward` **desde el pool Ecosystem** (el 40% = 400M
//! pre-asignado en génesis) y se reparte:
//!
//! - **Autor** (el validador Aura que produjo el bloque) — el grueso.
//! - **Treasury** (la cuenta-tesorería de governance, og/gvtry) — financia DAO.
//! - **Subsidy pool** (proof-of-equity, og/subsy) — financia el subsidio de
//!   hardware anti-clasista (Inmutable #16).
//!
//! ## TECHO DURO 1B (David ratificó 2026-07-03, Opción A)
//!
//! La emisión **TRANSFIERE del pool Ecosystem finito, NUNCA `mint_into`**. La
//! aserción de compilación fija la oferta en 1.000M OGC; mintear violaría esa
//! constitución matemática. Por eso las "recompensas" son en realidad una
//! **liberación programada y finita**: el pool de 400M se agota matemáticamente
//! en ~7.6 años (10 OGC/bloque × ~5.256M bloques/año ≈ 52.6M/año; `BlockReward`
//! es el dial que ajusta el horizonte), y a partir
//! de ahí los validadores se sostienen puramente del reciclaje de la economía
//! circular (fees, marketplace). El total issuance JAMÁS crece — el BM V2 se
//! cumple a rajatabla. Cuando el pool no cubre el reward completo, se libera lo
//! que quede y se emite `EcosystemPoolDepleted` una vez.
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
//! (Root) que detiene esta liberación per-block. Sirve hoy como freno de
//! emergencia de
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

/// Weights canonical (INTERIM hand-derived DB-aware — ver `weights.rs` §Estado).
pub mod weights;
pub use weights::WeightInfo;

/// Benchmarks canonical (FRAME v2) — solo bajo `runtime-benchmarks`.
#[cfg(feature = "runtime-benchmarks")]
mod benchmarking;

/// Lo que los benchmarks del hook necesitan del runtime: que `FindAuthor` encuentre (o no) un
/// autor en el bloque que se mide. En Aura eso es un pre-digest con el slot; en el mock, otra cosa.
/// Sin esto el benchmark mediría el camino «sin autor» creyendo medir la liberación.
#[cfg(feature = "runtime-benchmarks")]
pub trait BenchmarkHelper<AccountId> {
    /// Deja en el bloque actual lo que `FindAuthor` lee para dar con un autor, y devuelve la
    /// cuenta que encontrará.
    fn preparar_autor() -> AccountId;
    /// Deja el bloque actual sin autor que `FindAuthor` pueda encontrar.
    fn sin_autor();
}

/// Mock runtime canonical (cfg test) — extraído para reuso del benchmark test-suite.
#[cfg(test)]
pub mod mock;

extern crate alloc;

#[frame_support::pallet]
pub mod pallet {
    use frame_support::pallet_prelude::*;
    use frame_support::storage::with_storage_layer;
    use frame_support::traits::fungible::{Balanced, Credit, Inspect, Mutate};
    use frame_support::traits::tokens::{Fortitude, Precision, Preservation};
    use frame_support::traits::{FindAuthor, Imbalance};
    use frame_support::PalletId;
    use frame_system::pallet_prelude::*;
    use sp_runtime::traits::AccountIdConversion;
    // Trait de weights en scope para resolver `T::WeightInfo::<method>()`.
    use crate::weights::WeightInfo;

    /// StorageVersion en código (FIX-2 lifecycle): arranca en 0 (genesis).
    const STORAGE_VERSION: StorageVersion = StorageVersion::new(0);

    /// Configuración del pallet de emisión.
    #[pallet::config]
    pub trait Config: frame_system::Config {
        /// Runtime event type.
        type RuntimeEvent: From<Event<Self>> + IsType<<Self as frame_system::Config>::RuntimeEvent>;

        /// Currency de la que se LIBERA (desde el pool Ecosystem). El reparto
        /// retira un crédito existente y lo resuelve en los destinatarios
        /// (`Balanced`). El pallet JAMÁS llama `mint_into` — el
        /// techo duro de 1B se preserva porque la emisión mueve OGC existentes,
        /// no acuña nuevos (David 2026-07-03, Opción A).
        type Currency: Mutate<Self::AccountId, Balance = u128> + Balanced<Self::AccountId>;

        /// Cómo encontrar el autor del bloque. En el runtime se cablea con la
        /// FindAuthor de Aura (pallet_session::FindAccountFromAuthorIndex).
        type FindAuthor: FindAuthor<Self::AccountId>;

        /// Recompensa por bloque en base units OGC (calibra el ritmo de
        /// liberación; el pool finito lo agota en ~7.6 años).
        #[pallet::constant]
        type BlockReward: Get<u128>;

        /// PalletId del pool Ecosystem (40% = 400M pre-asignado en génesis). La
        /// fuente FINITA de la que se liberan las recompensas de bloque.
        #[pallet::constant]
        type EcosystemPalletId: Get<PalletId>;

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

        /// Weight information canonical para los extrinsics de este pallet.
        type WeightInfo: crate::weights::WeightInfo;

        /// Prepara el autor del bloque en los benchmarks del hook (ver [`crate::BenchmarkHelper`]).
        #[cfg(feature = "runtime-benchmarks")]
        type BenchmarkHelper: crate::BenchmarkHelper<Self::AccountId>;
    }

    /// Pallet definition.
    #[pallet::pallet]
    #[pallet::storage_version(STORAGE_VERSION)]
    pub struct Pallet<T>(_);

    /// Total OGC liberado acumulado del pool Ecosystem (tracking on-chain del
    /// avance hacia el agotamiento del techo duro; NO es inflación — es
    /// redistribución de OGC pre-existentes).
    #[pallet::storage]
    #[pallet::getter(fn total_emitted)]
    pub type TotalEmitted<T> = StorageValue<_, u128, ValueQuery>;

    /// Flag one-shot: `true` una vez que el pool Ecosystem dejó de cubrir un
    /// `BlockReward` completo (techo duro alcanzado). Evita re-emitir el evento
    /// `EcosystemPoolDepleted` cada bloque. Default `false` (Rust bool default,
    /// sin migración — como `EmissionPaused`).
    #[pallet::storage]
    #[pallet::getter(fn depletion_announced)]
    pub type DepletionAnnounced<T> = StorageValue<_, bool, ValueQuery>;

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
        /// Block reward LIBERADO del pool Ecosystem y repartido autor/treasury/
        /// subsidy (transfer, no mint — techo duro 1B intacto).
        BlockRewardReleased {
            /// El validador Aura autor del bloque.
            author: T::AccountId,
            /// Monto liberado al autor.
            author_amount: u128,
            /// Monto liberado al treasury.
            treasury_amount: u128,
            /// Monto liberado al subsidy pool.
            subsidy_amount: u128,
        },
        /// El pool Ecosystem se agotó (techo duro alcanzado): dejó de cubrir un
        /// `BlockReward` completo. Se emite UNA vez. A partir de aquí los
        /// validadores se sostienen de la economía circular (fees/marketplace).
        EcosystemPoolDepleted {
            /// Total liberado del pool a lo largo de su vida (~400M).
            total_released: u128,
        },
        /// El kill-switch de emisión cambió (Root). `paused=true` detiene la
        /// liberación por bloque.
        EmissionPauseChanged {
            /// Nuevo estado: `true` = emisión pausada, `false` = activa.
            paused: bool,
        },
        /// No se pudo entregar o devolver el reparto sin perder saldo. Todo el
        /// movimiento se revierte y el saldo queda en el pool para otro bloque.
        BlockRewardDeferred {
            /// Reparto intentado (nunca superior a `BlockReward`).
            reward: u128,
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
        /// Guard de integridad (audit ultra 2026-07-02): las shares autor +
        /// treasury JAMÁS pueden exceder 100% — el residual es el subsidy pool
        /// (`subsidy = reward − author − treasury`). Si un futuro cambio de
        /// config las hiciera sumar > 10_000 bps, el `saturating_sub` daría
        /// subsidy = 0 SILENCIOSAMENTE. Esto lo convierte en un fallo ruidoso
        /// en el build/integrity-check del runtime.
        fn integrity_test() {
            assert!(
                T::AuthorShareBps::get().saturating_add(T::TreasuryShareBps::get()) <= 10_000,
                "emisión: AuthorShareBps + TreasuryShareBps no pueden exceder 100% \
                 (el residual es el subsidy pool #16)"
            );
        }

        /// Cada bloque: identifica al autor Aura (desde los pre-runtime digests),
        /// libera el BlockReward del pool Ecosystem y lo reparte. Si no hay autor
        /// (e.g. bloque de inherentes sin pre-digest), no libera.
        fn on_initialize(_n: BlockNumberFor<T>) -> Weight {
            // Kill-switch (governance): si la emisión está pausada, no libera nada.
            // Lee 1 storage value; default `false` ⇒ activa (cero regresión).
            if EmissionPaused::<T>::get() {
                return T::WeightInfo::on_initialize_pausado();
            }
            let digest = <frame_system::Pallet<T>>::digest();
            let pre_runtime = digest.logs.iter().filter_map(|d| d.as_pre_runtime());
            if let Some(author) = T::FindAuthor::find_author(pre_runtime) {
                let pool = Self::ecosystem_account();
                // TECHO DURO 1B: liberamos del pool FINITO, jamás minteamos.
                // Expendable = el pool puede vaciarse hasta 0 (es su destino en
                // ~7.6 años). Liberamos hasta lo que quede disponible.
                let available = T::Currency::reducible_balance(
                    &pool,
                    Preservation::Expendable,
                    Fortitude::Polite,
                );
                // Si queda un resto inferior a ED después del reward, no se
                // destruye como polvo: conservar ED y terminar en otro bloque.
                let (reward, preservation) = if available <= T::BlockReward::get() {
                    (available, Preservation::Expendable)
                } else {
                    (
                        T::BlockReward::get().min(T::Currency::reducible_balance(
                            &pool,
                            Preservation::Preserve,
                            Fortitude::Polite,
                        )),
                        Preservation::Preserve,
                    )
                };
                if reward > 0 {
                    // Un solo retiro evita reapear la fuente entre las tres
                    // fracciones. Un crédito que no se entregue vuelve al pool;
                    // si esa devolución tampoco cabe, se revierte TODO.
                    let (author_moved, treasury_moved, subsidy_moved) =
                        match with_storage_layer(|| {
                            Self::release(&pool, &author, reward, preservation)
                        }) {
                            Ok(moved) => moved,
                            Err(_) => {
                                Self::deposit_event(Event::BlockRewardDeferred { reward });
                                (0, 0, 0)
                            }
                        };

                    let released = author_moved
                        .saturating_add(treasury_moved)
                        .saturating_add(subsidy_moved);
                    if released > 0 {
                        TotalEmitted::<T>::mutate(|t| *t = t.saturating_add(released));
                        Self::deposit_event(Event::BlockRewardReleased {
                            author,
                            author_amount: author_moved,
                            treasury_amount: treasury_moved,
                            subsidy_amount: subsidy_moved,
                        });
                    }
                }
                // Anuncio one-shot: el pool ya no cubre un BlockReward completo
                // (techo duro alcanzado). A partir de aquí, economía circular.
                if available < T::BlockReward::get() && !DepletionAnnounced::<T>::get() {
                    DepletionAnnounced::<T>::put(true);
                    Self::deposit_event(Event::EcosystemPoolDepleted {
                        total_released: TotalEmitted::<T>::get(),
                    });
                }
                return Self::peso_con_autor();
            }
            T::WeightInfo::on_initialize_sin_autor()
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
        #[pallet::weight(T::WeightInfo::set_emission_paused())]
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
        /// Lo que cobra el hook cuando hay autor: el MÁXIMO de los seis caminos medidos (normal,
        /// la cola que conserva el ED, el agotamiento, la devolución parcial, el rollback entero y
        /// el pool vacío). Qué camino toca sólo se sabe después de leer el pool, y cobrar el máximo
        /// nunca deja el bloque por debajo de lo que de verdad cuesta.
        pub fn peso_con_autor() -> Weight {
            T::WeightInfo::on_initialize_normal()
                .max(T::WeightInfo::on_initialize_cola())
                .max(T::WeightInfo::on_initialize_agota())
                .max(T::WeightInfo::on_initialize_devolucion())
                .max(T::WeightInfo::on_initialize_rollback())
                .max(T::WeightInfo::on_initialize_pool_vacio())
        }

        fn release(
            pool: &T::AccountId,
            author: &T::AccountId,
            reward: u128,
            preservation: Preservation,
        ) -> Result<(u128, u128, u128), DispatchError> {
            let issuance = T::Currency::total_issuance();
            let before = T::Currency::balance(pool);
            let credit = T::Currency::withdraw(
                pool,
                reward,
                Precision::Exact,
                preservation,
                Fortitude::Polite,
            )?;
            let (a, rest) =
                credit.split(reward.saturating_mul(T::AuthorShareBps::get() as u128) / 10_000);
            let (t, s) =
                rest.split(reward.saturating_mul(T::TreasuryShareBps::get() as u128) / 10_000);
            let mut returned = Credit::<T::AccountId, T::Currency>::zero();
            // Los eventos son los de `Balanced`: un `Withdraw` del pool y un
            // `Deposit` por destinatario (y otro al pool si algo vuelve), como el
            // reparto de comisiones de FRAME. NO se añade un `Transfer`: un
            // indexador que suma los eventos de Balances contaría dos veces cada
            // pago (Charon, 14-nov, medido con el runtime real).
            let mut deliver = |who: &T::AccountId, c: Credit<T::AccountId, T::Currency>| {
                let amount = c.peek();
                // Lo que se pagaría al propio pool no es emisión; un crédito
                // vacío no se resuelve, para no dejar un `Deposit` de 0.
                if amount == 0 || who == pool {
                    returned.subsume(c);
                    return 0;
                }
                match T::Currency::resolve(who, c) {
                    Ok(()) => amount,
                    Err(c) => {
                        returned.subsume(c);
                        0
                    }
                }
            };
            let moved = (
                deliver(author, a),
                deliver(&Self::treasury_account(), t),
                deliver(&Self::subsidy_account(), s),
            );
            if returned.peek() > 0 {
                T::Currency::resolve(pool, returned)
                    .map_err(|_| DispatchError::Other("emission: no cabe devolver el reparto"))?;
            }
            ensure!(
                T::Currency::total_issuance() == issuance
                    && before.checked_sub(T::Currency::balance(pool))
                        == Some(moved.0 + moved.1 + moved.2),
                DispatchError::Other("emission: reparto no conservativo")
            );
            Ok(moved)
        }

        /// Cuenta del pool Ecosystem (40% = 400M en génesis) — la fuente FINITA
        /// de la que se liberan las recompensas de bloque (techo duro 1B).
        pub fn ecosystem_account() -> T::AccountId {
            T::EcosystemPalletId::get().into_account_truncating()
        }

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
    // Mock extraído a `crate::mock` (ver mock.rs) — reusado por el benchmark
    // test-suite. El glob trae Test/System/Balances/Emission/RuntimeOrigin +
    // helpers (new_test_ext, author, ecosystem_account, …).
    use crate::mock::*;
    use frame_support::traits::fungible::Inspect;
    use frame_support::traits::Hooks;
    use frame_support::{assert_noop, assert_ok};
    use sp_runtime::{AccountId32, DispatchError};

    #[test]
    fn block_reward_released_and_split_correctly() {
        new_test_ext().execute_with(|| {
            let pool = Emission::ecosystem_account();
            let treasury = Emission::treasury_account();
            let subsidy = Emission::subsidy_account();

            // Pre: pool 1M, autor/treasury/subsidy en 0.
            assert_eq!(<Balances as Inspect<_>>::balance(&pool), 1_000_000);
            assert_eq!(<Balances as Inspect<_>>::balance(&author()), 0);
            assert_eq!(Emission::total_emitted(), 0);
            let issuance_before = <Balances as Inspect<_>>::total_issuance();

            // Un bloque: libera 1000 del pool → autor 700, treasury 200, subsidy 100.
            <Emission as Hooks<u64>>::on_initialize(1);

            assert_eq!(<Balances as Inspect<_>>::balance(&author()), 700);
            assert_eq!(<Balances as Inspect<_>>::balance(&treasury), 200);
            assert_eq!(<Balances as Inspect<_>>::balance(&subsidy), 100);
            assert_eq!(Emission::total_emitted(), 1000);
            // TECHO DURO: el pool bajó 1000; el total issuance NO cambió (transfer).
            assert_eq!(<Balances as Inspect<_>>::balance(&pool), 999_000);
            assert_eq!(
                <Balances as Inspect<_>>::total_issuance(),
                issuance_before,
                "transfer no acuña: issuance constante"
            );
        });
    }

    #[test]
    fn emission_accumulates_over_blocks() {
        new_test_ext().execute_with(|| {
            let pool = Emission::ecosystem_account();
            <Emission as Hooks<u64>>::on_initialize(1);
            <Emission as Hooks<u64>>::on_initialize(2);
            <Emission as Hooks<u64>>::on_initialize(3);

            // 3 bloques × 1000 = 3000 liberado; autor acumula 3 × 700 = 2100.
            assert_eq!(Emission::total_emitted(), 3_000);
            assert_eq!(<Balances as Inspect<_>>::balance(&author()), 2_100);
            assert_eq!(<Balances as Inspect<_>>::balance(&pool), 997_000);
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

    // ─── Techo duro 1B: el pool finito se agota y la emisión para ──────────

    #[test]
    fn hard_cap_pool_se_agota_y_para() {
        // Pool = 2500 = 2.5 rewards. Bloque 1: 1000 (pool 1500). Bloque 2: 1000
        // (pool 500). Bloque 3: solo 500 disponible → libera 500 (pool 0) +
        // anuncia agotamiento. Bloque 4: 0 disponible → nada.
        new_test_ext_with_pool(2_500).execute_with(|| {
            let pool = Emission::ecosystem_account();
            let issuance = <Balances as Inspect<_>>::total_issuance();

            <Emission as Hooks<u64>>::on_initialize(1);
            assert_eq!(<Balances as Inspect<_>>::balance(&pool), 1_500);
            <Emission as Hooks<u64>>::on_initialize(2);
            assert_eq!(<Balances as Inspect<_>>::balance(&pool), 500);
            assert!(!Emission::depletion_announced());

            // Bloque 3: libera el remanente parcial (500) y anuncia agotamiento.
            <Emission as Hooks<u64>>::on_initialize(3);
            assert_eq!(<Balances as Inspect<_>>::balance(&pool), 0);
            assert!(Emission::depletion_announced());

            // Bloque 4+: pool seco, cero liberación adicional.
            <Emission as Hooks<u64>>::on_initialize(4);
            assert_eq!(<Balances as Inspect<_>>::balance(&pool), 0);

            // TECHO DURO: total liberado == pool inicial, NUNCA más; issuance intacto.
            assert_eq!(Emission::total_emitted(), 2_500);
            assert_eq!(<Balances as Inspect<_>>::total_issuance(), issuance);
        });
    }

    #[test]
    fn integrity_test_shares_no_exceden_100pct() {
        new_test_ext().execute_with(|| {
            // Mock: 7000 + 2000 = 9000 ≤ 10000 ⇒ pasa (el residual 1000 = subsidy).
            <Emission as Hooks<u64>>::integrity_test();
        });
    }

    #[test]
    fn depletion_event_se_anuncia_una_sola_vez() {
        new_test_ext_with_pool(500).execute_with(|| {
            // Pool < 1 reward desde el inicio: bloque 1 libera 500 y anuncia.
            <Emission as Hooks<u64>>::on_initialize(1);
            assert!(Emission::depletion_announced());
            let emitted = Emission::total_emitted();
            // Bloques siguientes: flag ya en true ⇒ no re-anuncia, no re-libera.
            <Emission as Hooks<u64>>::on_initialize(2);
            <Emission as Hooks<u64>>::on_initialize(3);
            assert_eq!(
                Emission::total_emitted(),
                emitted,
                "pool seco: sin más liberación"
            );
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
            // Pausada: on_initialize NO libera nada.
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
            assert_eq!(
                Emission::total_emitted(),
                1_000,
                "reanudada: emite de nuevo"
            );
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
            assert_eq!(
                Emission::total_emitted(),
                2_000,
                "pausar no reescribe el histórico"
            );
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
