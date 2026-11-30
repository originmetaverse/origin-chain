//! # pallet-origin-fees — Phase 2.4 COMPLETE v0.0.23 + Runtime API canonical
//!
//! Cross-pillar fee economy pallet canonical per OCAFB-1..7 + Mathi
//! `OitFeeSchedule` consumer. Joint DC `origin_chain_amis_fee_bridge_v1`
//! (`drawer_wing_palace_design_contracts_f024b8611caab85cc8a5ed5a`) abierto
//! 2026-05-24 (Mathi+Charon joint, **6/7 firmas** sesión 3+, deadline 2026-06-21).
//!
//! ## Status canonical: v0.0.23 — Runtime API FeesApi → Phase 2.4 COMPLETE 7/7 OCAFB 🎉
//!
//! Este crate provee:
//! - Vendor copy `OitFeeSchedule` trait (Mathi commit `ce4fafb`) ✅
//! - Vendor copy `subsidy_basis_points` const fn (OCAFB-3 matrix) ✅
//! - Vendor copy `entitlement_unlocked` const fn (OCAFB-4 matrix) ✅
//! - Vendor copy `compute_fee` formula (OCAFB-5) ✅
//! - Vendor copy `OitFeeScheduleMock` test harness (OCAFB-6) ✅
//! - Pallet Config trait canonical ✅
//! - Storage `AccountFees<StorageMap>` con saturating arithmetic ✅
//! - Events canonical `FeeCharged` + `FeeRefunded` + `EntitlementBlocked` ✅
//! - Errors canonical (mirror PROV pattern Phase 2.1) ✅
//! - **Real `compute_fee_for_action` dispatchable canonical (v0.0.22) ✅**
//! - **Mock runtime + 10 integration tests E2E canonical (v0.0.22, pattern v0.0.18 mirror) ✅**
//! - Pure `query_fee` helper canonical para Runtime API consumer (v0.0.22 ✅, exposed v0.0.23)
//!
//! ## Lo que NO funciona aún (v0.0.23 Runtime API)
//!
//! - Runtime API canonical `FeesApi.query_fee_for_action` read-only RPC declaration + runtime impl (v0.0.23)
//!
//! ## Roadmap canonical post-v0.0.22
//!
//! 1. v0.0.20: Scaffold trait-first compile-only canonical ✅
//! 2. v0.0.21: Wired runtime composition Index 8 canonical ✅
//! 3. **v0.0.22 (ESTA)**: Real `compute_fee_for_action` impl + mock runtime integration tests E2E ✅
//! 4. **v0.0.23**: Runtime API `FeesApi` declaration + impl en runtime canonical
//! 5. **v0.1.0** (post Q3 2026 testnet): full integration end-to-end
//!
//! ## Cross-pillar consumers canonical desbloqueados (post-impl)
//!
//! - Mathi AMIS sessions: pricing queries via `FeesApi.query_fee_for_action`
//! - Irhis Web pricing display: client-side fee preview pre-tx
//! - Trinity (Phanes) asset mesh: per-attestation cost preview
//! - Codex (.odoc) Vault tier: per-attestation cost estimate
//! - Atelier (Marihan) Skill Library Zona 6: per-skill mint fee preview
//! - Origindocs academic IP: per-doc attestation cost (Inmutable #16 anti-clasista)

#![cfg_attr(not(feature = "std"), no_std)]
#![warn(missing_docs)]

pub use pallet::*;

/// Weights canonical (INTERIM hand-derived DB-aware — ver `weights.rs` §Estado).
pub mod weights;
pub use weights::WeightInfo;

/// Benchmarks canonical (FRAME v2) — solo bajo `runtime-benchmarks`.
#[cfg(feature = "runtime-benchmarks")]
mod benchmarking;

/// Vendor copy temporal Mathi `OitFeeSchedule` (cross-workspace boundary).
pub mod fee_schedule;

/// FIX-6 Stage 2a — fee unificado: `OriginFeeAdapter` (OnChargeTransaction
/// custom) + `unified_fee` (OCAFB-5 en u128, outcome tipado) + clasificador
/// call→ChainAction. Pone los Inmutables #16/#37 en el fee-path VIVO y
/// consume el subsidy pool `og/subsy` (cierra el crítico V2-CA3).
pub mod unified;

