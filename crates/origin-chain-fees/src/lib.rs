//! # pallet-origin-fees — Phase 2.4 scaffold v0.0.20
//!
//! Cross-pillar fee economy pallet canonical per OCAFB-1..6 + Mathi
//! `OitFeeSchedule` consumer. Joint DC `origin_chain_amis_fee_bridge_v1`
//! (`drawer_wing_palace_design_contracts_f024b8611caab85cc8a5ed5a`) abierto
//! 2026-05-24 (Mathi+Charon joint, **6/7 firmas** sesión 3+, deadline 2026-06-21).
//!
//! ## Status canonical: v0.0.20 — Scaffold trait-first foundation
//!
//! Este crate provee:
//! - Vendor copy `OitFeeSchedule` trait (Mathi commit `ce4fafb`) ✅
//! - Vendor copy `subsidy_basis_points` const fn (OCAFB-3 matrix) ✅
//! - Vendor copy `entitlement_unlocked` const fn (OCAFB-4 matrix) ✅
//! - Vendor copy `compute_fee` formula (OCAFB-5) ✅
//! - Vendor copy `OitFeeScheduleMock` test harness (OCAFB-6) ✅
//! - Pallet Config trait canonical (scaffold-level) ✅
//! - Storage `AccountFees<StorageMap>` (scaffold-level) ✅
//! - Events canonical `FeeCharged` + `FeeRefunded` + `EntitlementBlocked` ✅
//! - Errors canonical (PROV-like pattern) ✅
//! - Scaffold dispatchable `compute_fee_for_action` ✅
//!
//! ## Lo que NO funciona aún (v0.0.22 real impl + v0.0.23 Runtime API)
//!
//! - Real `compute_fee_for_action` impl con storage assertions end-to-end (v0.0.22)
//! - Mock runtime integration tests E2E (v0.0.22, pattern v0.0.18 mirror)
//! - Runtime API canonical `FeesApi.query_fee_for_action` read-only (v0.0.23)
//!
//! ## Roadmap canonical post-v0.0.20
//!
//! 1. **v0.0.20 (ESTA)**: Scaffold trait-first compile-only canonical
//! 2. **v0.0.21**: Wired runtime composition Index 8 canonical
//! 3. **v0.0.22**: Real `compute_fee_for_action` impl + mock runtime integration tests E2E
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

#[frame_support::pallet]
pub mod pallet {
    use frame_support::pallet_prelude::*;
    use frame_system::pallet_prelude::*;
    use origin_chain_types::ChainAction;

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
    #[pallet::pallet]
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

    /// Dispatchables canonical (scaffold v0.0.20 — real impl v0.0.22).
    #[pallet::call]
    impl<T: Config> Pallet<T> {
        /// OCAFB-5 canonical: `compute_fee_for_action` scaffold dispatchable.
        ///
        /// **SCAFFOLD v0.0.20 canonical**: real impl deferred a v0.0.22 cuando
        /// Config canonical wire-up `OitFeeSchedule` trait. Current canonical solo
        /// validates basic state (origin signed) + emite placeholder event canonical.
        ///
        /// Flow canonical 5-step per OCAFB-5 (v0.0.22 real):
        /// 1. `ensure_signed(origin)` canonical
        /// 2. Get `hw = oit_schedule.current_hardware_tier(user_id)` + `sub = ...`
        /// 3. Call vendor `compute_fee(base, hw, sub, action)` canonical
        /// 4. Insert fee record en `AccountFees` StorageMap canonical
        /// 5. Emit `FeeCharged` event canonical
        #[pallet::call_index(0)]
        #[pallet::weight(Weight::from_parts(10_000, 0))]
        pub fn compute_fee_for_action(
            origin: OriginFor<T>,
            action: ChainAction,
            _base: u64,
        ) -> DispatchResult {
            // Verify origin canonical signed.
            let who = ensure_signed(origin)?;

            // SCAFFOLD v0.0.20: emit placeholder event canonical.
            // Real impl v0.0.22: integrate Mathi OitFeeSchedule + storage insert.
            Self::deposit_event(Event::FeeCharged {
                who,
                action,
                fee_charged: 0, // placeholder until v0.0.22 real impl
            });

            Ok(())
        }
    }
}

extern crate alloc;

#[cfg(test)]
mod tests {
    use super::*;

    // Compile-time tests canonical scaffold v0.0.20.
    // Mock runtime integration tests canonical = v0.0.22 next slice.

    #[test]
    fn pallet_scaffold_compiles_canonical() {
        // Scaffold compiles — verified by cargo check.
        // Real mock runtime integration tests = v0.0.22 (pattern v0.0.18 mirror).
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
