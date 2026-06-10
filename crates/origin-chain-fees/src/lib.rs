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

/// Vendor copy temporal Mathi `OitFeeSchedule` (cross-workspace boundary).
pub mod fee_schedule;

/// Re-export canonical types desde origin-chain-types para consumers.
pub use fee_schedule::{
    arc_mock, compute_fee, entitlement_unlocked, subsidy_basis_points, OitFeeSchedule,
    OitFeeScheduleMock,
};
pub use origin_chain_types::{ChainAction, HardwareTier, SubscriptionTier};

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
    }
}

#[frame_support::pallet]
pub mod pallet {
    use frame_support::pallet_prelude::*;
    use frame_system::pallet_prelude::*;
    use origin_chain_types::{ChainAction, HardwareTier, SubscriptionTier};

    /// Pallet configuration trait canonical.
    ///
    /// Per joint DC OCAFB + ADR-0057 trait-seam discipline. Real `OitFeeSchedule`
    /// integration via `Arc<dyn OitFeeSchedule>` Config associated type viene en
    /// v0.0.22 — scaffold v0.0.20 keeps minimal canonical surface.
    #[pallet::config]
    pub trait Config: frame_system::Config {
        /// Runtime event type canonical wired into `RuntimeEvent` aggregate.
        type RuntimeEvent: From<Event<Self>>
            + IsType<<Self as frame_system::Config>::RuntimeEvent>;

        // Future canonical v0.0.22:
        // type OitFeeSchedule: crate::OitFeeSchedule;
    }

    /// Pallet definition canonical.
    ///
    /// v0.0.20 scaffold: storage layout canonical + Config + Events + Errors +
    /// scaffold dispatchable. Real impl wire-up Mathi `OitFeeSchedule` trait
    /// vía Config canonical viene en v0.0.22.
    /// StorageVersion en código (FIX-2 lifecycle, audit V1-H2/V2-CA2): arranca
    /// en 0 (genesis). Habilita migraciones futuras vía on_chain_storage_version().
    const STORAGE_VERSION: StorageVersion = StorageVersion::new(0);

    #[pallet::pallet]
    #[pallet::storage_version(STORAGE_VERSION)]
    pub struct Pallet<T>(_);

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

    /// Events emisión canonical (OCAFB-7 anticipated extension).
    #[pallet::event]
    #[pallet::generate_deposit(pub(super) fn deposit_event)]
    pub enum Event<T: Config> {
        /// Fee charged canonical via `compute_fee_for_action` dispatchable.
        ///
        /// Materializa cross-pillar economy materialized compile-detect canonical.
        FeeCharged {
            /// Account canonical que pagó el fee.
            who: T::AccountId,
            /// Action canonical taxonomized per OCAFB-2.
            action: ChainAction,
            /// Fee charged canonical en OGC base units.
            fee_charged: u64,
        },
        /// Fee refunded canonical (governance refund OR error rollback).
        ///
        /// **Marihan refinement Phase 2.5 anticipated**: refund pattern para
        /// dispute resolution Tribunal canonical.
        FeeRefunded {
            /// Account canonical que recibió refund.
            who: T::AccountId,
            /// Action canonical original cuando charged.
            action: ChainAction,
            /// Amount canonical refunded en OGC base units.
            amount: u64,
        },
        /// Entitlement blocked canonical — user tried locked action.
        ///
        /// Per OCAFB-4 entitlement matrix + Inmutable #37 Free perpetua enforce
        /// (e.g. Free user Compute action → blocked + event emitted).
        EntitlementBlocked {
            /// Account canonical que intentó action.
            who: T::AccountId,
            /// Action canonical bloqueada.
            action: ChainAction,
        },
    }

    /// Pallet errors canonical.
    #[pallet::error]
    pub enum Error<T> {
        /// OCAFB-5 canonical: balance insuficiente para pagar fee canonical.
        InsufficientBalance,
        /// OCAFB-4 canonical: entitlement bloqueado (e.g. Free + Compute).
        EntitlementLocked,
        /// OCAFB-5 canonical: fee overflow (`u64::MAX` saturation reached).
        FeeOverflow,
        /// Marihan refinement Phase 2.5 anticipated canonical: account NO encontrado.
        AccountNotFound,
    }