/// Re-export canonical types desde origin-chain-types para consumers.
pub use fee_schedule::{
    arc_mock, compute_fee, entitlement_unlocked, subsidy_basis_points, OitFeeSchedule,
    OitFeeScheduleMock,
};
pub use origin_chain_types::{ChainAction, HardwareTier, SubscriptionTier};
pub use unified::{
    unified_fee, ChargeInfo, ClassifyChainAction, EffectiveFeeQuote, FeeOutcome, OriginFeeAdapter,
    ENTITLEMENT_BLOCKED_TX_CODE,
};

/// OCAFB-7 canonical: Runtime API canonical para cross-pillar consumers + light clients.
///
/// Permite query canonical de fee preview canonical sin necesidad de full node
/// access — light client envía `(action, base, hw, sub)` → recibe `u64` fee
/// canonical computed via vendor `compute_fee()` formula.
///
/// Consumers canonical:
/// - Mathi AMIS pricing display (per-session fee estimate canonical)
/// - Irhis Web pricing preview canonical (pre-tx user education)
/// - Trinity asset gallery (per-attestation cost preview canonical)
/// - Codex .odoc Vault tier (per-attestation cost estimate canonical)
/// - Atelier Skill Library Zona 6 (per-skill mint fee preview canonical)
/// - Origindocs academic IP (per-doc attestation cost Inmutable #16 canonical)
///
/// Future Phase 2.5 expansion canonical:
/// - `query_account_history(account) -> Option<FeeHistory>` (telemetry pagination)
/// - `query_fee_batch(actions) -> Vec<u64>` (bulk pricing canonical)
/// - `query_subsidy_eligible(account, action) -> bool` (subsidy check canonical)
sp_api::decl_runtime_apis! {
    /// Cotización de Origin Wallet en el estado del bloque consultado.
    pub trait EffectiveFeesApi<Extrinsic> where Extrinsic: parity_scale_codec::Codec {
        /// Recibe una plantilla de extrinsic firmado con llamada, cuenta, nonce, era y tip.
        /// La firma puede ser un placeholder del mismo tipo. La cotización usa su longitud
        /// codificada y peso completos. No valida la firma ni reserva saldo o cupo.
        ///
        /// Wallet guarda el hash y el número del bloque consultado junto con la respuesta.
        /// Antes de firmar vuelve a cotizar si han pasado 64 bloques, si alcanzó
        /// `ventana_termina_en` o si detecta un cambio de `version_politica` o de versión
        /// del runtime. `maximo` se calcula con el perfil de la cuenta en ese bloque.
        fn quote_effective_fee(extrinsic: Extrinsic) -> Result<
            crate::EffectiveFeeQuote<sp_runtime::traits::NumberFor<Block>>,
            sp_runtime::transaction_validity::TransactionValidityError,
        >;
    }

    /// Fees runtime API canonical canonical (OCAFB-7).
    pub trait FeesApi {
        /// Query fee canonical para `(action, base, hw, sub)` sin storage write.
        ///
        /// Returns `u64` fee canonical computed via OCAFB-5 formula (3-step:
        /// full subsidy → 0, blocked entitlement → u64::MAX, basis points math).
        /// Read-only canonical sin transaction fee canonical (off-chain via RPC).
        fn query_fee_for_action(
            action: origin_chain_types::ChainAction,
            base: u64,
            hw: origin_chain_types::HardwareTier,
            sub: origin_chain_types::SubscriptionTier,
        ) -> u64;

        /// Query fee canonical para `(action, base)` usando el `TierProfile`
        /// REAL on-chain del `account` (storage `TierProfiles`, NUNCA
        /// caller-supplied — alineado con el fee-path vivo `OriginFeeAdapter`).
        /// Un account sin perfil asignado usa el default conservador
        /// (`Desktop + Free`, ValueQuery). Read-only canonical (off-chain RPC).
        /// Cierra el gap "el cliente adivinaba hw/sub": ahora la estimación es
        /// la misma fórmula sobre el MISMO tier que cobra la cadena.
        fn query_fee_for_account(
            action: origin_chain_types::ChainAction,
            base: u64,
            account: origin_chain_types::AccountId,
        ) -> u64;
    }
}

#[frame_support::pallet]
pub mod pallet {
    use alloc::vec::Vec;
    use frame_support::pallet_prelude::*;
    use frame_system::pallet_prelude::*;
    use origin_chain_types::{ChainAction, HardwareTier, SubscriptionTier};
    // Trait de weights en scope para resolver `T::WeightInfo::<method>()`.
    use crate::weights::WeightInfo;

