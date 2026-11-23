//! # Fee unificado — FIX-6 Stage 2a (cierra el crítico V2-CA3)
//!
//! El audit V2 encontró el sistema con TRES semánticas de fee sin reconciliar:
//!
//! - **A** — `origin_chain_types::fees::compute_fee` (CHN-8 hw×quality): dead
//!   code en producción (cero implementadores de `FeeCalculator`/`OriginFees`).
//! - **B** — `fee_schedule::compute_fee` (OCAFB-5 hw×sub×action, vendor Mathi):
//!   económicamente inerte (el dispatchable registra pero no cobra).
//! - **C** — `pallet_transaction_payment` + `FungibleAdapter` + `IdentityFee`:
//!   el ÚNICO path que movía dinero — tier-blind, constitución-blind.
//!
//! Este módulo los unifica: el [`OriginFeeAdapter`] reemplaza al
//! `FungibleAdapter` en el runtime y pone la fórmula OCAFB-5 (la semántica
//! ganadora en los 4 ejes constitucionales del audit) en el **fee-path vivo**:
//!
//! 1. El fee base lo computa `pallet_transaction_payment` (weight + length).
//! 2. El adapter clasifica el extrinsic → [`ChainAction`] (vía
//!    [`ClassifyChainAction`], impl en el runtime donde `RuntimeCall` es
//!    concreto) y lee el [`TierProfile`](crate::pallet::TierProfile) on-chain
//!    del firmante (default conservador `Desktop + Free` = cero subsidio extra;
//!    NUNCA caller-supplied — cierra el tier-fraud del audit).
//! 3. Aplica [`unified_fee`] (OCAFB-5 en u128, outcome tipado sin sentinel):
//!    el usuario paga su fracción, el **subsidy pool `og/subsy`** (alimentado
//!    por la emisión Stage 1) cubre la fracción subsidiada — Inmutable #16 en
//!    cada transacción.
//! 4. Ambas fracciones van al handler `OnUnbalanced` del runtime. Per la burn
//!    matrix CHN-2 ratificada (gas fees = 100% burn), el runtime usa `()` →
//!    burn deflacionario. Si el pool no alcanza, sólo se quema lo efectivamente
//!    retirado: no se cobra el faltante al usuario ni se acuña para cubrirlo.
//!
//! ## Orden OCAFB-5 preservado byte-fiel (decisión documentada)
//!
//! El paso 1 (subsidy 100% → gratis) corre ANTES del paso 2 (entitlement):
//! precedencia constitucional — el subsidio de hardware (Inmutable #16, p.ej.
//! EmbeddedArm + Compute educacional) corto-circuita el gating comercial de
//! suscripción (#37/#18). Es el orden textual de OCAFB-5 (DC
//! `origin_chain_amis_fee_bridge_v1`, vendor Mathi `ce4fafb`); la implicación
//! (entitlement gate hardware-dependiente) queda notificada a Mathi para el
//! ratify 2026-06-21 — NO se "corrige" unilateralmente aquí.
//!
//! ## sub_mult ORTOGONAL (David 2026-06-10)
//!
//! `subsidy_basis_points(hw, action)` NO recibe la suscripción: el premium
//! Pro/Ultra multiplica el precio HACIA ARRIBA sin tocar el subsidio de
//! hardware. Lobo blanco test en este módulo lo fuerza compile-detect.
//!
//! ## Qué pasa con el tip
//!
//! El tip es voluntario: ni se subsidia ni se multiplica — pasa íntegro.

use core::marker::PhantomData;

use frame_support::pallet_prelude::BlockNumberFor;
use frame_support::traits::fungible::{Balanced, Credit, Debt};
use frame_support::traits::tokens::{Fortitude, Precision, Preservation};
use frame_support::traits::{Imbalance, OnUnbalanced};
use frame_support::unsigned::TransactionValidityError;
use pallet_transaction_payment::OnChargeTransaction;
use sp_runtime::traits::{CheckedAdd, DispatchInfoOf, PostDispatchInfoOf, Zero};
use sp_runtime::transaction_validity::InvalidTransaction;