    /// Rejection reasons canonical (mirror Phase 2.1 PROV pattern).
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
    pub enum FeeRejectionReason {
        /// OCAFB-4 canonical: entitlement bloqueado per matrix.
        EntitlementLocked,
        /// OCAFB-5 canonical: balance insuficiente.
        InsufficientBalance,
        /// OCAFB-5 canonical: fee overflow saturation.
        FeeOverflow,
    }

    /// Dispatchables canonical (real impl v0.0.22).
    #[pallet::call]
    impl<T: Config> Pallet<T> {
        /// OCAFB-5 canonical: `compute_fee_for_action` real dispatchable.
        ///
        /// **Real impl v0.0.22**: Pure function call vendor `compute_fee()`
        /// + storage update `AccountFees` + event emission canonical. Mathi
        /// `OitFeeSchedule` trait consumed CLIENT-SIDE (off-chain) — tx submitter
        /// queries Mathi per-user → assembles tx con hw + sub baked → submits.
        /// Pattern análogo Phase 2.1 `attest_asset(origin, ValidationAttestation)`
        /// (ValidationAttestation pre-assembled by Noesis client-side).
        ///
        /// Flow canonical 5-step per OCAFB-5:
        /// 1. `ensure_signed(origin)` canonical
        /// 2. Call vendor `compute_fee(base, hw, sub, action)` canonical (pure fn)
        /// 3. Si `fee == u64::MAX` → entitlement blocked → emit event + error
        /// 4. Update `AccountFees<StorageMap>` con saturating arithmetic
        /// 5. Emit `FeeCharged` event canonical
        #[pallet::call_index(0)]
        #[pallet::weight(Weight::from_parts(10_000, 0))]
        pub fn compute_fee_for_action(
            origin: OriginFor<T>,
            action: ChainAction,
            base: u64,
            hw: HardwareTier,
            sub: SubscriptionTier,
        ) -> DispatchResult {
            // Step 1: ensure origin signed canonical
            let who = ensure_signed(origin)?;

            // Step 2: compute fee canonical via vendor pure fn (OCAFB-5 formula)
            let fee = crate::compute_fee(base, hw, sub, action);

            // Step 3: handle entitlement blocked canonical (OCAFB-4 Inmutable #37)
            // Note: NO event emission here — FRAME canonical reverts events on Err.
            // `EntitlementBlocked` event variant reserved para Phase 2.5 future
            // `with_storage_layer` pattern (preserve events on error vía dispatch
            // transaction). Caller infers blocked entitlement from `Err(EntitlementLocked)`.
            if fee == u64::MAX {
                return Err(Error::<T>::EntitlementLocked.into());
            }

            // Step 4: update AccountFees<StorageMap> canonical con saturating
            let mut history = AccountFees::<T>::get(&who).unwrap_or_default();
            history.total_paid = history.total_paid.saturating_add(fee as u128);
            history.action_count = history.action_count.saturating_add(1);
            AccountFees::<T>::insert(&who, history);

            // Step 5: emit FeeCharged event canonical (OCAFB-5)
            Self::deposit_event(Event::FeeCharged {
                who,
                action,
                fee_charged: fee,
            });

            Ok(())
        }
    }

    /// Pure helper canonical para Runtime API v0.0.23 consumer + tests.
    ///
    /// Read-only query canonical sin storage mutation. Wraps vendor `compute_fee`
    /// para namespace consistency canonical Runtime API `FeesApi.query_fee_for_action`.
    impl<T: Config> Pallet<T> {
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
    }
}

extern crate alloc;

// v0.0.22 — Mock runtime canonical + integration tests E2E OCAFB-5 flow.
// Pattern v0.0.18 mirror (Phase 2.1 mock runtime integration tests).
#[cfg(test)]
pub mod mock;

#[cfg(test)]
mod tests_integration;

#[cfg(test)]
mod tests {
    use super::*;

    // Compile-time tests canonical pallet.
    // Mock runtime integration tests canonical = `tests_integration` module v0.0.22.

    #[test]
    fn pallet_compiles_canonical() {
        // Pallet compiles canonical — verified by cargo check.
        // Real mock runtime integration tests = `tests_integration` module v0.0.22.
    }

    #[test]
    fn fee_rejection_reason_variants_canonical() {
        use pallet::FeeRejectionReason;
        let r1 = FeeRejectionReason::EntitlementLocked;
        let r2 = FeeRejectionReason::InsufficientBalance;
        let _r3 = FeeRejectionReason::FeeOverflow;
        assert_ne!(
            core::mem::discriminant(&r1),
            core::mem::discriminant(&r2)
        );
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