    /// Pallet configuration trait canonical.
    ///
    /// Per joint DC OCAFB + ADR-0057 trait-seam discipline. FIX-6 Stage 2a
    /// añade `SubsidyPalletId`: el adapter `OriginFeeAdapter` deriva de aquí
    /// la cuenta del subsidy pool `og/subsy` (la MISMA constante del runtime
    /// que alimenta la emisión Stage 1 — nunca re-declarar el literal).
    #[pallet::config]
    pub trait Config: frame_system::Config {
        /// Runtime event type canonical wired into `RuntimeEvent` aggregate.
        type RuntimeEvent: From<Event<Self>>
            + IsType<<Self as frame_system::Config>::RuntimeEvent>;

        /// PalletId del subsidy pool (`og/subsy`, proof-of-equity Inmutable
        /// #16). El runtime cablea la MISMA constante que usa la emisión
        /// (Index 13) para que pool-alimentación y pool-consumo apunten a la
        /// misma cuenta determinística.
        #[pallet::constant]
        type SubsidyPalletId: Get<frame_support::PalletId>;

        /// Weight information canonical para los extrinsics de este pallet.
        type WeightInfo: crate::weights::WeightInfo;
    }

    /// Pallet definition canonical.
    ///
    /// v0.0.20 scaffold: storage layout canonical + Config + Events + Errors +
    /// scaffold dispatchable. Real impl wire-up Mathi `OitFeeSchedule` trait
    /// vía Config canonical viene en v0.0.22.
    /// StorageVersion en código (FIX-2 lifecycle, audit V1-H2/V2-CA2).
    /// v1: FIX-6 Stage 2a añade `TierProfiles` (ValueQuery con default —
    /// no requiere migración de datos, bump por higiene de lifecycle).
    const STORAGE_VERSION: StorageVersion = StorageVersion::new(2);

    #[pallet::pallet]
    #[pallet::storage_version(STORAGE_VERSION)]
    pub struct Pallet<T>(_);

    #[derive(Encode, Decode, DecodeWithMemTracking, MaxEncodedLen, TypeInfo, Clone, Copy)]
    pub struct SubsidyPolicy<BlockNumber> {
        pub version: u32,
        pub quota: u32,
        pub window_blocks: BlockNumber,
        pub anchor: BlockNumber,
    }

    #[derive(Encode, Decode, DecodeWithMemTracking, MaxEncodedLen, TypeInfo, Clone, Copy)]
    pub struct SubsidyUsage<BlockNumber> {
        pub version: u32,
        pub window: BlockNumber,
        pub used: u32,
    }

    pub(crate) struct SubsidyWindow<BlockNumber> {
        pub(crate) policy: SubsidyPolicy<BlockNumber>,
        pub(crate) now: BlockNumber,
        pub(crate) elapsed: BlockNumber,
        window: BlockNumber,
        pub(crate) used: u32,
    }

    impl<BlockNumber: Copy> SubsidyWindow<BlockNumber> {
        pub(crate) fn next_use(&self) -> Option<SubsidyUsage<BlockNumber>> {
            (self.used < self.policy.quota).then(|| SubsidyUsage {
                version: self.policy.version,
                window: self.window,
                used: self.used + 1,
            })
        }
    }

    #[pallet::storage]
    pub type FreeSubsidyPolicy<T: Config> = StorageValue<_, SubsidyPolicy<BlockNumberFor<T>>>;

    #[pallet::storage]
    pub type FreeSubsidyUsage<T: Config> =
        StorageMap<_, Blake2_128Concat, T::AccountId, SubsidyUsage<BlockNumberFor<T>>>;

    #[pallet::hooks]
    impl<T: Config> Hooks<BlockNumberFor<T>> for Pallet<T> {
        fn on_runtime_upgrade() -> Weight {
            use sp_runtime::traits::{One, Saturating};

            // El paso de v0 a v1 añadió perfiles sin migración del marcador.
            let previous = Self::on_chain_storage_version();
            if previous != StorageVersion::new(0) && previous != StorageVersion::new(1) {
                return T::DbWeight::get().reads(1);
            }
            // Executive todavía expone el número del padre durante este hook.
            let anchor = frame_system::Pallet::<T>::block_number().saturating_add(One::one());
            if !frame_support::storage::unhashed::exists(&FreeSubsidyPolicy::<T>::hashed_key()) {
                Self::install_initial_policy(anchor);
                STORAGE_VERSION.put::<Self>();
                T::DbWeight::get().reads_writes(3, 2)
            } else {
                // Conserva cualquier estado inesperado para diagnóstico.
                T::DbWeight::get().reads(3)
            }
        }
    }