use crate::fee_schedule::{entitlement_unlocked, subsidy_basis_points};
use crate::{SubsidyUsage, TierProfile};
use origin_chain_types::{ChainAction, HardwareTier, SubscriptionTier};

/// Código `InvalidTransaction::Custom` cuando el entitlement OCAFB-4 bloquea
/// la acción (Inmutable #37 enforcement en el tx-pool — la tx ni entra).
/// 37 = guiño al Inmutable que enforcea.
pub const ENTITLEMENT_BLOCKED_TX_CODE: u8 = 37;
const SUBSIDY_STATE_INVALID_TX_CODE: u8 = 38;

/// Outcome tipado del fee unificado — reemplaza el sentinel in-band
/// `u64::MAX` del vendor `compute_fee` (riesgo flagged por el audit V2/V3:
/// un consumer naïf intentaría cobrar `u64::MAX`).
#[derive(
    Debug,
    Clone,
    Copy,
    PartialEq,
    Eq,
    parity_scale_codec::Encode,
    parity_scale_codec::Decode,
    scale_info::TypeInfo,
)]
pub enum FeeOutcome {
    /// Cobrar: `user` al firmante + `pool` cubierto por el subsidy pool
    /// `og/subsy` (= `net × subsidy_bp/10_000`, sobre el costo base — ortogonal
    /// a la suscripción). Subsidio 100% implica `user == 0` (paso 1 OCAFB-5);
    /// una base cero o el redondeo también pueden dejar `user` en cero.
    Charge {
        /// Fracción que paga el firmante (base units OGC, fórmula vendor).
        user: u128,
        /// Fracción que cubre el subsidy pool (base units OGC).
        pool: u128,
    },
    /// Entitlement bloqueado (paso 2 OCAFB-5, matriz OCAFB-4).
    Blocked,
}

/// Cotización y política de la cuenta en el bloque consultado.
#[derive(
    Debug,
    Clone,
    Copy,
    PartialEq,
    Eq,
    parity_scale_codec::Encode,
    parity_scale_codec::Decode,
    scale_info::TypeInfo,
)]
pub struct EffectiveFeeQuote<BlockNumber> {
    /// Retiro inicial estimado, o acción bloqueada por el perfil.
    pub outcome: FeeOutcome,
    /// Oportunidades restantes antes de ejecutar la llamada.
    pub cupo_restante: u32,
    /// Primer bloque de la ventana siguiente, si cabe en BlockNumber.
    pub ventana_termina_en: Option<BlockNumber>,
    /// Versión de la política en el estado consultado.
    pub version_politica: u32,
    /// Retiro personal con cupo agotado, perfil actual y propina.
    /// Una acción bloqueada carece de importe. Un cambio de perfil puede alterar este valor.
    pub maximo: Option<u128>,
}

/// Fórmula OCAFB-5 en u128 con outcome tipado — la ÚNICA fuente de verdad del
/// fee-path vivo.
///
/// `net` = fee base SIN tip (weight + length fee de transaction-payment).
///
/// **`user`**: lo que paga el firmante. Paridad numérica EXACTA con el vendor
/// [`compute_fee`](crate::fee_schedule::compute_fee) (mismo orden mul→mul→div→div
/// — test de paridad grid abajo). La fórmula de Mathi (DC OCAFB) es la fuente
/// de verdad de este campo y queda intacta byte-fiel.
///
/// **`pool`**: lo que cubre el subsidy pool `og/subsy` (Inmutable #16) =
/// `net × subsidy_bp / 10_000`. **CLAVE — anti-regresivo**: el subsidio se
/// computa sobre el COSTO BASE `net`, NO sobre el precio premium
/// (`net × sub_mult`). Consecuencia: el commons subsidia EXACTAMENTE lo mismo a
/// un Pi 5 sea Free o Ultra; el multiplicador de suscripción (Pro/Ultra) lo
/// paga ÍNTEGRO el usuario premium como deflación, jamás el commons. Esta es la
/// lectura fiel de "sub_mult ORTOGONAL" (David 2026-06-10): el subsidio de
/// hardware y la suscripción son dimensiones independientes — el premium no
/// erosiona NI infla la carga del pool. (Cierra el hallazgo MEDIUM "sub_mult
/// amplifica el drenaje del pool" del audit Stage 2a: la definición previa
/// `pool = reference − user` hacía que un Ultra drenara el pool 2× — regresivo.)
///
/// Invariante: `pool == net × subsidy_bp / 10_000` (independiente de `sub`) y
/// `user == vendor compute_fee`. El burn total = `user + pool`.
pub fn unified_fee(
    net: u128,
    hw: HardwareTier,
    sub: SubscriptionTier,
    action: ChainAction,
) -> FeeOutcome {
    let subsidy_bp = subsidy_basis_points(hw, action);
    if subsidy_bp < 10_000 && !entitlement_unlocked(sub, action) {
        return FeeOutcome::Blocked;
    }
    let (user, pool) = fee_parts(net, subsidy_bp, sub.multiplier_basis_points());
    FeeOutcome::Charge { user, pool }
}

