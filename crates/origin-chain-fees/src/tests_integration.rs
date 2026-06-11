//! # Integration tests — preview read-only de la fórmula OCAFB-5 (`query_fee`)
//!
//! FIX-6 Stage 2a: estos tests validaban el dispatchable legacy
//! `compute_fee_for_action` (removido — escribía `AccountFees` con tiers
//! caller-supplied sin cobrar, un vector de envenenamiento del ledger). Ahora
//! validan el preview read-only `Fees::query_fee` (el uso REAL de la fórmula
//! OCAFB-5 fuera del fee-path vivo: pricing cross-pillar para Mathi AMIS /
//! Irhis Web / Trinity / Codex / Atelier vía `FeesApi::query_fee_for_action`).
//! El cobro real con tiers on-chain + subsidio del pool se prueba en
//! `tests_adapter`.

#![cfg(test)]

use crate::mock::{new_test_ext, Fees};
use origin_chain_types::{ChainAction, HardwareTier, SubscriptionTier};

/// Helper: el preview que consumen los clientes (== `FeesApi::query_fee_for_action`).
fn quote(action: ChainAction, base: u64, hw: HardwareTier, sub: SubscriptionTier) -> u64 {
    new_test_ext().execute_with(|| Fees::query_fee(action, base, hw, sub))
}

// ─── Inmutable #16 anti-clasista ─────────────────────────────────────

#[test]
fn pi5_write_paga_10_por_ciento() {
    // EmbeddedArm Free Write: base 10000 × 1000bp × 10000bp / 1e8 = 1000 (10%).
    assert_eq!(
        quote(ChainAction::Write, 10_000, HardwareTier::EmbeddedArm, SubscriptionTier::Free),
        1_000
    );
}

#[test]
fn ultra_pro_write_multiplica_1_5() {
    // Ultra Pro Write: base 1000 × 10000bp (sin subsidio) × 15000bp / 1e8 = 1500.
    assert_eq!(
        quote(ChainAction::Write, 1_000, HardwareTier::Ultra, SubscriptionTier::Pro),
        1_500
    );
}

#[test]
fn pi5_estrictamente_menor_que_ultra_lobo_blanco() {
    let pi5 = quote(ChainAction::Write, 10_000, HardwareTier::EmbeddedArm, SubscriptionTier::Free);
    let ultra = quote(ChainAction::Write, 10_000, HardwareTier::Ultra, SubscriptionTier::Ultra);
    assert!(pi5 < ultra, "Inmutable #16: Pi5 {pi5} debe ser < Ultra {ultra}");
    assert_eq!(pi5, 1_000);
    assert_eq!(ultra, 20_000);
}

// ─── Inmutable #37 Free perpetua ─────────────────────────────────────

#[test]
fn read_siempre_gratis_todos_los_tiers() {
    for hw in [
        HardwareTier::EmbeddedArm,
        HardwareTier::Portable,
        HardwareTier::Desktop,
        HardwareTier::Ultra,
    ] {
        assert_eq!(quote(ChainAction::Read, 999_999, hw, SubscriptionTier::Free), 0);
    }
}

#[test]
fn free_compute_blocked_devuelve_sentinel() {
    // El preview read-only reporta u64::MAX para entitlement blocked (el
    // fee-path vivo lo traduce a InvalidTransaction::Custom — ver tests_adapter).
    assert_eq!(
        quote(ChainAction::Compute, 100, HardwareTier::Desktop, SubscriptionTier::Free),
        u64::MAX
    );
}

#[test]
fn pro_compute_unlocked() {
    // Desktop Pro Compute: 100 × 7500bp × 15000bp / 1e8 = 112 (floor 112.5).
    assert_eq!(
        quote(ChainAction::Compute, 100, HardwareTier::Desktop, SubscriptionTier::Pro),
        112
    );
}

#[test]
fn ultra_compute_premium_inmutable_18() {
    // Ultra Ultra Compute: 1000 × 10000bp × 20000bp / 1e8 = 2000.
    assert_eq!(
        quote(ChainAction::Compute, 1_000, HardwareTier::Ultra, SubscriptionTier::Ultra),
        2_000
    );
}

// ─── Subsidio educacional (paso 1 precede entitlement) ───────────────

#[test]
fn pi5_compute_educacional_gratis() {
    // EmbeddedArm Compute = subsidio 100% → 0, aunque Free+Compute esté gated.
    assert_eq!(
        quote(ChainAction::Compute, 999_999, HardwareTier::EmbeddedArm, SubscriptionTier::Free),
        0
    );
}

// ─── Wire format estable ChainAction ─────────────────────────────────

#[test]
fn chain_action_ordinal_estable_wire() {
    assert_eq!(ChainAction::Read.ordinal(), 0);
    assert_eq!(ChainAction::Write.ordinal(), 1);
    assert_eq!(ChainAction::Compute.ordinal(), 2);
    assert_eq!(ChainAction::Transfer.ordinal(), 3);
    for action in [
        ChainAction::Read,
        ChainAction::Write,
        ChainAction::Compute,
        ChainAction::Transfer,
    ] {
        assert_eq!(ChainAction::from_ordinal(action.ordinal()), Some(action));
    }
}

// ─── Coherencia preview ↔ fee-path vivo (la fracción user) ───────────

#[test]
fn preview_coincide_con_la_fraccion_user_del_adapter() {
    // Para tiers donde el preview NO está blocked ni saturado, query_fee debe
    // coincidir con unified_fee.user (lo que el adapter cobra al usuario).
    use crate::unified::{unified_fee, FeeOutcome};
    for base in [1u64, 1_000, 1_000_000] {
        for hw in [HardwareTier::EmbeddedArm, HardwareTier::Desktop, HardwareTier::Ultra] {
            for sub in [SubscriptionTier::Free, SubscriptionTier::Pro, SubscriptionTier::Ultra] {
                let q = quote(ChainAction::Transfer, base, hw, sub);
                if let FeeOutcome::Charge { user, .. } =
                    unified_fee(base as u128, hw, sub, ChainAction::Transfer)
                {
                    assert_eq!(q as u128, user, "preview != user ({hw:?},{sub:?},base={base})");
                }
            }
        }
    }
}