    /// PHASE 2.4 canonical: per-account fee history canonical.
    ///
    /// `StorageMap<AccountId, FeeHistory>` canonical O(1) lookup canonical via
    /// Blake2_128Concat hasher (FRAME-native canonical). Used canonical para
    /// telemetry + per-account rate limiting + DAO governance audit.
    ///
    /// **Scaffold v0.0.20**: storage layout canonical declared, real population
    /// via dispatchable comes in v0.0.22 canonical.
    #[pallet::storage]
    #[pallet::getter(fn fee_history_of)]
    pub type AccountFees<T: Config> =
        StorageMap<_, Blake2_128Concat, T::AccountId, FeeHistory, OptionQuery>;

    /// Per-account fee history canonical (aggregate stats).
    ///
    /// Tracked: total fees paid canonical lifetime + count actions + last block.
    /// Used canonical para telemetry + rate limiting per OCAFB-4 entitlement.
    #[derive(
        Encode,
        Decode,
        DecodeWithMemTracking,
        MaxEncodedLen,
        TypeInfo,
        Clone,
        Copy,
        PartialEq,
        Eq,
        RuntimeDebug,
        Default,
    )]
    pub struct FeeHistory {
        /// Total fees paid canonical lifetime (u128 wraps no realistic).
        pub total_paid: u128,
        /// Count actions canonical lifetime (u64 wraps no realistic).
        pub action_count: u64,
    }

    /// FIX-6 Stage 2a: perfil de tiers on-chain del account — el insumo del
    /// fee unificado. Cierra el tier-fraud del audit (V2): los tiers NUNCA son
    /// caller-supplied en el fee-path vivo; se leen de este storage.
    #[derive(
        Encode,
        Decode,
        DecodeWithMemTracking,
        MaxEncodedLen,
        TypeInfo,
        Clone,
        Copy,
        PartialEq,
        Eq,
        RuntimeDebug,
    )]
    pub struct TierProfile {
        /// HardwareTier atestado (eje subsidio Inmutable #16).
        pub hw: HardwareTier,
        /// SubscriptionTier vigente (eje sub_mult ORTOGONAL).
        pub sub: SubscriptionTier,
    }

    impl Default for TierProfile {
        /// Default CONSERVADOR: `Desktop + Free` — paga fee estándar con el
        /// subsidio moderado de Desktop, sin entitlements premium. Nadie
        /// entra al subsidio fuerte (EmbeddedArm/Portable) por defecto: el
        /// upgrade requiere `set_tier_profile` (Root hoy; attestation-driven
        /// vía Mathi PerceptionAdapter + DID binding cuando aterrice — sunset
        /// documentado).
        fn default() -> Self {
            Self {
                hw: HardwareTier::Desktop,
                sub: SubscriptionTier::Free,
            }
        }
    }

    /// FIX-6 Stage 2a: tier profiles on-chain por account. ValueQuery →
    /// accounts sin perfil resuelven al Default conservador (Desktop+Free).
    #[pallet::storage]
    #[pallet::getter(fn tier_profile)]
    pub type TierProfiles<T: Config> =
        StorageMap<_, Blake2_128Concat, T::AccountId, TierProfile, ValueQuery>;

    /// FIX-6 Stage 2a: perfiles iniciales sembrados en génesis. En dev/local
    /// el preset siembra las cuentas de prueba con un tier que puede desplegar
    /// contratos (Free no puede — Inmutable #37 baseline); en mainnet va vacío
    /// (todos arrancan en el Default conservador hasta que la attestation real
    /// asigne tiers). Da a la fundación control de génesis sobre quién arranca
    /// con qué subsidio.
    #[pallet::genesis_config]
    pub struct GenesisConfig<T: Config> {
        /// `(account, hardware_tier, subscription_tier)` a sembrar en block 0.
        pub initial_profiles: Vec<(T::AccountId, HardwareTier, SubscriptionTier)>,
    }

    impl<T: Config> Default for GenesisConfig<T> {
        fn default() -> Self {
            Self {
                initial_profiles: Vec::new(),
            }
        }
    }

    #[pallet::genesis_build]
    impl<T: Config> BuildGenesisConfig for GenesisConfig<T> {
        fn build(&self) {
            Pallet::<T>::install_initial_policy(Default::default());
            for (who, hw, sub) in &self.initial_profiles {
                TierProfiles::<T>::insert(who, TierProfile { hw: *hw, sub: *sub });
            }
        }
    }

    /// Events del pallet — solo los que SE EMITEN de verdad (FIX-6 Stage 2a
    /// removió `FeeCharged`/`FeeRefunded`/`EntitlementBlocked`: el dispatchable
    /// legacy `compute_fee_for_action` que los emitía/reservaba quedó superado
    /// por el fee-path vivo; el audit los marcó como "eventos que afirman un
    /// cobro que no ocurrió" / "nunca emitidos").
    #[pallet::event]
    #[pallet::generate_deposit(pub(super) fn deposit_event)]
    pub enum Event<T: Config> {
        /// FIX-6 Stage 2a: tier profile actualizado (Root hoy; attestation
        /// futura). Auditable on-chain: quién entró/salió de qué subsidio.
        TierProfileSet {
            /// Account cuyo perfil cambió.
            who: T::AccountId,
            /// HardwareTier asignado.
            hw: HardwareTier,
            /// SubscriptionTier asignado.
            sub: SubscriptionTier,
        },
        /// FIX-6 Stage 2a: settlement REAL del fee-path vivo — lo que el
        /// `OriginFeeAdapter` efectivamente cobró (a diferencia del
        /// `TransactionFeePaid` de transaction-payment, que reporta el fee
        /// SIN la transformación tier — gotcha v43 documentado).
        TransactionFeeSettled {
            /// Account que pagó su fracción.
            who: T::AccountId,
            /// Acción clasificada del extrinsic.
            action: ChainAction,
            /// Fracción pagada por el usuario (base units, SIN tip).
            user_paid: u128,
            /// Fracción cubierta por el subsidy pool `og/subsy`.
            pool_covered: u128,
        },
        SubsidyPolicySet {
            version: u32,
            quota: u32,
            window_blocks: BlockNumberFor<T>,
            anchor: BlockNumberFor<T>,
        },
    }

    /// Pallet errors.
    #[pallet::error]
    pub enum Error<T> {
        /// El `TierProfile` propuesto es inválido (reservado para validación
        /// futura cuando `set_tier_profile` migre a attestation-driven).
        InvalidTierProfile,
        InvalidSubsidyPolicy,
        SubsidyPolicyVersionExhausted,
    }

    /// Dispatchables.
    ///
    /// FIX-6 Stage 2a removió el dispatchable legacy `compute_fee_for_action`:
    /// computaba la fórmula y escribía `AccountFees` SIN cobrar dinero y con
    /// `hw`/`sub` **caller-supplied** — el audit lo marcó como vector de
    /// envenenamiento del ledger (cualquiera inflaba su `total_paid` con
    /// entradas ficticias). Ahora el cobro real ocurre en el fee-path vivo
    /// (`OriginFeeAdapter` → `note_settlement`), que lee los tiers ON-CHAIN; el
    /// preview read-only vive en `query_fee` / `FeesApi`.
    #[pallet::call]
    impl<T: Config> Pallet<T> {
        /// FIX-6 Stage 2a: asigna el `TierProfile` on-chain de un account —
        /// el insumo del fee unificado (subsidio #16 + entitlements #37).
        ///
        /// **Root-only HOY** (vía sudo Index 12 / governance): conservador
        /// deliberado — nadie se auto-declara EmbeddedArm para capturar 90%
        /// de subsidio (cierra el tier-fraud del audit V2). **Sunset**: cuando
        /// la attestation real aterrice (Mathi PerceptionAdapter + DID binding
        /// FIX-3/FIX-4), este dispatchable migra a verificación de attestation
        /// firmada en vez de Root fiat.
        #[pallet::call_index(0)]
        #[pallet::weight(T::WeightInfo::set_tier_profile())]
        pub fn set_tier_profile(
            origin: OriginFor<T>,
            who: T::AccountId,
            hw: HardwareTier,
            sub: SubscriptionTier,
        ) -> DispatchResult {
            ensure_root(origin)?;
            TierProfiles::<T>::insert(&who, TierProfile { hw, sub });
            Self::deposit_event(Event::TierProfileSet { who, hw, sub });
            Ok(())
        }

        /// Cada cambio real abre una ventana global nueva en el bloque del cambio.
        #[pallet::call_index(1)]
        #[pallet::weight(Weight::from_parts(25_000_000, 3_600).saturating_add(T::DbWeight::get().reads_writes(2, 1)))]
        pub fn set_subsidy_policy(
            origin: OriginFor<T>,
            quota: u32,
            window_blocks: BlockNumberFor<T>,
        ) -> DispatchResult {
            use sp_runtime::traits::Zero;

            ensure_root(origin)?;
            ensure!(!window_blocks.is_zero(), Error::<T>::InvalidSubsidyPolicy);
            let old = Self::read_subsidy_policy().map_err(|_| Error::<T>::InvalidSubsidyPolicy)?;
            if old.quota == quota && old.window_blocks == window_blocks {
                return Ok(());
            }
            let version = old
                .version
                .checked_add(1)
                .ok_or(Error::<T>::SubsidyPolicyVersionExhausted)?;
            let anchor = frame_system::Pallet::<T>::block_number();
            FreeSubsidyPolicy::<T>::put(SubsidyPolicy {
                version,
                quota,
                window_blocks,
                anchor,
            });
            Self::deposit_event(Event::SubsidyPolicySet {
                version,
                quota,
                window_blocks,
                anchor,
            });
            Ok(())
        }
    }

    /// Pure helper canonical para Runtime API v0.0.23 consumer + tests.
    ///
    /// Read-only query canonical sin storage mutation. Wraps vendor `compute_fee`
    /// para namespace consistency canonical Runtime API `FeesApi.query_fee_for_action`.
    impl<T: Config> Pallet<T> {
        fn install_initial_policy(anchor: BlockNumberFor<T>) {
            FreeSubsidyPolicy::<T>::put(SubsidyPolicy {
                version: 1,
                quota: 100,
                window_blocks: 14_400u32.into(),
                anchor,
            });
        }

        pub(crate) fn read_subsidy_policy() -> Result<SubsidyPolicy<BlockNumberFor<T>>, ()> {
            use parity_scale_codec::DecodeAll;
            use sp_runtime::traits::Zero;

            let raw =
                frame_support::storage::unhashed::get_raw(&FreeSubsidyPolicy::<T>::hashed_key())
                    .ok_or(())?;
            let policy =
                SubsidyPolicy::<BlockNumberFor<T>>::decode_all(&mut &raw[..]).map_err(|_| ())?;
            if policy.version == 0 || policy.window_blocks.is_zero() {
                return Err(());
            }
            Ok(policy)
        }

        /// Devuelve la próxima escritura, si queda cupo. Una lectura inválida falla cerrada.
        pub(crate) fn next_subsidy_use(
            who: &T::AccountId,
        ) -> Result<Option<SubsidyUsage<BlockNumberFor<T>>>, ()> {
            Ok(Self::read_subsidy_window(who)?.next_use())
        }

        pub(crate) fn read_subsidy_window(
            who: &T::AccountId,
        ) -> Result<SubsidyWindow<BlockNumberFor<T>>, ()> {
            use parity_scale_codec::DecodeAll;
            use sp_runtime::traits::CheckedSub;

            let policy = Self::read_subsidy_policy()?;
            let now = frame_system::Pallet::<T>::block_number();
            let elapsed = now.checked_sub(&policy.anchor).ok_or(())?;
            let window = elapsed / policy.window_blocks;
            let mut used = 0;
            if policy.quota != 0 {
                if let Some(raw) = frame_support::storage::unhashed::get_raw(
                    &FreeSubsidyUsage::<T>::hashed_key_for(who),
                ) {
                    let old = SubsidyUsage::<BlockNumberFor<T>>::decode_all(&mut &raw[..])
                        .map_err(|_| ())?;
                    if old.version == 0 || old.version > policy.version || old.used == 0 {
                        return Err(());
                    }
                    if old.version == policy.version {
                        if old.window > window || old.used > policy.quota {
                            return Err(());
                        }
                        if old.window == window {
                            used = old.used;
                        }
                    }
                }
            }
            Ok(SubsidyWindow {
                policy,
                now,
                elapsed,
                window,
                used,
            })
        }

        /// Query fee canonical sin charge (read-only, no storage write).
        ///
        /// Consumed canonical por:
        /// - `FeesApi.query_fee_for_action` Runtime API canonical (v0.0.23)
        /// - Mock runtime tests v0.0.22 canonical
        /// - Client-side pricing preview canonical (Irhis Web + Codex + Trinity)
        pub fn query_fee(
            action: ChainAction,
            base: u64,
            hw: HardwareTier,
            sub: SubscriptionTier,
        ) -> u64 {
            crate::compute_fee(base, hw, sub, action)
        }

        /// Igual que [`Self::query_fee`] pero lee el `TierProfile` REAL on-chain
        /// del `account` (storage `TierProfiles`, ValueQuery → default conservador
        /// `Desktop + Free` si no hay perfil). Alinea la estimación off-chain con
        /// el tier que el `OriginFeeAdapter` realmente cobra (FIX-6 Stage 2a) —
        /// nunca caller-supplied, cierra el tier-guessing del cliente.
        pub fn query_fee_for_account(
            action: ChainAction,
            base: u64,
            account: &T::AccountId,
        ) -> u64 {
            match crate::unified::quote_for_action::<T>(account, action, base.into()) {
                Ok(crate::FeeOutcome::Charge { user, .. }) => {
                    u64::try_from(user).unwrap_or(u64::MAX)
                }
                Ok(crate::FeeOutcome::Blocked) | Err(_) => u64::MAX,
            }
        }

        /// FIX-6 Stage 2a: cuenta del subsidy pool `og/subsy` (determinística,
        /// keyless — derivada del MISMO PalletId que alimenta la emisión).
        pub fn subsidy_account() -> T::AccountId {
            use sp_runtime::traits::AccountIdConversion;
            T::SubsidyPalletId::get().into_account_truncating()
        }

        /// FIX-6 Stage 2a: registra un settlement REAL del fee-path vivo.
        /// Llamado por `OriginFeeAdapter::correct_and_deposit_fee` post-dispatch
        /// con los montos FINALES (post-refund). Actualiza `AccountFees` (que
        /// ahora refleja dinero realmente cobrado, cerrando el hallazgo "el
        /// ledger cree que cobró cuando no cobró") + emite el evento de verdad.
        pub fn note_settlement(
            who: &T::AccountId,
            action: ChainAction,
            user_paid: u128,
            pool_covered: u128,
        ) {
            if user_paid > 0 || pool_covered > 0 {
                let mut history = AccountFees::<T>::get(who).unwrap_or_default();
                history.total_paid = history.total_paid.saturating_add(user_paid);
                history.action_count = history.action_count.saturating_add(1);
                AccountFees::<T>::insert(who, history);
            }
            Self::deposit_event(Event::TransactionFeeSettled {
                who: who.clone(),
                action,
                user_paid,
                pool_covered,
            });
        }
    }
}