fn fee_parts(net: u128, subsidy_bp: u32, sub_mult: u64) -> (u128, u128) {
    let pool = net.saturating_mul(u128::from(subsidy_bp)) / 10_000;
    let user = net
        .saturating_mul(u128::from(10_000u32.saturating_sub(subsidy_bp)))
        .saturating_mul(u128::from(sub_mult))
        / 10_000
        / 10_000;
    (user, pool)
}

pub const fn normal_subsidy_ceiling(hw: HardwareTier) -> u32 {
    match hw {
        HardwareTier::EmbeddedArm | HardwareTier::EmbeddedAI => 9_000,
        HardwareTier::Portable => 7_500,
        HardwareTier::Desktop => 2_500,
        HardwareTier::Ultra => 0,
    }
}

struct FeeDecision<BlockNumber> {
    user: u128,
    pool: u128,
    subsidy_bp: u32,
    sub_mult: u64,
    usage: Option<SubsidyUsage<BlockNumber>>,
}

fn decide<T: crate::Config>(
    who: &T::AccountId,
    action: ChainAction,
    net: u128,
    tip: u128,
) -> Result<Option<FeeDecision<BlockNumberFor<T>>>, TransactionValidityError> {
    let profile = crate::Pallet::<T>::tier_profile(who);
    decide_with_usage(profile, action, net, tip, || {
        crate::Pallet::<T>::next_subsidy_use(who)
    })
}

fn decide_with_usage<BlockNumber>(
    profile: TierProfile,
    action: ChainAction,
    net: u128,
    tip: u128,
    next_use: impl FnOnce() -> Result<Option<SubsidyUsage<BlockNumber>>, ()>,
) -> Result<Option<FeeDecision<BlockNumber>>, TransactionValidityError> {
    let nominal = subsidy_basis_points(profile.hw, action);
    if nominal < 10_000 && !entitlement_unlocked(profile.sub, action) {
        return Ok(None);
    }
    let mut subsidy_bp = nominal;
    let mut usage = None;
    if nominal == 10_000 && net != 0 {
        usage =
            next_use().map_err(|()| InvalidTransaction::Custom(SUBSIDY_STATE_INVALID_TX_CODE))?;
        if usage.is_none() {
            subsidy_bp = nominal.min(normal_subsidy_ceiling(profile.hw));
        }
    }
    let sub_mult = profile.sub.multiplier_basis_points();
    let (user, pool) = fee_parts(net, subsidy_bp, sub_mult);
    Ok(Some(FeeDecision {
        user: user.saturating_add(tip),
        pool,
        subsidy_bp,
        sub_mult,
        usage,
    }))
}

pub(crate) fn quote_for_action<T: crate::Config>(
    who: &T::AccountId,
    action: ChainAction,
    net: u128,
) -> Result<FeeOutcome, TransactionValidityError> {
    Ok(match decide::<T>(who, action, net, 0)? {
        Some(d) => FeeOutcome::Charge {
            user: d.user,
            pool: d.pool,
        },
        None => FeeOutcome::Blocked,
    })
}