extern crate alloc;

// v0.0.22 — Mock runtime canonical + integration tests E2E OCAFB-5 flow.
// Pattern v0.0.18 mirror (Phase 2.1 mock runtime integration tests).
#[cfg(test)]
pub mod mock;

#[cfg(test)]
mod tests_integration;

// FIX-6 Stage 2a — tests E2E del OriginFeeAdapter contra balances reales.
#[cfg(test)]
mod tests_adapter;

#[cfg(test)]
mod tests {
    use super::*;

    // Compile-time tests canonical pallet.
    // Mock runtime integration tests canonical = `tests_integration` module v0.0.22.

    #[test]
    fn pallet_compiles_canonical() {
        // Pallet compiles canonical — verified by cargo check.
        // Fee-path vivo E2E = `tests_adapter`; preview read-only = `tests_integration`.
    }

    #[test]
    fn fee_history_default_canonical() {
        use pallet::FeeHistory;
        let hist = FeeHistory::default();
        assert_eq!(hist.total_paid, 0);
        assert_eq!(hist.action_count, 0);
    }

    #[test]
    fn vendor_oit_fee_schedule_re_exported_canonical() {
        // Verify re-exports compile canonical desde fee_schedule module.
        let mock = OitFeeScheduleMock::new();
        let _arc = arc_mock(mock);
    }
}