/// Clasifica un `RuntimeCall` concreto → [`ChainAction`] (taxonomía OCAFB-2).
///
/// Se implementa en el runtime (único sitio donde `RuntimeCall` es concreto)
/// y se inyecta al adapter como type param. Fallback conservador: `Write`
/// (paga fee estándar — nunca un wildcard que regale subsidio).
pub trait ClassifyChainAction<Call> {
    /// Mapea el call al `ChainAction` que gobierna su fila en la matriz
    /// `subsidy_basis_points` × `entitlement_unlocked`.
    fn classify(call: &Call) -> ChainAction;
}

/// `LiquidityInfo` del adapter: transporta los créditos retirados + los
/// factores aplicados, porque `correct_and_deposit_fee` NO recibe el `call`
/// (gotcha del trait v43) — el refund re-aplica la MISMA transformación.
pub struct ChargeInfo<AccountId, F: Balanced<AccountId>> {
    /// Crédito retirado del firmante (fracción user + tip). `None` si 0.
    user_credit: Option<Credit<AccountId, F>>,
    /// Crédito retirado del subsidy pool `og/subsy`. `None` si 0 o pool seco.
    pool_credit: Option<Credit<AccountId, F>>,
    /// Acción clasificada en withdraw (para el settlement event).
    action: ChainAction,
    /// Subsidy bp aplicado (re-usado en el refund path).
    subsidy_bp: u32,
    /// sub_mult bp aplicado (re-usado en el refund path).
    sub_mult: u64,
}

impl<AccountId, F: Balanced<AccountId>> Default for ChargeInfo<AccountId, F> {
    fn default() -> Self {
        Self {
            user_credit: None,
            pool_credit: None,
            action: ChainAction::Write,
            subsidy_bp: 0,
            sub_mult: 10_000,
        }
    }
}

/// Adapter `OnChargeTransaction` del fee unificado — el reemplazo del
/// `FungibleAdapter<Balances, ()>` en el runtime (FIX-6 Stage 2a).
///
/// - `F`: backend fungible (pallet_balances) con `Balance = u128`.
/// - `OU`: destino de los créditos finales. CHN-2 burn matrix: gas fees 100%
///   burn → el runtime pasa `()`. Recibe (fee, tip) en ese orden.
/// - `C`: clasificador call→ChainAction (impl en el runtime).
pub struct OriginFeeAdapter<F, OU, C>(PhantomData<(F, OU, C)>);

impl<F, OU, C> OriginFeeAdapter<F, OU, C> {
    /// Cotiza el retiro inicial en la foto consultada. El resultado post-dispatch
    /// puede variar según el peso real y el saldo del pool al incluir.
    pub fn quote<T>(
        who: &T::AccountId,
        call: &T::RuntimeCall,
        fee: u128,
        tip: u128,
    ) -> Result<EffectiveFeeQuote<BlockNumberFor<T>>, TransactionValidityError>
    where
        T: crate::Config,
        F: Balanced<T::AccountId, Balance = u128>,
        C: ClassifyChainAction<T::RuntimeCall>,
    {
        let profile = crate::Pallet::<T>::tier_profile(who);
        let action = C::classify(call);
        let net = fee.saturating_sub(tip);
        let window = crate::Pallet::<T>::read_subsidy_window(who)
            .map_err(|()| InvalidTransaction::Custom(SUBSIDY_STATE_INVALID_TX_CODE))?;
        let decision = decide_with_usage(profile, action, net, tip, || Ok(window.next_use()))?;
        let outcome = match decision {
            Some(d) => {
                let pool = if d.pool == 0 {
                    0
                } else {
                    d.pool.min(F::reducible_balance(
                        &crate::Pallet::<T>::subsidy_account(),
                        Preservation::Preserve,
                        Fortitude::Polite,
                    ))
                };
                FeeOutcome::Charge { user: d.user, pool }
            }
            None => FeeOutcome::Blocked,
        };
        let maximo =
            decide_with_usage::<BlockNumberFor<T>>(profile, action, net, tip, || Ok(None))?
                .map(|decision| decision.user);
        let duration = window.policy.window_blocks;
        let until_renewal = duration - window.elapsed % duration;
        Ok(EffectiveFeeQuote {
            outcome,
            cupo_restante: window.policy.quota - window.used,
            ventana_termina_en: window.now.checked_add(&until_renewal),
            version_politica: window.policy.version,
            maximo,
        })
    }
}

impl<T, F, OU, C> OnChargeTransaction<T> for OriginFeeAdapter<F, OU, C>
where
    T: pallet_transaction_payment::Config + crate::Config,
    F: Balanced<T::AccountId, Balance = u128>,
    OU: OnUnbalanced<Credit<T::AccountId, F>>,
    C: ClassifyChainAction<T::RuntimeCall>,
{
    type Balance = u128;
    type LiquidityInfo = ChargeInfo<T::AccountId, F>;

    fn withdraw_fee(
        who: &T::AccountId,
        call: &T::RuntimeCall,
        _dispatch_info: &DispatchInfoOf<T::RuntimeCall>,
        fee: Self::Balance,
        tip: Self::Balance,
    ) -> Result<Self::LiquidityInfo, TransactionValidityError> {
        let action = C::classify(call);
        let decision = decide::<T>(who, action, fee.saturating_sub(tip), tip)?
            .ok_or(InvalidTransaction::Custom(ENTITLEMENT_BLOCKED_TX_CODE))?;
        let user_total = decision.user;
        let pool = decision.pool;
        let user_credit = if user_total.is_zero() {
            // Gotcha v43: fee 0 → NO tocar la cuenta (paridad FungibleAdapter).
            None
        } else {
            Some(
                F::withdraw(
                    who,
                    user_total,
                    Precision::Exact,
                    Preservation::Preserve,
                    Fortitude::Polite,
                )
                .map_err(|_| TransactionValidityError::from(InvalidTransaction::Payment))?,
            )
        };

        // El pool cubre best-effort: si og/subsy no alcanza, se cubre lo que
        // haya — el usuario NUNCA paga más que su fracción constitucional
        // (anti-clasista no degrada para el usuario; el burn total absorbe el
        // shortfall). La emisión re-fondea el pool en on_initialize ANTES de
        // las extrinsics del bloque.
        let pool_credit = if pool.is_zero() {
            None
        } else {
            F::withdraw(
                &crate::Pallet::<T>::subsidy_account(),
                pool,
                Precision::BestEffort,
                Preservation::Preserve,
                Fortitude::Polite,
            )
            .ok()
            .filter(|c| !c.peek().is_zero())
        };

        if let Some(usage) = decision.usage {
            crate::FreeSubsidyUsage::<T>::insert(who, usage);
        }

        Ok(ChargeInfo {
            user_credit,
            pool_credit,
            action,
            subsidy_bp: decision.subsidy_bp,
            sub_mult: decision.sub_mult,
        })
    }

    fn can_withdraw_fee(
        who: &T::AccountId,
        call: &T::RuntimeCall,
        _dispatch_info: &DispatchInfoOf<T::RuntimeCall>,
        fee: Self::Balance,
        tip: Self::Balance,
    ) -> Result<(), TransactionValidityError> {
        let decision = decide::<T>(who, C::classify(call), fee.saturating_sub(tip), tip)?
            .ok_or(InvalidTransaction::Custom(ENTITLEMENT_BLOCKED_TX_CODE))?;
        let user_total = decision.user;
        if user_total.is_zero() {
            return Ok(());
        }
        if F::reducible_balance(who, Preservation::Preserve, Fortitude::Polite) >= user_total {
            Ok(())
        } else {
            Err(InvalidTransaction::Payment.into())
        }
    }

    fn correct_and_deposit_fee(
        who: &T::AccountId,
        _dispatch_info: &DispatchInfoOf<T::RuntimeCall>,
        _post_info: &PostDispatchInfoOf<T::RuntimeCall>,
        corrected_fee: Self::Balance,
        tip: Self::Balance,
        already_withdrawn: Self::LiquidityInfo,
    ) -> Result<(), TransactionValidityError> {
        let ChargeInfo {
            user_credit,
            pool_credit,
            action,
            subsidy_bp,
            sub_mult,
        } = already_withdrawn;

        // Re-aplica la transformación con los factores transportados (el call
        // no está disponible aquí — gotcha v43 del trait). MISMA semántica que
        // unified_fee: pool sobre el costo base, user = fórmula vendor.
        let (user_target, pool_target) =
            fee_parts(corrected_fee.saturating_sub(tip), subsidy_bp, sub_mult);
        let user_target_total = user_target.saturating_add(tip);

        let mut user_paid_final: u128 = 0;
        let mut pool_covered_final: u128 = 0;

        // ── Fracción del usuario: refund del weight sobrante + split tip ──
        if let Some(paid) = user_credit {
            let refund_amount = paid.peek().saturating_sub(user_target_total);
            // Paridad FungibleAdapter: refund solo si la cuenta sigue viva;
            // BestEffort con fallback Debt::zero (un Exact aquí puede tumbar
            // la tx entera en post_dispatch).
            let refund_imbalance = if refund_amount > 0 && F::total_balance(who) > Zero::zero() {
                F::deposit(who, refund_amount, Precision::BestEffort)
                    .unwrap_or_else(|_| Debt::<T::AccountId, F>::zero())
            } else {
                Debt::<T::AccountId, F>::zero()
            };
            let adjusted_paid: Credit<T::AccountId, F> = paid
                .offset(refund_imbalance)
                .same()
                .map_err(|_| TransactionValidityError::Invalid(InvalidTransaction::Payment))?;
            user_paid_final = adjusted_paid.peek().saturating_sub(tip);
            // (fee, tip) en ese orden — contrato OnUnbalanced del adapter.
            let (tip_credit, fee_credit) = adjusted_paid.split(tip);
            OU::on_unbalanceds(Some(fee_credit).into_iter().chain(Some(tip_credit)));
        }

        // ── Fracción del pool: refund del sobrante a og/subsy ──
        if let Some(paid) = pool_credit {
            let refund_amount = paid.peek().saturating_sub(pool_target);
            let pool_account = crate::Pallet::<T>::subsidy_account();
            let refund_imbalance = if refund_amount > 0 {
                F::deposit(&pool_account, refund_amount, Precision::BestEffort)
                    .unwrap_or_else(|_| Debt::<T::AccountId, F>::zero())
            } else {
                Debt::<T::AccountId, F>::zero()
            };
            let adjusted_pool: Credit<T::AccountId, F> = paid
                .offset(refund_imbalance)
                .same()
                .map_err(|_| TransactionValidityError::Invalid(InvalidTransaction::Payment))?;
            pool_covered_final = adjusted_pool.peek();
            OU::on_unbalanceds(Some(adjusted_pool).into_iter());
        }

        // Telemetría REAL: el ledger AccountFees + evento reflejan lo COBRADO
        // (el Event::TransactionFeePaid de transaction-payment reporta el fee
        // sin transformar — gotcha v43 documentado; este evento es la verdad).
        crate::Pallet::<T>::note_settlement(who, action, user_paid_final, pool_covered_final);

        Ok(())
    }

    #[cfg(feature = "runtime-benchmarks")]
    fn endow_account(who: &T::AccountId, amount: Self::Balance) {
        let _ = F::deposit(who, amount, Precision::BestEffort);
    }

    #[cfg(feature = "runtime-benchmarks")]
    fn minimum_balance() -> Self::Balance {
        F::minimum_balance()
    }
}

// ─── Tests de la fórmula pura (paridad + invariantes constitucionales) ───

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fee_schedule::compute_fee as vendor_compute_fee;

    const ALL_HW: [HardwareTier; 5] = [
        HardwareTier::EmbeddedArm,
        HardwareTier::EmbeddedAI,
        HardwareTier::Portable,
        HardwareTier::Desktop,
        HardwareTier::Ultra,
    ];
    const ALL_SUB: [SubscriptionTier; 3] = [
        SubscriptionTier::Free,
        SubscriptionTier::Pro,
        SubscriptionTier::Ultra,
    ];
    const ALL_ACTION: [ChainAction; 7] = [
        ChainAction::Read,
        ChainAction::Write,
        ChainAction::Compute,
        ChainAction::Transfer,
        ChainAction::DeployContract,
        ChainAction::CallContract,
        ChainAction::UploadContractCode,
    ];

    #[test]
    fn l20_techos_son_el_maximo_parcial_y_conservan_el_orden_por_modo() {
        for hw in ALL_HW {
            assert_eq!(
                normal_subsidy_ceiling(hw),
                ALL_ACTION
                    .into_iter()
                    .map(|action| subsidy_basis_points(hw, action))
                    .filter(|bp| *bp < 10_000)
                    .max()
                    .expect("cada tier tiene subsidios parciales"),
            );
        }
        for sub in ALL_SUB {
            for action in ALL_ACTION {
                for agotado in [false, true] {
                    let mut anterior = 0;
                    for hw in ALL_HW {
                        let nominal = subsidy_basis_points(hw, action);
                        if nominal < 10_000 && !entitlement_unlocked(sub, action) {
                            continue;
                        }
                        let effective = if agotado {
                            nominal.min(normal_subsidy_ceiling(hw))
                        } else {
                            nominal
                        };
                        let (user, _) = fee_parts(10_000, effective, sub.multiplier_basis_points());
                        assert!(anterior <= user, "{hw:?}/{action:?}/{sub:?}/{agotado}");
                        anterior = user;
                    }
                }
            }
        }
        // El cupo es individual. La Pi agotada paga y la Jetson aún dentro paga cero.
        let (pi, _) = fee_parts(
            10_000,
            normal_subsidy_ceiling(HardwareTier::EmbeddedArm),
            15_000,
        );
        let (jetson, _) = fee_parts(
            10_000,
            subsidy_basis_points(HardwareTier::EmbeddedAI, ChainAction::CallContract),
            15_000,
        );
        assert_eq!((pi, jetson), (1_500, 0));
    }

    /// Paridad grid EXACTA contra el vendor OCAFB-5 (Mathi ce4fafb): para todo
    /// (hw, sub, action) × bases representativas, `unified_fee.user` == vendor
    /// `compute_fee`, con Blocked ⇔ u64::MAX y Free ⇔ 0. Si Mathi cambia la
    /// fórmula en el swap post-ratify, este test lo detecta.
    #[test]
    fn paridad_grid_contra_vendor_ocafb5() {
        for base in [0u64, 1, 999, 10_000, 1_000_000, 9_999_999_999] {
            for hw in ALL_HW {
                for sub in ALL_SUB {
                    for action in ALL_ACTION {
                        let vendor = vendor_compute_fee(base, hw, sub, action);
                        let unified = unified_fee(base as u128, hw, sub, action);
                        match unified {
                            FeeOutcome::Blocked => assert_eq!(
                                vendor,
                                u64::MAX,
                                "divergencia Blocked en ({hw:?},{sub:?},{action:?})"
                            ),
                            FeeOutcome::Charge { user, .. } => assert_eq!(
                                user,
                                vendor as u128,
                                "divergencia user en base={base} ({hw:?},{sub:?},{action:?})"
                            ),
                        }
                    }
                }
            }
        }
    }

    /// Invariante del pool (Opción B anti-regresiva): `pool == net × bp/1e4`,
    /// EXACTAMENTE el subsidio constitucional del costo base — independiente de
    /// la suscripción. Y `user == vendor compute_fee`.
    #[test]
    fn invariante_pool_sobre_costo_base() {
        for base in [1u128, 1_000, 123_456_789] {
            for hw in ALL_HW {
                for sub in ALL_SUB {
                    for action in ALL_ACTION {
                        if let FeeOutcome::Charge { user, pool } =
                            unified_fee(base, hw, sub, action)
                        {
                            let expected_pool = base
                                .saturating_mul(
                                    crate::fee_schedule::subsidy_basis_points(hw, action) as u128,
                                )
                                / 10_000;
                            assert_eq!(
                                pool, expected_pool,
                                "pool != net×bp/1e4 en base={base} ({hw:?},{sub:?},{action:?})"
                            );
                            let vendor = vendor_compute_fee(base as u64, hw, sub, action);
                            if vendor != u64::MAX {
                                assert_eq!(user, vendor as u128, "user != vendor");
                            }
                        }
                    }
                }
            }
        }
    }

    /// Lobo blanco sub_mult ORTOGONAL (David 2026-06-10): la carga del pool
    /// (subsidio de hardware #16) es IDÉNTICA across subscripciones para cada
    /// (hw, action). La suscripción premium multiplica SOLO lo que paga el
    /// usuario; JAMÁS infla ni erosiona el subsidio del commons. (Refuta la
    /// regresividad del audit: un Ultra NO drena el pool más que un Free.)
    #[test]
    fn lobo_blanco_pool_ortogonal_a_suscripcion_inmutable_16() {
        let base = 1_000_000u128;
        for hw in ALL_HW {
            for action in ALL_ACTION {
                let mut pool_seen: Option<u128> = None;
                for sub in ALL_SUB {
                    if let FeeOutcome::Charge { pool, .. } = unified_fee(base, hw, sub, action) {
                        match pool_seen {
                            None => pool_seen = Some(pool),
                            Some(prev) => assert_eq!(
                                pool, prev,
                                "ORTOGONALIDAD VIOLADA: el subsidio del pool de \
                                 ({hw:?},{action:?}) cambió con la suscripción {sub:?} \
                                 ({prev} → {pool})"
                            ),
                        }
                    }
                }
            }
        }
    }

    /// Inmutable #16: ratio Pi5/Ultra = 0.1× exacto en el fee-path vivo
    /// (la promesa textual de tiers.rs que la legacy CHN-8 violaba — 0.143×).
    #[test]
    fn inmutable_16_ratio_pi5_ultra_exacto() {
        let base = 1_000_000u128;
        let pi5 = unified_fee(
            base,
            HardwareTier::EmbeddedArm,
            SubscriptionTier::Free,
            ChainAction::Write,
        );
        let ultra = unified_fee(
            base,
            HardwareTier::Ultra,
            SubscriptionTier::Free,
            ChainAction::Write,
        );
        match (pi5, ultra) {
            (
                FeeOutcome::Charge { user: pi5_user, .. },
                FeeOutcome::Charge { user: ultra_user, .. },
            ) => {
                assert_eq!(pi5_user * 10, ultra_user, "ratio 0.1x Pi5/Ultra (Write)");
            }
            other => panic!("outcomes inesperados: {other:?}"),
        }
    }

    /// El subsidio 100% (paso 1) precede al entitlement (paso 2) — orden
    /// OCAFB-5 textual: EmbeddedArm+Free+Compute = GRATIS (educacional #16),
    /// mientras Desktop+Free+Compute = Blocked (#37). Documentado y notificado
    /// a Mathi; si el ratify 2026-06-21 cambia el orden, este test lo fuerza.
    #[test]
    fn orden_ocafb5_subsidio_precede_entitlement() {
        assert_eq!(
            unified_fee(
                1_000,
                HardwareTier::EmbeddedArm,
                SubscriptionTier::Free,
                ChainAction::Compute
            ),
            FeeOutcome::Charge {
                user: 0,
                pool: 1_000
            },
            "EmbeddedArm educacional: gratis aunque Free+Compute esté gated"
        );
        assert_eq!(
            unified_fee(
                1_000,
                HardwareTier::Desktop,
                SubscriptionTier::Free,
                ChainAction::Compute
            ),
            FeeOutcome::Blocked,
            "Desktop+Free+Compute: entitlement gate activo"
        );
    }

    /// Free outcome: Read es gratis para TODOS los tiers (Inmutable #37) y el
    /// pool cubre el reference completo.
    #[test]
    fn read_gratis_todos_los_tiers_inmutable_37() {
        for hw in ALL_HW {
            for sub in ALL_SUB {
                match unified_fee(5_000, hw, sub, ChainAction::Read) {
                    FeeOutcome::Charge { user, .. } => {
                        assert_eq!(user, 0, "Read nunca se cobra ({hw:?},{sub:?})")
                    }
                    FeeOutcome::Blocked => panic!("Read jamás bloqueado ({hw:?},{sub:?})"),
                }
            }
        }
    }

    /// net == 0 → Charge {0,0} (paridad con el early-return del adapter).
    #[test]
    fn fee_cero_outcome_cero() {
        assert_eq!(
            unified_fee(
                0,
                HardwareTier::Ultra,
                SubscriptionTier::Ultra,
                ChainAction::Write
            ),
            FeeOutcome::Charge { user: 0, pool: 0 }
        );
    }
}
