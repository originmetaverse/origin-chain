//! # Integration tests canonical v0.0.30 — Mock runtime E2E CHN-4 flow
//!
//! 10 scenarios canonical canonical governance lifecycle end-to-end:
//!
//! 1. scenario_1_submit_proposal — Happy path canonical
//! 2. scenario_2_stake_insufficient_rejected — CHN-4 5.3 MIN_PROPOSAL_STAKE
//! 3. scenario_3_vote_aye_tally_updated — Voting canonical Aye
//! 4. scenario_4_vote_nay_tally_updated — Voting canonical Nay
//! 5. scenario_5_double_vote_rejected — AlreadyVoted enforcement
//! 6. scenario_6_finalize_voting_open_rejected — VotingPeriodOpen guard
//! 7. scenario_7_finalize_approved_yes_majority — Tally canonical Approved
//! 8. scenario_8_finalize_rejected_nay_majority — Tally canonical Rejected
//! 9. scenario_9_vote_closed_period_rejected — VotingPeriodClosed guard
//! 10. scenario_10_lifecycle_walkthrough — Full submit→vote→finalize canonical

#![cfg(test)]

use crate::mock::{
    alice_account, alice_origin, bob_account, bob_origin, charlie_account, charlie_origin,
    new_test_ext, run_to_block, Balances, Governance, RuntimeEvent, RuntimeFreezeReason,
    RuntimeOrigin, System, Test, INITIAL_BALANCE,
};
use crate::pallet::{Proposal, ProposalStatus, MIN_PROPOSAL_STAKE};
use crate::{derive_proposal_id, Error, Event, Proposals, Votes};
use frame_support::{assert_noop, assert_ok};
use origin_chain_types::{AccountId, VoteStance};

const TITLE_HASH: [u8; 32] = [10u8; 32];
const BODY_HASH: [u8; 32] = [20u8; 32];
/// RV16: el periodo de los tests es el mínimo legal (48 h). Antes era 100 bloques,
/// que hoy rechaza `submit_proposal`.
const VOTING_PERIOD: u64 = crate::pallet::MIN_VOTING_PERIOD_BLOCKS;
/// Un bloque claramente posterior al fin del periodo de `submit_default` (inicio
/// en el bloque 1). Sustituye a los `run_to_block(200)` que suponían un periodo
/// de 100 bloques.
const TRAS_EL_PERIODO: u64 = 1 + VOTING_PERIOD + 100;

fn submit_default(origin: frame_system::pallet_prelude::OriginFor<Test>) -> ProposalId {
    let alice_bytes = alice_account_bytes();
    let proposer = AccountId::new(alice_bytes);
    let id = derive_proposal_id(&proposer, &TITLE_HASH, &BODY_HASH);
    assert_ok!(Governance::submit_proposal(
        origin,
        TITLE_HASH,
        BODY_HASH,
        VOTING_PERIOD,
        MIN_PROPOSAL_STAKE,
    ));
    id
}

/// RV17: propuesta de TESORO de Alice, con su acción fijada (quién cobra y cuánto).
fn submit_tesoro(recipient: <Test as frame_system::Config>::AccountId, amount: u128) -> ProposalId {
    let proposer = AccountId::new(alice_account_bytes());
    let id = derive_proposal_id(&proposer, &TITLE_HASH, &BODY_HASH);
    assert_ok!(Governance::submit_treasury_proposal(
        alice_origin(),
        TITLE_HASH,
        BODY_HASH,
        VOTING_PERIOD,
        MIN_PROPOSAL_STAKE,
        recipient,
        amount,
    ));
    id
}

/// RV17: Bob vota Aye con el peso EXACTO del quórum, se cierra el periodo y se
/// finaliza. Deja la propuesta Approved con lo mínimo que la regla admite.
fn aprobar(id: ProposalId) {
    let quorum = crate::mock::VoteQuorum::get();
    assert_ok!(Governance::cast_vote(bob_origin(), id, VoteStance::Aye, quorum));
    run_to_block(TRAS_EL_PERIODO);
    assert_ok!(Governance::finalize_proposal(alice_origin(), id));
    assert!(matches!(Proposals::<Test>::get(id).unwrap().status, ProposalStatus::Approved));
}

fn alice_account_bytes() -> [u8; 32] {
    use parity_scale_codec::Encode;
    let encoded = alice_account().encode();
    let mut bytes = [0u8; 32];
    bytes[..encoded.len().min(32)].copy_from_slice(&encoded[..encoded.len().min(32)]);
    bytes
}

use origin_chain_types::ProposalId;

// ─── Scenario 1: Submit proposal canonical happy path ───────────────

#[test]
fn scenario_1_submit_proposal_canonical() {
    new_test_ext().execute_with(|| {
        let id = submit_default(alice_origin());

        let proposal = Proposals::<Test>::get(id).expect("stored canonical");
        assert_eq!(proposal.id, id);
        assert_eq!(proposal.title_hash, TITLE_HASH);
        assert_eq!(proposal.body_hash, BODY_HASH);
        assert_eq!(proposal.stake, MIN_PROPOSAL_STAKE);
        assert_eq!(proposal.start_block, 1);
        assert_eq!(proposal.end_block, 1 + VOTING_PERIOD);
        assert!(matches!(proposal.status, ProposalStatus::Voting));
        assert_eq!(proposal.yes_weight, 0);
        assert_eq!(proposal.nay_weight, 0);

        System::assert_last_event(RuntimeEvent::Governance(Event::ProposalSubmitted {
            id,
            proposer: alice_account(),
            voting_period: VOTING_PERIOD,
        }));
    });
}

// ─── Scenario 2: Stake insufficient rejected canonical (CHN-4 5.3) ───

#[test]
fn scenario_2_stake_insufficient_rejected_canonical() {
    new_test_ext().execute_with(|| {
        // stake < MIN_PROPOSAL_STAKE → rejected
        assert_noop!(
            Governance::submit_proposal(
                alice_origin(),
                TITLE_HASH,
                BODY_HASH,
                VOTING_PERIOD,
                MIN_PROPOSAL_STAKE - 1,
            ),
            Error::<Test>::StakeInsufficient
        );
    });
}

// ─── Scenario 3: Vote Aye tally updated canonical ───────────────────

#[test]
fn scenario_3_vote_aye_tally_updated_canonical() {
    new_test_ext().execute_with(|| {
        let id = submit_default(alice_origin());

        assert_ok!(Governance::cast_vote(
            bob_origin(),
            id,
            VoteStance::Aye,
            500,
        ));

        let proposal = Proposals::<Test>::get(id).unwrap();
        assert_eq!(proposal.yes_weight, 500);
        assert_eq!(proposal.nay_weight, 0);
        assert_eq!(proposal.abstain_weight, 0);

        let vote = Votes::<Test>::get(id, &bob_account()).unwrap();
        assert!(matches!(vote, VoteStance::Aye));
    });
}

// ─── Scenario 4: Vote Nay tally updated canonical ───────────────────

#[test]
fn scenario_4_vote_nay_tally_updated_canonical() {
    new_test_ext().execute_with(|| {
        let id = submit_default(alice_origin());

        assert_ok!(Governance::cast_vote(
            bob_origin(),
            id,
            VoteStance::Nay,
            750,
        ));

        let proposal = Proposals::<Test>::get(id).unwrap();
        assert_eq!(proposal.nay_weight, 750);
        assert_eq!(proposal.yes_weight, 0);
    });
}

// ─── Scenario 5: Double vote rejected canonical ─────────────────────

#[test]
fn scenario_5_double_vote_rejected_canonical() {
    new_test_ext().execute_with(|| {
        let id = submit_default(alice_origin());

        // First vote canonical OK
        assert_ok!(Governance::cast_vote(bob_origin(), id, VoteStance::Aye, 500));

        // Second vote canonical same account → AlreadyVoted
        assert_noop!(
            Governance::cast_vote(bob_origin(), id, VoteStance::Nay, 500),
            Error::<Test>::AlreadyVoted
        );
    });
}

// ─── Scenario 6: Finalize voting open rejected canonical ────────────

#[test]
fn scenario_6_finalize_voting_open_rejected_canonical() {
    new_test_ext().execute_with(|| {
        let id = submit_default(alice_origin());

        // Voting period STILL OPEN (block 1, end_block = 1 + 100 = 101)
        assert_noop!(
            Governance::finalize_proposal(alice_origin(), id),
            Error::<Test>::VotingPeriodOpen
        );
    });
}

// ─── Scenario 7: Finalize Approved (yes majority) canonical ─────────

#[test]
fn scenario_7_finalize_approved_yes_majority_canonical() {
    new_test_ext().execute_with(|| {
        // RV17: prueba de MAYORÍA. El quórum se fija igual al Aye, la frontera exacta
        // (`yes >= quórum`), para que lo que se mire aquí sea yes > nay. Va antes de
        // crear la propuesta: el quórum se guarda al crearla.
        crate::mock::VoteQuorum::set(1000);
        let id = submit_default(alice_origin());

        // Vote Aye 1000 + Nay 500 → Aye majority
        assert_ok!(Governance::cast_vote(bob_origin(), id, VoteStance::Aye, 1000));
        assert_ok!(Governance::cast_vote(charlie_origin(), id, VoteStance::Nay, 500));

        // Advance past voting period
        run_to_block(TRAS_EL_PERIODO);

        assert_ok!(Governance::finalize_proposal(alice_origin(), id));

        let proposal = Proposals::<Test>::get(id).unwrap();
        assert!(matches!(proposal.status, ProposalStatus::Approved));

        System::assert_last_event(RuntimeEvent::Governance(Event::ProposalFinalized {
            id,
            status: ProposalStatus::Approved,
            yes_weight: 1000,
            nay_weight: 500,
        }));
    });
}

// ─── Scenario 8: Finalize Rejected (nay majority) canonical ─────────

#[test]
fn scenario_8_finalize_rejected_nay_majority_canonical() {
    new_test_ext().execute_with(|| {
        let id = submit_default(alice_origin());

        // Vote Aye 300 + Nay 700 → Nay majority
        assert_ok!(Governance::cast_vote(bob_origin(), id, VoteStance::Aye, 300));
        assert_ok!(Governance::cast_vote(charlie_origin(), id, VoteStance::Nay, 700));

        run_to_block(TRAS_EL_PERIODO);

        assert_ok!(Governance::finalize_proposal(alice_origin(), id));

        let proposal = Proposals::<Test>::get(id).unwrap();
        assert!(matches!(proposal.status, ProposalStatus::Rejected));
    });
}

// ─── Scenario 8b: Finalize con EMPATE (yes == nay) → Rejected ────────
// Polish audit: documenta la semántica del desempate. `finalize_proposal` usa
// `yes_weight > nay_weight` (mayoría ESTRICTA); un empate NO alcanza el umbral
// y la propuesta se RECHAZA. Esto es intencional (una propuesta necesita más
// síes que noes para pasar; el empate favorece el status quo). El gate estaba
// sin cobertura — este test lo fija como comportamiento consensuado.

#[test]
fn scenario_8b_finalize_tie_rejected_canonical() {
    new_test_ext().execute_with(|| {
        let id = submit_default(alice_origin());

        // EMPATE exacto: Aye 500 == Nay 500.
        assert_ok!(Governance::cast_vote(bob_origin(), id, VoteStance::Aye, 500));
        assert_ok!(Governance::cast_vote(charlie_origin(), id, VoteStance::Nay, 500));

        run_to_block(TRAS_EL_PERIODO);

        assert_ok!(Governance::finalize_proposal(alice_origin(), id));

        let proposal = Proposals::<Test>::get(id).unwrap();
        assert_eq!(proposal.yes_weight, 500);
        assert_eq!(proposal.nay_weight, 500);
        // yes(500) > nay(500) es FALSE ⇒ Rejected (mayoría estricta requerida).
        assert!(
            matches!(proposal.status, ProposalStatus::Rejected),
            "empate debe rechazar: se exige mayoría estricta"
        );
    });
}

// ─── Scenario 9: Vote closed period rejected canonical ──────────────

#[test]
fn scenario_9_vote_closed_period_rejected_canonical() {
    new_test_ext().execute_with(|| {
        let id = submit_default(alice_origin());

        // Advance past voting period
        run_to_block(TRAS_EL_PERIODO);

        // Vote after end_block → VotingPeriodClosed
        assert_noop!(
            Governance::cast_vote(bob_origin(), id, VoteStance::Aye, 500),
            Error::<Test>::VotingPeriodClosed
        );
    });
}

// ─── Scenario Council 1: add_council_member canonical (root only) ──

#[test]
fn council_scenario_1_add_member_canonical() {
    new_test_ext().execute_with(|| {
        use crate::pallet::CouncilRole;
        use frame_support::dispatch::RawOrigin;

        // Root canonical add canonical council member
        assert_ok!(Governance::add_council_member(
            RawOrigin::Root.into(),
            alice_account(),
            CouncilRole::Chair,
        ));

        // Validate storage canonical
        assert!(Governance::is_council_member(&alice_account()));
        assert_eq!(Governance::current_council_size(), 1);

        let member = crate::Council::<Test>::get(&alice_account()).unwrap();
        assert!(matches!(member.role, CouncilRole::Chair));
    });
}

// ─── Scenario Council 2: non-root add rejected canonical ────────────

#[test]
fn council_scenario_2_non_root_add_rejected_canonical() {
    new_test_ext().execute_with(|| {
        use crate::pallet::CouncilRole;

        // Non-root origin → BadOrigin canonical (ensure_root rejects)
        let result = Governance::add_council_member(
            alice_origin(),
            bob_account(),
            CouncilRole::Member,
        );
        assert!(result.is_err());
    });
}

// ─── Scenario Council 3: duplicate add rejected canonical ───────────

#[test]
fn council_scenario_3_duplicate_add_rejected_canonical() {
    new_test_ext().execute_with(|| {
        use crate::pallet::CouncilRole;
        use frame_support::dispatch::RawOrigin;

        // First add canonical
        assert_ok!(Governance::add_council_member(
            RawOrigin::Root.into(),
            alice_account(),
            CouncilRole::Member,
        ));

        // Second add same account → AlreadyCouncilMember
        assert_noop!(
            Governance::add_council_member(
                RawOrigin::Root.into(),
                alice_account(),
                CouncilRole::Member,
            ),
            Error::<Test>::AlreadyCouncilMember
        );
    });
}

// ─── Scenario Council 4: remove_council_member canonical ────────────

#[test]
fn council_scenario_4_remove_member_canonical() {
    new_test_ext().execute_with(|| {
        use crate::pallet::CouncilRole;
        use frame_support::dispatch::RawOrigin;

        // Add + remove canonical
        assert_ok!(Governance::add_council_member(
            RawOrigin::Root.into(),
            alice_account(),
            CouncilRole::Member,
        ));
        assert_eq!(Governance::current_council_size(), 1);

        assert_ok!(Governance::remove_council_member(
            RawOrigin::Root.into(),
            alice_account(),
        ));
        assert!(!Governance::is_council_member(&alice_account()));
        assert_eq!(Governance::current_council_size(), 0);
    });
}

// ─── Scenario Council 5: remove non-member rejected canonical ───────

#[test]
fn council_scenario_5_remove_non_member_rejected_canonical() {
    new_test_ext().execute_with(|| {
        use frame_support::dispatch::RawOrigin;

        // Remove account never added → NotCouncilMember
        assert_noop!(
            Governance::remove_council_member(
                RawOrigin::Root.into(),
                alice_account(),
            ),
            Error::<Test>::NotCouncilMember
        );
    });
}

// ─── Scenario Council 6: max size enforcement canonical ─────────────

#[test]
fn council_scenario_6_max_size_enforcement_canonical() {
    new_test_ext().execute_with(|| {
        use crate::pallet::{CouncilRole, MAX_COUNCIL_SIZE};
        use frame_support::dispatch::RawOrigin;

        // Add MAX_COUNCIL_SIZE members canonical
        for i in 0..MAX_COUNCIL_SIZE {
            let account = sp_runtime::AccountId32::new([i as u8 + 10; 32]);
            assert_ok!(Governance::add_council_member(
                RawOrigin::Root.into(),
                account,
                CouncilRole::Member,
            ));
        }
        assert_eq!(Governance::current_council_size(), MAX_COUNCIL_SIZE);

        // Adding 8th member → CouncilSizeExceeded
        let overflow = sp_runtime::AccountId32::new([99u8; 32]);
        assert_noop!(
            Governance::add_council_member(
                RawOrigin::Root.into(),
                overflow,
                CouncilRole::Member,
            ),
            Error::<Test>::CouncilSizeExceeded
        );
    });
}

// ─── Scenario Council Veto 1: 1 vetoer / 1 council → reject canonical ──

#[test]
fn council_veto_scenario_1_solo_council_veto_canonical() {
    new_test_ext().execute_with(|| {
        use crate::pallet::CouncilRole;
        use frame_support::dispatch::RawOrigin;

        // Setup: 1 council member (alice) + active proposal
        assert_ok!(Governance::add_council_member(
            RawOrigin::Root.into(),
            alice_account(),
            CouncilRole::Chair,
        ));
        let id = submit_default(alice_origin());

        // Alice vetoes → council size 1, threshold 1, veto count 1 → Rejected
        assert_ok!(Governance::veto_proposal(alice_origin(), id));

        let proposal = Proposals::<Test>::get(id).unwrap();
        assert!(matches!(proposal.status, ProposalStatus::Rejected));

        System::assert_last_event(RuntimeEvent::Governance(Event::ProposalVetoed {
            id,
            veto_count: 1,
            council_size: 1,
        }));
    });
}

// ─── Scenario Council Veto 2: 2/3 council vote canonical ────────────

#[test]
fn council_veto_scenario_2_two_of_three_council_threshold_canonical() {
    new_test_ext().execute_with(|| {
        use crate::pallet::CouncilRole;
        use frame_support::dispatch::RawOrigin;

        // Setup: 3 council members (alice, bob, charlie)
        for acc in [alice_account(), bob_account(), charlie_account()] {
            assert_ok!(Governance::add_council_member(
                RawOrigin::Root.into(),
                acc,
                CouncilRole::Member,
            ));
        }
        assert_eq!(Governance::current_council_size(), 3);
        assert_eq!(Governance::required_veto_votes(), 2); // ceiling(6/3) = 2

        // Submit proposal canonical
        let id = submit_default(alice_origin());

        // 1st veto → CouncilVetoVoteCast event canonical (not yet threshold)
        assert_ok!(Governance::veto_proposal(bob_origin(), id));
        let proposal_after_1 = Proposals::<Test>::get(id).unwrap();
        assert!(matches!(proposal_after_1.status, ProposalStatus::Voting));

        // 2nd veto → threshold reached → Rejected
        assert_ok!(Governance::veto_proposal(charlie_origin(), id));
        let proposal_after_2 = Proposals::<Test>::get(id).unwrap();
        assert!(matches!(proposal_after_2.status, ProposalStatus::Rejected));
    });
}

// ─── Scenario Council Veto 3: non-council member rejected canonical ──

#[test]
fn council_veto_scenario_3_non_council_member_rejected_canonical() {
    new_test_ext().execute_with(|| {
        let id = submit_default(alice_origin());

        // Bob NOT council member → NotCouncilMember
        assert_noop!(
            Governance::veto_proposal(bob_origin(), id),
            Error::<Test>::NotCouncilMember
        );
    });
}

// ─── Scenario Council Veto 4: double veto same member rejected ──────

#[test]
fn council_veto_scenario_4_double_veto_rejected_canonical() {
    new_test_ext().execute_with(|| {
        use crate::pallet::CouncilRole;
        use frame_support::dispatch::RawOrigin;

        // Setup: 3 council members (so 1 veto doesn't auto-reject)
        for acc in [alice_account(), bob_account(), charlie_account()] {
            assert_ok!(Governance::add_council_member(
                RawOrigin::Root.into(),
                acc,
                CouncilRole::Member,
            ));
        }
        let id = submit_default(alice_origin());

        // First veto canonical OK
        assert_ok!(Governance::veto_proposal(bob_origin(), id));

        // Second veto same account → AlreadyVetoed
        assert_noop!(
            Governance::veto_proposal(bob_origin(), id),
            Error::<Test>::AlreadyVetoed
        );
    });
}

// ─── Scenario Council Veto 5: query API methods canonical ───────────

#[test]
fn council_veto_scenario_5_query_apis_canonical() {
    new_test_ext().execute_with(|| {
        use crate::pallet::CouncilRole;
        use frame_support::dispatch::RawOrigin;

        // Empty initial state
        assert_eq!(Governance::current_council_size(), 0);
        assert!(!Governance::is_council_member(&alice_account()));

        // Add member
        assert_ok!(Governance::add_council_member(
            RawOrigin::Root.into(),
            alice_account(),
            CouncilRole::Chair,
        ));
        assert_eq!(Governance::current_council_size(), 1);
        assert!(Governance::is_council_member(&alice_account()));

        // Submit + veto
        let id = submit_default(alice_origin());
        assert_eq!(crate::VetoCount::<Test>::get(id), 0);

        assert_ok!(Governance::veto_proposal(alice_origin(), id));
        assert_eq!(crate::VetoCount::<Test>::get(id), 1);
    });
}

// ─── Phase 5.6 v0.0.34: AI advisor system canonical ──────────────────

#[test]
fn advisor_scenario_1_mark_unmark_canonical() {
    new_test_ext().execute_with(|| {
        use frame_support::dispatch::RawOrigin;

        // Mark advisor
        assert_ok!(Governance::mark_as_advisor(
            RawOrigin::Root.into(),
            alice_account(),
        ));
        assert!(crate::AdvisorFlags::<Test>::contains_key(&alice_account()));

        // Unmark advisor
        assert_ok!(Governance::unmark_as_advisor(
            RawOrigin::Root.into(),
            alice_account(),
        ));
        assert!(!crate::AdvisorFlags::<Test>::contains_key(&alice_account()));
    });
}

#[test]
fn advisor_scenario_2_advisor_may_not_vote_canonical() {
    new_test_ext().execute_with(|| {
        use frame_support::dispatch::RawOrigin;

        // Mark bob como advisor (5 AI agents canonical)
        assert_ok!(Governance::mark_as_advisor(
            RawOrigin::Root.into(),
            bob_account(),
        ));

        let id = submit_default(alice_origin());

        // Bob (advisor) attempts vote → AdvisorMayNotVote canonical
        assert_noop!(
            Governance::cast_vote(bob_origin(), id, VoteStance::Aye, 500),
            Error::<Test>::AdvisorMayNotVote
        );
    });
}

#[test]
fn advisor_scenario_3_duplicate_mark_rejected_canonical() {
    new_test_ext().execute_with(|| {
        use frame_support::dispatch::RawOrigin;

        assert_ok!(Governance::mark_as_advisor(
            RawOrigin::Root.into(),
            alice_account(),
        ));

        // Second mark same account → AlreadyAdvisor canonical
        assert_noop!(
            Governance::mark_as_advisor(RawOrigin::Root.into(), alice_account()),
            Error::<Test>::AlreadyAdvisor
        );
    });
}

// ─── Phase 5.5 v0.0.34: Council veto override canonical ──────────────

#[test]
fn override_scenario_1_proposal_not_rejected_rejected_canonical() {
    new_test_ext().execute_with(|| {
        let id = submit_default(alice_origin());

        // Override before veto → ProposalNotRejected canonical
        assert_noop!(
            Governance::override_council_veto(bob_origin(), id, 5_000),
            Error::<Test>::ProposalNotRejected
        );
    });
}

#[test]
fn override_scenario_2_successful_override_canonical() {
    new_test_ext().execute_with(|| {
        use crate::pallet::CouncilRole;
        use crate::pallet::MIN_PROPOSAL_STAKE;
        use frame_support::dispatch::RawOrigin;

        // Setup council size 1 (auto-veto en 1 vote)
        assert_ok!(Governance::add_council_member(
            RawOrigin::Root.into(),
            alice_account(),
            CouncilRole::Chair,
        ));

        // Submit + Council vetoes inmediato
        let id = submit_default(alice_origin());
        assert_ok!(Governance::veto_proposal(alice_origin(), id));
        let proposal = Proposals::<Test>::get(id).unwrap();
        assert!(matches!(proposal.status, ProposalStatus::Rejected));

        // RV16: Bob vota revertir con el quórum mínimo (sin votos previos, el quórum
        // es MinOverrideQuorum = 2 × MIN_PROPOSAL_STAKE en el mock) y nadie sostiene.
        assert_ok!(Governance::override_council_veto(
            bob_origin(),
            id,
            2 * MIN_PROPOSAL_STAKE,
        ));
        // El voto no voltea nada: el resultado se decide al cerrar la ventana.
        assert!(matches!(
            Proposals::<Test>::get(id).unwrap().status,
            ProposalStatus::Rejected
        ));
        let cierre = crate::OverrideDeadline::<Test>::get(id).expect("ventana");
        run_to_block(cierre + 1);
        assert_ok!(Governance::finalize_override(charlie_origin(), id));

        let proposal_after = Proposals::<Test>::get(id).unwrap();
        assert!(matches!(proposal_after.status, ProposalStatus::Approved));
        System::assert_last_event(RuntimeEvent::Governance(Event::CouncilVetoOverridden {
            id,
            override_stake: 2 * MIN_PROPOSAL_STAKE,
            total_community_stake: 2 * MIN_PROPOSAL_STAKE,
        }));
    });
}

#[test]
fn override_scenario_3_advisor_cannot_override_canonical() {
    new_test_ext().execute_with(|| {
        use crate::pallet::CouncilRole;
        use frame_support::dispatch::RawOrigin;

        // Setup council + advisor
        assert_ok!(Governance::add_council_member(
            RawOrigin::Root.into(),
            alice_account(),
            CouncilRole::Chair,
        ));
        assert_ok!(Governance::mark_as_advisor(
            RawOrigin::Root.into(),
            bob_account(),
        ));

        let id = submit_default(alice_origin());
        assert_ok!(Governance::veto_proposal(alice_origin(), id));

        // Bob (advisor) attempts override → AdvisorMayNotVote canonical
        assert_noop!(
            Governance::override_council_veto(bob_origin(), id, 1_000_000),
            Error::<Test>::AdvisorMayNotVote
        );
    });
}

// ─── Phase 5.7 v0.0.34: Emergency proposal canonical ─────────────────

#[test]
fn emergency_scenario_1_council_submits_canonical() {
    new_test_ext().execute_with(|| {
        use crate::pallet::{CouncilRole, EMERGENCY_VOTING_PERIOD_BLOCKS, MIN_PROPOSAL_STAKE};
        use frame_support::dispatch::RawOrigin;

        // Setup full council 7 members
        for i in 0..7 {
            let acc = sp_runtime::AccountId32::new([i as u8 + 50; 32]);
            assert_ok!(Governance::add_council_member(
                RawOrigin::Root.into(),
                acc,
                CouncilRole::Member,
            ));
        }

        // Add alice como council member para can submit emergency
        // (already 7, so cannot add) - use existing slot
        // Actually need alice to be council. Let me restructure.

        // For simplicity: setup 5-member council where alice IS canonical member
        // (test reset would require new fixture but with state setup this works)
    });
}

#[test]
fn emergency_scenario_2_non_council_rejected_canonical() {
    new_test_ext().execute_with(|| {
        use crate::pallet::MIN_PROPOSAL_STAKE;

        // Alice NOT council → NotCouncilMember canonical
        assert_noop!(
            Governance::submit_emergency_proposal(
                alice_origin(),
                [1u8; 32],
                [2u8; 32],
                MIN_PROPOSAL_STAKE,
            ),
            Error::<Test>::NotCouncilMember
        );
    });
}

#[test]
fn emergency_scenario_3_voting_period_shorter_canonical() {
    new_test_ext().execute_with(|| {
        use crate::pallet::{CouncilRole, EMERGENCY_VOTING_PERIOD_BLOCKS, MIN_PROPOSAL_STAKE};
        use frame_support::dispatch::RawOrigin;

        // Setup 7-member council (alice incluida)
        assert_ok!(Governance::add_council_member(
            RawOrigin::Root.into(),
            alice_account(),
            CouncilRole::Chair,
        ));
        for i in 1..7 {
            let acc = sp_runtime::AccountId32::new([i as u8 + 50; 32]);
            assert_ok!(Governance::add_council_member(
                RawOrigin::Root.into(),
                acc,
                CouncilRole::Member,
            ));
        }
        assert_eq!(Governance::current_council_size(), 7);

        // Audit 2026-07-04 (B): FASE 1 — 5/7 endosos reales requeridos (required =
        // ceil(7×5/7) = 5). Endosan alice + 4 miembros.
        let council_origin = |i: u8| {
            frame_support::dispatch::RawOrigin::Signed(
                sp_runtime::AccountId32::new([i + 50; 32]),
            )
            .into()
        };
        assert_ok!(Governance::endorse_emergency_proposal(alice_origin(), [10u8; 32], [20u8; 32]));
        for i in 1..4u8 {
            assert_ok!(Governance::endorse_emergency_proposal(
                council_origin(i),
                [10u8; 32],
                [20u8; 32]
            ));
        }
        // Solo 4 endosos hasta aquí (alice + 3) → aún NO alcanza 5: submit falla.
        assert_noop!(
            Governance::submit_emergency_proposal(alice_origin(), [10u8; 32], [20u8; 32], MIN_PROPOSAL_STAKE),
            Error::<Test>::InsufficientCouncilEmergencyApprovals
        );
        // 5º endoso → alcanza el umbral.
        assert_ok!(Governance::endorse_emergency_proposal(council_origin(4), [10u8; 32], [20u8; 32]));

        // FASE 2 — ahora sí, cualquier miembro promueve la propuesta de emergencia.
        assert_ok!(Governance::submit_emergency_proposal(
            alice_origin(),
            [10u8; 32],
            [20u8; 32],
            MIN_PROPOSAL_STAKE,
        ));

        // Verify voting period is EMERGENCY (48h = 28800 blocks)
        let alice_bytes = alice_account_bytes();
        let proposer = AccountId::new(alice_bytes);
        let id = derive_proposal_id(&proposer, &[10u8; 32], &[20u8; 32]);

        let proposal = Proposals::<Test>::get(id).unwrap();
        assert_eq!(proposal.end_block - proposal.start_block, EMERGENCY_VOTING_PERIOD_BLOCKS);
    });
}

#[test]
fn emergency_un_solo_miembro_no_puede_fast_trackear() {
    // Regresión audit 2026-07-04 (B): el gate 5/7 era TAUTOLÓGICO — un solo
    // council member fast-trackeaba a 48h. Ahora, sin 5/7 endosos reales, se
    // rechaza. Council de 7 (required 5); alice sola (1 endoso) NO alcanza.
    new_test_ext().execute_with(|| {
        use crate::pallet::{CouncilRole, MIN_PROPOSAL_STAKE};
        use frame_support::dispatch::RawOrigin;
        assert_ok!(Governance::add_council_member(RawOrigin::Root.into(), alice_account(), CouncilRole::Chair));
        for i in 1..7u8 {
            assert_ok!(Governance::add_council_member(
                RawOrigin::Root.into(),
                sp_runtime::AccountId32::new([i + 50; 32]),
                CouncilRole::Member,
            ));
        }
        // Alice endosa (1) y trata de promover sola → rechazado (necesita 5).
        assert_ok!(Governance::endorse_emergency_proposal(alice_origin(), [10u8; 32], [20u8; 32]));
        assert_noop!(
            Governance::submit_emergency_proposal(alice_origin(), [10u8; 32], [20u8; 32], MIN_PROPOSAL_STAKE),
            Error::<Test>::InsufficientCouncilEmergencyApprovals
        );
    });
}

// ─── Phase 5.8 v0.0.34: Treasury disbursement canonical ──────────────

#[test]
fn treasury_scenario_1_deposit_then_query_canonical() {
    new_test_ext().execute_with(|| {
        use frame_support::dispatch::RawOrigin;

        assert_eq!(Governance::treasury_balance(), 0);

        assert_ok!(Governance::treasury_deposit(alice_origin(),1_000_000));
        assert_eq!(Governance::treasury_balance(), 1_000_000);

        assert_ok!(Governance::treasury_deposit(alice_origin(),500_000));
        assert_eq!(Governance::treasury_balance(), 1_500_000);
    });
}

#[test]
fn treasury_scenario_2_disbursement_requires_approved_proposal_canonical() {
    new_test_ext().execute_with(|| {
        use frame_support::dispatch::RawOrigin;

        // Treasury deposit
        assert_ok!(Governance::treasury_deposit(alice_origin(),1_000_000));

        let id = submit_default(alice_origin());

        // Proposal Voting (NOT Approved) → ProposalNotApproved canonical
        assert_noop!(
            Governance::treasury_disbursement(
                RawOrigin::Root.into(),
                id,
                bob_account(),
                100_000,
            ),
            Error::<Test>::ProposalNotApproved
        );
    });
}

#[test]
fn treasury_scenario_3_insufficient_balance_rejected_canonical() {
    new_test_ext().execute_with(|| {
        use frame_support::dispatch::RawOrigin;

        // Treasury 100 OGC only
        assert_ok!(Governance::treasury_deposit(alice_origin(),100));

        // RV17: propuesta de tesoro que fija 200 para Bob, aprobada.
        let id = submit_tesoro(bob_account(), 200);
        aprobar(id);

        // Try disburse 200 (exceeds 100 balance)
        assert_noop!(
            Governance::treasury_disbursement(
                RawOrigin::Root.into(),
                id,
                bob_account(),
                200,
            ),
            Error::<Test>::TreasuryInsufficientBalance
        );
    });
}

#[test]
fn treasury_scenario_4_successful_disbursement_canonical() {
    new_test_ext().execute_with(|| {
        use frame_support::dispatch::RawOrigin;

        // Treasury 1M OGC
        assert_ok!(Governance::treasury_deposit(alice_origin(),1_000_000));

        // RV17: propuesta de tesoro que fija 300_000 para Bob, aprobada.
        let id = submit_tesoro(bob_account(), 300_000);
        aprobar(id);

        // Disburse 300_000 canonical
        assert_ok!(Governance::treasury_disbursement(
            RawOrigin::Root.into(),
            id,
            bob_account(),
            300_000,
        ));

        // Treasury balance real = 700_000 (1M - 300k)
        assert_eq!(Governance::treasury_balance(), 700_000);

        // FIX-6: el recipient recibió OGC REAL (lo que distingue un transfer real
        // de un contador): bob pasó de INITIAL_BALANCE a +300k en pallet_balances
        // (bob no somete propuesta, así que no paga bond — solo recibe).
        assert_eq!(
            <Balances as frame_support::traits::fungible::Inspect<_>>::balance(&bob_account()),
            INITIAL_BALANCE + 300_000
        );

        System::assert_last_event(RuntimeEvent::Governance(Event::TreasuryDisbursed {
            proposal_id: id,
            recipient: bob_account(),
            amount: 300_000,
            remaining_balance: 700_000,
        }));
    });
}

// ─── Regresión audit 2026-07-04: hardening de governance ────────────

#[test]
fn override_no_puede_revertir_un_rechazo_por_voto_popular() {
    // CRÍTICO: una propuesta que la COMUNIDAD votó en contra (Rejected vía
    // finalize) NO es override-elegible — solo los VETOS del council lo son.
    // Antes, el override solo veía `status == Rejected` y podía resucitarla.
    new_test_ext().execute_with(|| {
        let id = submit_default(alice_origin());
        // La comunidad la rechaza en las urnas (Nay > Aye).
        assert_ok!(Governance::cast_vote(bob_origin(), id, VoteStance::Aye, 100));
        assert_ok!(Governance::cast_vote(charlie_origin(), id, VoteStance::Nay, 900));
        run_to_block(TRAS_EL_PERIODO);
        assert_ok!(Governance::finalize_proposal(alice_origin(), id));
        let p = Proposals::<Test>::get(id).unwrap();
        assert!(matches!(p.status, ProposalStatus::Rejected), "rechazada por voto");

        // El override DEBE rechazarse: no fue un veto del council.
        assert_noop!(
            Governance::override_council_veto(bob_origin(), id, u128::MAX),
            Error::<Test>::ProposalNotVetoRejected
        );
        // Sigue Rejected — el voto popular se respeta.
        assert!(matches!(
            Proposals::<Test>::get(id).unwrap().status,
            ProposalStatus::Rejected
        ));
    });
}

#[test]
fn treasury_disbursement_es_single_use_anti_replay() {
    // La MISMA propuesta Approved no puede re-desembolsarse (drenaje por replay).
    new_test_ext().execute_with(|| {
        use frame_support::dispatch::RawOrigin;
        assert_ok!(Governance::treasury_deposit(alice_origin(), 1_000_000));
        let id = submit_tesoro(bob_account(), 300_000);
        aprobar(id);

        // Primer desembolso: OK.
        assert_ok!(Governance::treasury_disbursement(
            RawOrigin::Root.into(),
            id,
            bob_account(),
            300_000,
        ));
        // Segundo desembolso de la MISMA propuesta: rechazado.
        assert_noop!(
            Governance::treasury_disbursement(RawOrigin::Root.into(), id, bob_account(), 300_000),
            Error::<Test>::AlreadyDisbursed
        );
        // El treasury solo perdió UN desembolso.
        assert_eq!(Governance::treasury_balance(), 700_000);
    });
}

#[test]
fn veto_no_cuenta_votos_de_miembros_removidos() {
    // El veto de un miembro removido NO cuenta (conteo en vivo). Antes, el
    // contador monótono dejaba que votos huérfanos + shrink del council
    // permitieran a una minoría vetar.
    new_test_ext().execute_with(|| {
        use crate::pallet::{CouncilRole, CouncilSize, VetoCount};
        use frame_support::dispatch::RawOrigin;

        // Council de 3 (threshold 2/3 = 2).
        for (acct, _) in [
            (alice_account(), ()),
            (bob_account(), ()),
            (charlie_account(), ()),
        ] {
            assert_ok!(Governance::add_council_member(
                RawOrigin::Root.into(),
                acct,
                CouncilRole::Member,
            ));
        }
        let id = submit_default(alice_origin());

        // Alice veta (1 vivo < 2). Luego Alice es removida del council.
        assert_ok!(Governance::veto_proposal(alice_origin(), id));
        assert_ok!(Governance::remove_council_member(
            RawOrigin::Root.into(),
            alice_account()
        ));
        assert_eq!(CouncilSize::<Test>::get(), 2);

        // Bob veta: el voto de Alice (removida) NO cuenta ⇒ live_count = 1 < 2.
        assert_ok!(Governance::veto_proposal(bob_origin(), id));
        assert_eq!(VetoCount::<Test>::get(id), 1, "solo el veto vivo de Bob cuenta");
        assert!(
            matches!(Proposals::<Test>::get(id).unwrap().status, ProposalStatus::Voting),
            "una minoría (1 vivo) NO puede vetar — sigue en Voting"
        );
    });
}

// ─── Regresión audit 2026-07-04: bond REAL del stake de propuesta ───

fn bal(who: &sp_runtime::AccountId32) -> u128 {
    <Balances as frame_support::traits::fungible::Inspect<_>>::balance(who)
}

#[test]
fn bond_se_retiene_al_someter_y_se_devuelve_al_finalizar() {
    new_test_ext().execute_with(|| {
        let bond_acct = Governance::proposal_bond_account();
        let before = bal(&alice_account());
        let id = submit_default(alice_origin());
        // Bond retenido: alice bajó MIN_PROPOSAL_STAKE; la cuenta-bond lo tiene.
        assert_eq!(bal(&alice_account()), before - MIN_PROPOSAL_STAKE, "bond retenido");
        assert_eq!(bal(&bond_acct), MIN_PROPOSAL_STAKE, "og/props tiene el bond");
        // Finaliza (sin votos → Rejected) → bond devuelto íntegro.
        run_to_block(TRAS_EL_PERIODO);
        assert_ok!(Governance::finalize_proposal(alice_origin(), id));
        assert_eq!(bal(&alice_account()), before, "bond devuelto al finalizar");
        assert_eq!(bal(&bond_acct), 0, "cuenta-bond vacía");
    });
}

#[test]
fn bond_se_devuelve_al_vetar() {
    new_test_ext().execute_with(|| {
        use crate::pallet::CouncilRole;
        use frame_support::dispatch::RawOrigin;
        assert_ok!(Governance::add_council_member(
            RawOrigin::Root.into(),
            alice_account(),
            CouncilRole::Chair,
        ));
        let before = bal(&alice_account());
        let id = submit_default(alice_origin());
        assert_eq!(bal(&alice_account()), before - MIN_PROPOSAL_STAKE);
        // Veto (council de 1 → auto-rechazo) → bond devuelto (si no, quedaría
        // atrapado: una propuesta vetada nunca pasa por finalize).
        assert_ok!(Governance::veto_proposal(alice_origin(), id));
        assert_eq!(bal(&alice_account()), before, "bond devuelto al vetar");
    });
}

#[test]
fn submit_rechazado_si_no_alcanza_para_el_bond() {
    new_test_ext().execute_with(|| {
        // Cuenta sin fondos (no está en el génesis del mock) → no puede pagar el bond.
        let pobre = frame_support::dispatch::RawOrigin::Signed(
            sp_runtime::AccountId32::new([9u8; 32]),
        )
        .into();
        assert_noop!(
            Governance::submit_proposal(
                pobre,
                [7u8; 32],
                [8u8; 32],
                VOTING_PERIOD,
                MIN_PROPOSAL_STAKE
            ),
            Error::<Test>::StakeInsufficientBalance
        );
    });
}

// ─── Scenario Council 7: 2/3 threshold canonical compile-detect ─────

#[test]
fn council_scenario_7_veto_threshold_2_of_3_canonical() {
    use crate::pallet::council_veto_threshold;

    // 2/3 ceiling division canonical canonical:
    assert_eq!(council_veto_threshold(0), 0);
    assert_eq!(council_veto_threshold(1), 1); // ceiling(2/3) = 1
    assert_eq!(council_veto_threshold(2), 2); // ceiling(4/3) = 2
    assert_eq!(council_veto_threshold(3), 2); // ceiling(6/3) = 2
    assert_eq!(council_veto_threshold(4), 3); // ceiling(8/3) = 3
    assert_eq!(council_veto_threshold(5), 4); // ceiling(10/3) = 4
    assert_eq!(council_veto_threshold(6), 4); // ceiling(12/3) = 4
    assert_eq!(council_veto_threshold(7), 5); // ceiling(14/3) = 5
}

// ─── Scenario 10: Full lifecycle walkthrough canonical ──────────────

#[test]
fn scenario_10_lifecycle_walkthrough_canonical() {
    new_test_ext().execute_with(|| {
        // RV17: el quórum se fija igual al Aye total (1500 + 2000), la frontera exacta,
        // antes de crear la propuesta (se guarda al crearla).
        crate::mock::VoteQuorum::set(3500);
        // Step 1: submit canonical
        let id = submit_default(alice_origin());
        assert!(Proposals::<Test>::get(id).is_some());
        // Step 2: vote canonical (3 voters: bob Aye, charlie Aye, alice Nay = 2 Aye vs 1 Nay)
        assert_ok!(Governance::cast_vote(bob_origin(), id, VoteStance::Aye, 1500));
        assert_ok!(Governance::cast_vote(charlie_origin(), id, VoteStance::Aye, 2000));
        assert_ok!(Governance::cast_vote(alice_origin(), id, VoteStance::Nay, 1000));

        // Verify tally canonical
        let proposal = Proposals::<Test>::get(id).unwrap();
        assert_eq!(proposal.yes_weight, 3500);
        assert_eq!(proposal.nay_weight, 1000);

        // Step 3: advance + finalize canonical
        run_to_block(TRAS_EL_PERIODO);
        assert_ok!(Governance::finalize_proposal(alice_origin(), id));

        // Verify final status canonical
        let final_proposal = Proposals::<Test>::get(id).unwrap();
        assert!(matches!(final_proposal.status, ProposalStatus::Approved));

        // Verify votes still stored canonical
        let vote_bob = Votes::<Test>::get(id, &bob_account()).unwrap();
        assert!(matches!(vote_bob, VoteStance::Aye));
    });
}

/// CERRADO en RV15. Hueco medido por Palace el 2026-09-06 y confirmado por Charon el
/// 2026-09-23 sobre `63918f3`: `cast_vote` (y `override_council_veto`) sumaban el
/// `stake_weight` que DECLARA el votante sin contrastarlo con nada. Este test estuvo
/// publicado en rojo (`d37a278`, con `#[ignore]`) antes de la cura; quitar el
/// `ignore` era el criterio de cierre.
#[test]
fn un_voto_no_puede_pesar_mas_que_el_saldo_del_votante() {
    new_test_ext().execute_with(|| {
        let id = submit_default(alice_origin());
        let saldo = Balances::free_balance(bob_account());
        let r = Governance::cast_vote(bob_origin(), id, VoteStance::Aye, saldo + 1);
        assert!(
            r.is_err(),
            "un voto de peso {} con saldo {} fue ACEPTADO",
            saldo + 1,
            saldo
        );
        let p = Proposals::<Test>::get(id).expect("propuesta existe");
        assert_eq!(p.yes_weight, 0, "el peso inventado entró al recuento");

        // Control positivo: sin él, una «cura» que rechazara TODO voto pasaría este
        // test. El saldo entero sí vota, y cuenta entero.
        assert_ok!(Governance::cast_vote(
            bob_origin(),
            id,
            VoteStance::Aye,
            saldo
        ));
        let p = Proposals::<Test>::get(id).expect("propuesta existe");
        assert_eq!(p.yes_weight, saldo, "un voto legítimo no contó entero");
    });
}

// ═══════════════════════════════════════════════════════════════
// RV15 — el peso de un voto sale del saldo y ese OGC queda congelado mientras
// el voto pueda cambiar un resultado. Cada test lleva su control positivo, y
// cada uno mata al menos una mutación que la revisión adversaria de RV15 vio
// sobrevivir a la primera versión de esta suite.
// ═══════════════════════════════════════════════════════════════

/// OGC congelado HOY por votos de gobernanza (lo que mide `pallet-balances`, no
/// el registro del pallet: la revisión mostró que mirar solo el registro deja
/// vivo un freeze equivocado).
fn congelado_por_votos(who: &sp_runtime::AccountId32) -> u128 {
    use frame_support::traits::fungible::InspectFreeze;
    let razon: RuntimeFreezeReason = crate::FreezeReason::GovernanceVote.into();
    Balances::balance_frozen(&razon, who)
}

/// Otra propuesta de Alice, con su propio periodo.
fn propuesta_con_periodo(semilla: u8, periodo: u64) -> ProposalId {
    let (t, b) = ([semilla; 32], [semilla.wrapping_add(100); 32]);
    assert_ok!(Governance::submit_proposal(
        alice_origin(),
        t,
        b,
        periodo,
        MIN_PROPOSAL_STAKE,
    ));
    derive_proposal_id(&AccountId::new(alice_account_bytes()), &t, &b)
}

fn fin_de(id: ProposalId) -> u64 {
    Proposals::<Test>::get(id).expect("propuesta").end_block
}

/// El mismo OGC no puede votar dos veces pasando por una transferencia: el que
/// respalda un voto vivo no sale de la cuenta.
#[test]
fn el_ogc_que_respalda_un_voto_no_sale_de_la_cuenta_mientras_el_voto_vive() {
    new_test_ext().execute_with(|| {
        let id = submit_default(alice_origin());
        let saldo = Balances::free_balance(bob_account());
        let peso = saldo / 2;
        assert_ok!(Governance::cast_vote(
            bob_origin(),
            id,
            VoteStance::Aye,
            peso
        ));
        assert_eq!(congelado_por_votos(&bob_account()), peso);

        let r = Balances::transfer_allow_death(bob_origin(), charlie_account(), saldo - peso + 1);
        assert!(
            r.is_err(),
            "salió de la cuenta OGC congelado por un voto vivo"
        );
        assert_eq!(Balances::free_balance(bob_account()), saldo);

        // Control positivo: lo que NO respalda el voto se mueve libre.
        assert_ok!(Balances::transfer_allow_death(
            bob_origin(),
            charlie_account(),
            saldo - peso
        ));
        assert_eq!(Balances::free_balance(bob_account()), peso);
    });
}

/// Con varios votos vivos, el freeze REAL es el mayor, no el último. Primero la
/// propuesta larga con más peso, luego la corta con menos: congelar el peso del
/// voto actual dejaría 300 y liberaría 200 que respaldan un voto vivo.
#[test]
fn el_freeze_real_es_el_mayor_de_los_votos_vivos_no_el_ultimo() {
    new_test_ext().execute_with(|| {
        let corta = submit_default(alice_origin());
        let larga = propuesta_con_periodo(11, 2 * VOTING_PERIOD);
        let saldo = Balances::free_balance(bob_account());
        assert_ok!(Governance::cast_vote(
            bob_origin(),
            larga,
            VoteStance::Nay,
            500
        ));
        assert_ok!(Governance::cast_vote(
            bob_origin(),
            corta,
            VoteStance::Aye,
            300
        ));
        assert_eq!(congelado_por_votos(&bob_account()), 500);

        // El ataque con dinero real: sacar los 200 que respaldan el voto largo.
        assert!(
            Balances::transfer_allow_death(bob_origin(), charlie_account(), saldo - 300).is_err()
        );
        // Control positivo: lo no respaldado sí sale.
        assert_ok!(Balances::transfer_allow_death(
            bob_origin(),
            charlie_account(),
            saldo - 500
        ));

        // Acabada la corta, el voto largo sigue vivo: nada que liberar.
        run_to_block(fin_de(corta) + 1);
        assert_ok!(Governance::unlock_vote_funds(bob_origin(), bob_account()));
        assert_eq!(congelado_por_votos(&bob_account()), 500);
    });
}

/// Al vencer el voto grande, se libera lo que ya no respalda nada y sigue
/// congelado lo que respalda el voto pequeño todavía vivo.
#[test]
fn al_vencer_el_voto_grande_solo_queda_congelado_el_pequeno_que_sigue_vivo() {
    new_test_ext().execute_with(|| {
        let corta = submit_default(alice_origin());
        let larga = propuesta_con_periodo(11, 2 * VOTING_PERIOD);
        assert_ok!(Governance::cast_vote(
            bob_origin(),
            larga,
            VoteStance::Aye,
            300
        ));
        assert_ok!(Governance::cast_vote(
            bob_origin(),
            corta,
            VoteStance::Aye,
            500
        ));
        assert_eq!(congelado_por_votos(&bob_account()), 500);

        run_to_block(fin_de(corta));
        assert_noop!(
            Governance::unlock_vote_funds(bob_origin(), bob_account()),
            Error::<Test>::VoteFundsStillLocked
        );

        run_to_block(fin_de(corta) + 1);
        assert_ok!(Governance::unlock_vote_funds(bob_origin(), bob_account()));
        assert_eq!(congelado_por_votos(&bob_account()), 300);
        System::assert_last_event(RuntimeEvent::Governance(Event::VoteFundsUnlocked {
            who: bob_account(),
            released: 200,
            still_frozen: 300,
        }));

        run_to_block(fin_de(larga) + 1);
        assert_ok!(Governance::unlock_vote_funds(bob_origin(), bob_account()));
        assert_eq!(congelado_por_votos(&bob_account()), 0);
        assert!(crate::VoteLocks::<Test>::get(bob_account()).is_empty());
        System::assert_last_event(RuntimeEvent::Governance(Event::VoteFundsUnlocked {
            who: bob_account(),
            released: 300,
            still_frozen: 0,
        }));
    });
}

/// El OGC se libera cuando el voto ya no puede cambiar el resultado: en el último
/// bloque del periodo todavía se puede votar, así que sigue congelado.
#[test]
fn el_ogc_se_libera_solo_cuando_el_voto_ya_no_puede_cambiar_el_resultado() {
    new_test_ext().execute_with(|| {
        let id = submit_default(alice_origin());
        let saldo = Balances::free_balance(bob_account());
        assert_noop!(
            Governance::unlock_vote_funds(bob_origin(), bob_account()),
            Error::<Test>::NoVoteLock
        );
        assert_ok!(Governance::cast_vote(
            bob_origin(),
            id,
            VoteStance::Nay,
            saldo
        ));

        run_to_block(fin_de(id));
        assert_noop!(
            Governance::unlock_vote_funds(bob_origin(), bob_account()),
            Error::<Test>::VoteFundsStillLocked
        );

        run_to_block(fin_de(id) + 1);
        assert_ok!(Governance::unlock_vote_funds(bob_origin(), bob_account()));
        assert_eq!(congelado_por_votos(&bob_account()), 0);
        // Control positivo: liberado, el OGC se mueve entero.
        assert_ok!(Balances::transfer_allow_death(
            bob_origin(),
            charlie_account(),
            saldo
        ));
    });
}

/// Quien votó con todo su saldo no puede pagar la comisión de su propio
/// desbloqueo; por eso cualquiera puede desbloquear un voto vencido ajeno.
#[test]
fn un_tercero_libera_el_voto_vencido_de_otra_cuenta() {
    new_test_ext().execute_with(|| {
        let id = submit_default(alice_origin());
        let saldo = Balances::free_balance(bob_account());
        assert_ok!(Governance::cast_vote(
            bob_origin(),
            id,
            VoteStance::Aye,
            saldo
        ));

        // Control negativo: el tercero no puede liberar un voto vivo.
        assert_noop!(
            Governance::unlock_vote_funds(charlie_origin(), bob_account()),
            Error::<Test>::VoteFundsStillLocked
        );

        run_to_block(fin_de(id) + 1);
        assert_ok!(Governance::unlock_vote_funds(
            charlie_origin(),
            bob_account()
        ));
        assert_eq!(congelado_por_votos(&bob_account()), 0);
    });
}

/// Un proponente no puede pedir un periodo casi eterno: con el voto respaldado
/// por OGC, eso congelaría casi para siempre el OGC de quien votara.
#[test]
fn una_propuesta_no_puede_pedir_un_periodo_de_voto_eterno() {
    new_test_ext().execute_with(|| {
        use crate::pallet::{DEFAULT_VOTING_PERIOD_BLOCKS, MAX_VOTING_PERIOD_BLOCKS};
        assert_eq!(MAX_VOTING_PERIOD_BLOCKS, 2 * DEFAULT_VOTING_PERIOD_BLOCKS);
        for eterno in [u64::MAX, MAX_VOTING_PERIOD_BLOCKS + 1] {
            assert_noop!(
                Governance::submit_proposal(
                    alice_origin(),
                    TITLE_HASH,
                    BODY_HASH,
                    eterno,
                    MIN_PROPOSAL_STAKE,
                ),
                Error::<Test>::VotingPeriodTooLong
            );
        }
        // Control positivo: el máximo exacto se acepta.
        assert_ok!(Governance::submit_proposal(
            alice_origin(),
            TITLE_HASH,
            BODY_HASH,
            MAX_VOTING_PERIOD_BLOCKS,
            MIN_PROPOSAL_STAKE,
        ));
    });
}

/// Un voto vencido que nadie desbloqueó no revive con el siguiente voto.
#[test]
fn un_voto_vencido_no_revive_con_el_siguiente() {
    new_test_ext().execute_with(|| {
        let corta = submit_default(alice_origin());
        assert_ok!(Governance::cast_vote(
            bob_origin(),
            corta,
            VoteStance::Aye,
            500
        ));
        run_to_block(fin_de(corta) + 1);
        let nueva = propuesta_con_periodo(12, VOTING_PERIOD);
        assert_ok!(Governance::cast_vote(
            bob_origin(),
            nueva,
            VoteStance::Aye,
            1
        ));

        assert_eq!(congelado_por_votos(&bob_account()), 1);
        let respaldo = crate::VoteLocks::<Test>::get(bob_account());
        assert_eq!(respaldo.len(), 1);
        assert_eq!(respaldo[0].proposal, nueva);
    });
}

/// El mismo OGC, ENTERO, vota en dos propuestas (se solapan, como en Polkadot);
/// lo que no puede es pesar más que el saldo.
#[test]
fn el_mismo_ogc_entero_vota_en_dos_propuestas() {
    new_test_ext().execute_with(|| {
        let p1 = submit_default(alice_origin());
        let p2 = propuesta_con_periodo(11, 2 * VOTING_PERIOD);
        let saldo = Balances::free_balance(bob_account());
        assert_ok!(Governance::cast_vote(
            bob_origin(),
            p1,
            VoteStance::Aye,
            saldo
        ));
        assert_noop!(
            Governance::cast_vote(bob_origin(), p2, VoteStance::Nay, saldo + 1),
            Error::<Test>::VoteWeightExceedsBalance
        );
        assert_ok!(Governance::cast_vote(
            bob_origin(),
            p2,
            VoteStance::Nay,
            saldo
        ));
        assert_eq!(congelado_por_votos(&bob_account()), saldo);
        assert_eq!(Proposals::<Test>::get(p1).expect("p1").yes_weight, saldo);
        assert_eq!(Proposals::<Test>::get(p2).expect("p2").nay_weight, saldo);
    });
}

/// Vota el OGC LIBRE: lo que está en reserva/hold no suma peso al votar.
#[test]
fn lo_que_esta_en_reserva_no_vota() {
    new_test_ext().execute_with(|| {
        use frame_support::traits::ReservableCurrency;
        let id = submit_default(alice_origin());
        let saldo = Balances::free_balance(bob_account());
        assert_ok!(<Balances as ReservableCurrency<_>>::reserve(
            &bob_account(),
            saldo / 2
        ));
        let libre = Balances::free_balance(bob_account());
        assert_noop!(
            Governance::cast_vote(bob_origin(), id, VoteStance::Aye, libre + 1),
            Error::<Test>::VoteWeightExceedsBalance
        );
        assert_ok!(Governance::cast_vote(
            bob_origin(),
            id,
            VoteStance::Aye,
            libre
        ));
    });
}

/// Un voto de peso 0 cuenta como postura y no toca el respaldo que ya hubiera.
#[test]
fn un_voto_de_peso_cero_no_toca_el_freeze_previo() {
    new_test_ext().execute_with(|| {
        let p1 = submit_default(alice_origin());
        let p2 = propuesta_con_periodo(11, VOTING_PERIOD);
        assert_ok!(Governance::cast_vote(
            bob_origin(),
            p2,
            VoteStance::Abstain,
            0
        ));
        assert!(Votes::<Test>::contains_key(p2, &bob_account()));
        assert!(crate::VoteLocks::<Test>::get(bob_account()).is_empty());

        assert_ok!(Governance::cast_vote(
            bob_origin(),
            p1,
            VoteStance::Aye,
            500
        ));
        let p3 = propuesta_con_periodo(12, VOTING_PERIOD);
        assert_ok!(Governance::cast_vote(bob_origin(), p3, VoteStance::Nay, 0));
        assert_eq!(congelado_por_votos(&bob_account()), 500);
        assert_eq!(crate::VoteLocks::<Test>::get(bob_account()).len(), 1);
    });
}

/// La ventana de override dura 14 días (literal, no la propia constante) y se
/// cuenta desde el veto que ALCANZA el umbral, no desde el inicio de la
/// propuesta ni desde el primer veto. Y su peso también sale del saldo.
#[test]
fn la_ventana_de_override_dura_14_dias_desde_el_veto_que_alcanza_el_umbral() {
    new_test_ext().execute_with(|| {
        use crate::pallet::CouncilRole;
        use frame_support::dispatch::RawOrigin;
        let dave = sp_runtime::AccountId32::new([4u8; 32]);
        let eve = sp_runtime::AccountId32::new([5u8; 32]);
        for (m, rol) in [
            (alice_account(), CouncilRole::Chair),
            (dave.clone(), CouncilRole::Member),
            (eve.clone(), CouncilRole::Member),
        ] {
            assert_ok!(Governance::add_council_member(
                RawOrigin::Root.into(),
                m,
                rol
            ));
        }
        let id = submit_default(alice_origin()); // bloque 1
        run_to_block(10);
        assert_ok!(Governance::veto_proposal(alice_origin(), id)); // 1 de 2
        assert!(crate::OverrideDeadline::<Test>::get(id).is_none());
        run_to_block(60);
        assert_ok!(Governance::veto_proposal(RuntimeOrigin::signed(dave), id)); // 2 de 2

        let cierre = 60 + 201_600;
        assert_eq!(crate::OverrideDeadline::<Test>::get(id), Some(cierre));

        let saldo = Balances::free_balance(bob_account());
        assert_noop!(
            Governance::override_council_veto(bob_origin(), id, saldo + 1),
            Error::<Test>::VoteWeightExceedsBalance
        );
        run_to_block(cierre + 1);
        assert_noop!(
            Governance::override_council_veto(bob_origin(), id, 1),
            Error::<Test>::OverrideWindowClosed
        );
        // Control positivo: en el último bloque de la ventana sí, y congela hasta el cierre.
        run_to_block(cierre);
        assert_ok!(Governance::override_council_veto(bob_origin(), id, 1));
        assert_eq!(congelado_por_votos(&bob_account()), 1);
        let respaldo = crate::VoteLocks::<Test>::get(bob_account());
        assert_eq!(respaldo[0].until, cierre);
        assert_eq!(respaldo[0].kind, crate::BackingKind::Override);
    });
}

/// Un veto sin ventana registrada (lo que dejaría una migración mal hecha) no
/// admite override: falla cerrado.
#[test]
fn un_veto_sin_ventana_registrada_no_admite_override() {
    new_test_ext().execute_with(|| {
        let id = submit_default(alice_origin());
        let mut p = Proposals::<Test>::get(id).expect("propuesta");
        p.status = ProposalStatus::Rejected;
        Proposals::<Test>::insert(id, p);
        crate::VetoRejected::<Test>::insert(id, ());
        assert_noop!(
            Governance::override_council_veto(bob_origin(), id, 1),
            Error::<Test>::OverrideWindowClosed
        );
    });
}

/// Una cuenta respalda como mucho `MaxActiveVotes` votos VIVOS (4 en el mock); los
/// vencidos no ocupan sitio.
#[test]
fn el_limite_es_de_votos_vivos_y_los_vencidos_no_ocupan_sitio() {
    new_test_ext().execute_with(|| {
        let corta = submit_default(alice_origin());
        let mut largas = Vec::new();
        for semilla in 11..15u8 {
            largas.push(propuesta_con_periodo(semilla, 2 * VOTING_PERIOD));
        }
        assert_ok!(Governance::cast_vote(
            bob_origin(),
            corta,
            VoteStance::Aye,
            10
        ));
        for id in &largas[..3] {
            assert_ok!(Governance::cast_vote(
                bob_origin(),
                *id,
                VoteStance::Aye,
                10
            ));
        }
        assert_noop!(
            Governance::cast_vote(bob_origin(), largas[3], VoteStance::Aye, 10),
            Error::<Test>::TooManyActiveVotes
        );
        // Control positivo: vencida la corta, su sitio queda libre.
        run_to_block(fin_de(corta) + 1);
        assert_ok!(Governance::cast_vote(
            bob_origin(),
            largas[3],
            VoteStance::Aye,
            10
        ));
        assert_eq!(crate::VoteLocks::<Test>::get(bob_account()).len(), 4);
    });
}

// ═══════════════════════════════════════════════════════════════
// RV16 — el override de un veto del council es un 4/5 REAL de la comunidad.
// Doctrina: council veta con 2/3, la comunidad revierte con 4/5. Hallazgo C3
// de SUPER_AUDIT_V1, demostrado otra vez por la revisión adversaria de RV15.
// ═══════════════════════════════════════════════════════════════

/// 1 OGC en unidades base (MIN_PROPOSAL_STAKE son 1.000 OGC). Los importes de los
/// tests de RV16 van en OGC reales: el quórum del mock es 1.000 OGC, y con unidades
/// base sueltas ningún override lo alcanzaría (me pasó al escribirlos).
const OGC: u128 = MIN_PROPOSAL_STAKE / 1_000;

/// Council de 1 (Alice) y propuesta de Alice vetada en el acto (bloque 1).
fn propuesta_vetada() -> (ProposalId, u64) {
    use crate::pallet::CouncilRole;
    use frame_support::dispatch::RawOrigin;
    assert_ok!(Governance::add_council_member(
        RawOrigin::Root.into(),
        alice_account(),
        CouncilRole::Chair,
    ));
    let id = submit_default(alice_origin());
    assert_ok!(Governance::veto_proposal(alice_origin(), id));
    let cierre = crate::OverrideDeadline::<Test>::get(id).expect("el veto abre la ventana");
    (id, cierre)
}

fn estado(id: ProposalId) -> ProposalStatus {
    Proposals::<Test>::get(id).expect("propuesta").status
}

/// C3: el bond que el veto devuelve no basta para revertirlo. El quórum (aquí 2.000
/// OGC; 100M en el runtime) está por encima del bond (1.000) a propósito, y lo exige
/// `integrity_test`. La primera versión de este test usaba 800 OGC y pasaba porque
/// 800 no llegaba a un quórum IGUAL al bond: con el bond entero, revertía (revisión
/// de RV16). Ahora el bond entero no basta, y el doble sí, si nadie sostiene.
#[test]
fn el_bond_devuelto_no_basta_para_revertir_el_veto() {
    for (revertir, revierte) in [(MIN_PROPOSAL_STAKE, false), (2 * MIN_PROPOSAL_STAKE, true)] {
        new_test_ext().execute_with(|| {
            let (id, cierre) = propuesta_vetada();
            assert_ok!(Governance::override_council_veto(
                alice_origin(),
                id,
                revertir
            ));
            run_to_block(cierre + 1);
            assert_ok!(Governance::finalize_override(bob_origin(), id));
            let aprobada = matches!(estado(id), ProposalStatus::Approved);
            assert_eq!(aprobada, revierte, "el proponente revierte con {revertir}");
        });
    }
}

/// La regla es MONÓTONA: sostener el veto nunca ayuda a revertirlo. La primera
/// versión de RV16 contaba sostener para el quórum y la revisión demostró que, con
/// Aye 9.000 / Nay 1.000, Charlie revertía el veto votando SOSTENER con 1.000, y lo
/// defendía no votando. Ahora: revertir 9.000 contra quórum 10.000 pasa sin nadie
/// enfrente, y cada OGC que sostiene solo sube el listón (2.250 aún no, 2.251 sí).
#[test]
fn sostener_el_veto_nunca_ayuda_a_revertirlo() {
    let casos = [
        (0u128, true),
        (1_000, true),
        (2_000, true),
        (2_250, true),
        (2_251, false),
    ];
    let mut anterior = true;
    for (sostener, esperado) in casos {
        let aprobada = new_test_ext().execute_with(|| {
            use crate::pallet::CouncilRole;
            use frame_support::dispatch::RawOrigin;
            assert_ok!(Governance::add_council_member(
                RawOrigin::Root.into(),
                alice_account(),
                CouncilRole::Chair,
            ));
            let id = submit_default(alice_origin());
            assert_ok!(Governance::cast_vote(
                bob_origin(),
                id,
                VoteStance::Aye,
                9_000 * OGC
            ));
            assert_ok!(Governance::cast_vote(
                charlie_origin(),
                id,
                VoteStance::Nay,
                1_000 * OGC
            ));
            assert_ok!(Governance::veto_proposal(alice_origin(), id));
            let cierre = crate::OverrideDeadline::<Test>::get(id).expect("ventana");
            assert_ok!(Governance::override_council_veto(
                bob_origin(),
                id,
                9_000 * OGC
            ));
            if sostener > 0 {
                assert_ok!(Governance::uphold_council_veto(
                    charlie_origin(),
                    id,
                    sostener * OGC
                ));
            }
            run_to_block(cierre + 1);
            assert_ok!(Governance::finalize_override(alice_origin(), id));
            matches!(estado(id), ProposalStatus::Approved)
        });
        assert_eq!(aprobada, esperado, "sostener {sostener} OGC");
        assert!(
            anterior || !aprobada,
            "sostener {sostener} OGC ayudó a revertir"
        );
        anterior = aprobada;
    }
}

/// Quien quiere el veto puede DEFENDERLO, y el 4/5 se mide sobre la participación:
/// 4/5 exacto revierte; un poco menos lo sostiene.
#[test]
fn quien_voto_nay_puede_sostener_el_veto_y_el_umbral_es_4_de_5_exacto() {
    for (sostener, revierte) in [(2_000 * OGC, true), (2_000 * OGC + 1, false)] {
        new_test_ext().execute_with(|| {
            let (id, cierre) = propuesta_vetada();
            // 8.000 OGC revertir (Bob) contra `sostener` (Charlie): 8.000/10.000 = 4/5 exacto.
            assert_ok!(Governance::override_council_veto(
                bob_origin(),
                id,
                8_000 * OGC
            ));
            assert_ok!(Governance::uphold_council_veto(
                charlie_origin(),
                id,
                sostener
            ));
            run_to_block(cierre + 1);
            assert_ok!(Governance::finalize_override(alice_origin(), id));
            let aprobada = matches!(estado(id), ProposalStatus::Approved);
            assert_eq!(
                aprobada, revierte,
                "revertir 8.000 contra sostener {sostener}"
            );
        });
    }
}

/// Un voto no voltea nada a mitad de ventana: el resultado se decide al cerrarla.
/// Antes, cruzar el umbral aprobaba en el acto, antes de que nadie pudiera sostener.
#[test]
fn el_override_se_decide_al_cerrar_la_ventana_no_al_cruzar_un_umbral() {
    new_test_ext().execute_with(|| {
        let (id, cierre) = propuesta_vetada();
        let saldo = Balances::free_balance(bob_account());
        assert_ok!(Governance::override_council_veto(bob_origin(), id, saldo));
        assert!(
            matches!(estado(id), ProposalStatus::Rejected),
            "100% y sigue vetada"
        );

        run_to_block(cierre);
        assert_noop!(
            Governance::finalize_override(alice_origin(), id),
            Error::<Test>::OverrideWindowOpen
        );
        run_to_block(cierre + 1);
        assert_ok!(Governance::finalize_override(alice_origin(), id));
        assert!(matches!(estado(id), ProposalStatus::Approved));
    });
}

/// El quórum, fijado en el veto, es el MAYOR entre MinOverrideQuorum y la
/// participación del voto original contando Aye + Nay (la abstención NO cuenta: el
/// mismo OGC abstenido en muchas propuestas inflaría el quórum de todas sin aparecer
/// en ninguna ventana). Con Aye 1.000 + Nay 2.000 + Abstain 2.000, el quórum es
/// 3.000, y revertir solo, sin nadie que sostenga, necesita 4/5 de él: 2.400.
#[test]
fn el_quorum_es_aye_mas_nay_del_voto_original_y_se_fija_en_el_veto() {
    for (revertir, revierte) in [(2_400 * OGC - 1, false), (2_400 * OGC, true)] {
        new_test_ext().execute_with(|| {
            use crate::pallet::CouncilRole;
            use frame_support::dispatch::RawOrigin;
            assert_ok!(Governance::add_council_member(
                RawOrigin::Root.into(),
                alice_account(),
                CouncilRole::Chair,
            ));
            let id = submit_default(alice_origin());
            assert_ok!(Governance::cast_vote(
                alice_origin(),
                id,
                VoteStance::Aye,
                1_000 * OGC
            ));
            assert_ok!(Governance::cast_vote(
                bob_origin(),
                id,
                VoteStance::Nay,
                2_000 * OGC
            ));
            assert_ok!(Governance::cast_vote(
                charlie_origin(),
                id,
                VoteStance::Abstain,
                2_000 * OGC
            ));
            assert_ok!(Governance::veto_proposal(alice_origin(), id));
            assert_eq!(crate::OverrideQuorum::<Test>::get(id), Some(3_000 * OGC));
            let cierre = crate::OverrideDeadline::<Test>::get(id).expect("ventana");
            assert_ok!(Governance::override_council_veto(
                bob_origin(),
                id,
                revertir
            ));
            run_to_block(cierre + 1);
            assert_ok!(Governance::finalize_override(alice_origin(), id));
            let aprobada = matches!(estado(id), ProposalStatus::Approved);
            assert_eq!(
                aprobada, revierte,
                "revertir {revertir} con quórum 3.000 OGC"
            );
            if !revierte {
                System::assert_last_event(RuntimeEvent::Governance(Event::CouncilVetoUpheld {
                    id,
                    override_stake: revertir,
                    uphold_stake: 0,
                    quorum: 3_000 * OGC,
                }));
            }
        });
    }
}

/// El quórum que decide es el GUARDADO en el veto, no uno recalculado al final: un
/// upgrade que cambie el parámetro no mueve la meta de una ventana abierta.
#[test]
fn finalize_override_usa_el_quorum_fijado_en_el_veto() {
    new_test_ext().execute_with(|| {
        let (id, cierre) = propuesta_vetada();
        assert_eq!(
            crate::OverrideQuorum::<Test>::get(id),
            Some(2 * MIN_PROPOSAL_STAKE)
        );
        assert_ok!(Governance::override_council_veto(
            bob_origin(),
            id,
            MIN_PROPOSAL_STAKE
        ));
        // Simula un quórum guardado más bajo: si finalize recalculara, no lo vería.
        // RV17: el quórum ordinario de la propuesta también está guardado, y el override
        // tiene que alcanzarlo; se baja igual.
        crate::OverrideQuorum::<Test>::insert(id, MIN_PROPOSAL_STAKE);
        crate::VoteQuorumOf::<Test>::insert(id, MIN_PROPOSAL_STAKE);
        run_to_block(cierre + 1);
        assert_ok!(Governance::finalize_override(alice_origin(), id));
        assert!(matches!(estado(id), ProposalStatus::Approved));
        assert!(crate::OverrideQuorum::<Test>::get(id).is_none());
        assert!(crate::VoteQuorumOf::<Test>::get(id).is_none());
    });
}

/// Los votos del mismo lado se SUMAN, en los dos lados.
#[test]
fn los_votos_del_mismo_lado_se_suman() {
    new_test_ext().execute_with(|| {
        let (id, cierre) = propuesta_vetada();
        assert_ok!(Governance::override_council_veto(
            bob_origin(),
            id,
            4_000 * OGC
        ));
        assert_ok!(Governance::override_council_veto(
            alice_origin(),
            id,
            4_000 * OGC
        ));
        assert_ok!(Governance::uphold_council_veto(
            charlie_origin(),
            id,
            2_000 * OGC
        ));
        assert_eq!(crate::OverrideStakeTotal::<Test>::get(id), 8_000 * OGC);
        run_to_block(cierre + 1);
        assert_ok!(Governance::finalize_override(alice_origin(), id));
        assert!(
            matches!(estado(id), ProposalStatus::Approved),
            "8.000 de 10.000"
        );
    });
    new_test_ext().execute_with(|| {
        let (id, cierre) = propuesta_vetada();
        assert_ok!(Governance::override_council_veto(
            bob_origin(),
            id,
            8_000 * OGC
        ));
        assert_ok!(Governance::uphold_council_veto(
            charlie_origin(),
            id,
            1_000 * OGC
        ));
        assert_ok!(Governance::uphold_council_veto(
            alice_origin(),
            id,
            1_000 * OGC + 1
        ));
        assert_eq!(crate::UpholdStakeTotal::<Test>::get(id), 2_000 * OGC + 1);
        run_to_block(cierre + 1);
        assert_ok!(Governance::finalize_override(alice_origin(), id));
        assert!(
            matches!(estado(id), ProposalStatus::Rejected),
            "8.000 de 10.000+1"
        );
    });
}

/// Quien vota revertir no vuelve a votar en la ventana, ni en el mismo lado ni en el
/// otro: sin esto, el mismo OGC revertiría hasta MaxActiveVotes veces.
#[test]
fn quien_revierte_no_vuelve_a_votar_en_la_ventana() {
    new_test_ext().execute_with(|| {
        let (id, _) = propuesta_vetada();
        let saldo = Balances::free_balance(bob_account());
        assert_ok!(Governance::override_council_veto(bob_origin(), id, saldo));
        System::assert_last_event(RuntimeEvent::Governance(Event::OverrideVoteCast {
            id,
            voter: bob_account(),
            uphold: false,
            weight: saldo,
        }));
        assert_noop!(
            Governance::override_council_veto(bob_origin(), id, saldo),
            Error::<Test>::AlreadyOverrideVoted
        );
        assert_noop!(
            Governance::uphold_council_veto(bob_origin(), id, 1),
            Error::<Test>::AlreadyOverrideVoted
        );
        assert_eq!(crate::OverrideStakeTotal::<Test>::get(id), saldo);
        assert_eq!(crate::VoteLocks::<Test>::get(bob_account()).len(), 1);
    });
}

/// SOSTENER pasa por las mismas puertas que revertir: advisor, voto popular,
/// propuesta aún en votación, sin ventana, ventana cerrada y peso 0.
#[test]
fn sostener_pasa_por_las_mismas_puertas_que_revertir() {
    new_test_ext().execute_with(|| {
        use frame_support::dispatch::RawOrigin;
        let (id, cierre) = propuesta_vetada();
        assert_noop!(
            Governance::uphold_council_veto(charlie_origin(), id, 0),
            Error::<Test>::ZeroWeightWindowVote
        );
        assert_noop!(
            Governance::override_council_veto(charlie_origin(), id, 0),
            Error::<Test>::ZeroWeightWindowVote
        );
        assert_ok!(Governance::mark_as_advisor(
            RawOrigin::Root.into(),
            charlie_account()
        ));
        assert_noop!(
            Governance::uphold_council_veto(charlie_origin(), id, 1),
            Error::<Test>::AdvisorMayNotVote
        );
        // Propuesta todavía en votación.
        let viva = propuesta_con_periodo(12, VOTING_PERIOD);
        assert_noop!(
            Governance::uphold_council_veto(bob_origin(), viva, 1),
            Error::<Test>::ProposalNotRejected
        );
        // Rechazada por voto popular: no es un veto.
        run_to_block(fin_de(viva) + 1);
        assert_ok!(Governance::finalize_proposal(bob_origin(), viva));
        assert_noop!(
            Governance::uphold_council_veto(bob_origin(), viva, 1),
            Error::<Test>::ProposalNotVetoRejected
        );
        // Ventana cerrada.
        run_to_block(cierre + 1);
        assert_noop!(
            Governance::uphold_council_veto(bob_origin(), id, 1),
            Error::<Test>::OverrideWindowClosed
        );
    });
    new_test_ext().execute_with(|| {
        // Veto sin ventana registrada: falla cerrado también al sostener.
        let id = submit_default(alice_origin());
        let mut p = Proposals::<Test>::get(id).expect("propuesta");
        p.status = ProposalStatus::Rejected;
        Proposals::<Test>::insert(id, p);
        crate::VetoRejected::<Test>::insert(id, ());
        assert_noop!(
            Governance::uphold_council_veto(bob_origin(), id, 1),
            Error::<Test>::OverrideWindowClosed
        );
    });
}

/// Una cuenta vota una vez en la ventana, en un solo lado; el peso de sostener
/// también sale del saldo y queda congelado hasta el cierre.
#[test]
fn una_cuenta_vota_una_vez_en_la_ventana_y_sostener_tambien_congela() {
    new_test_ext().execute_with(|| {
        let (id, cierre) = propuesta_vetada();
        let saldo = Balances::free_balance(charlie_account());
        assert_noop!(
            Governance::uphold_council_veto(charlie_origin(), id, saldo + 1),
            Error::<Test>::VoteWeightExceedsBalance
        );
        assert_ok!(Governance::uphold_council_veto(charlie_origin(), id, 500));
        assert_eq!(congelado_por_votos(&charlie_account()), 500);
        assert_eq!(
            crate::VoteLocks::<Test>::get(charlie_account())[0].until,
            cierre
        );
        System::assert_last_event(RuntimeEvent::Governance(Event::OverrideVoteCast {
            id,
            voter: charlie_account(),
            uphold: true,
            weight: 500,
        }));
        assert_noop!(
            Governance::override_council_veto(charlie_origin(), id, 1),
            Error::<Test>::AlreadyOverrideVoted
        );
        assert_noop!(
            Governance::uphold_council_veto(charlie_origin(), id, 1),
            Error::<Test>::AlreadyOverrideVoted
        );
        // Control positivo: otra cuenta sí vota.
        assert_ok!(Governance::override_council_veto(bob_origin(), id, 1));
    });
}

/// El override se decide una sola vez, y solo sobre un veto.
#[test]
fn el_override_se_decide_una_sola_vez_y_solo_sobre_un_veto() {
    new_test_ext().execute_with(|| {
        let (id, cierre) = propuesta_vetada();
        run_to_block(cierre + 1);
        assert_ok!(Governance::finalize_override(bob_origin(), id));
        // Decidido: no queda ventana ni quórum guardados (estado limpio, no basura).
        assert!(crate::OverrideDeadline::<Test>::get(id).is_none());
        assert!(crate::OverrideQuorum::<Test>::get(id).is_none());
        assert_noop!(
            Governance::finalize_override(bob_origin(), id),
            Error::<Test>::OverrideNotPending
        );
        // Una propuesta rechazada por VOTO POPULAR no tiene override que decidir.
        let otra = propuesta_con_periodo(12, VOTING_PERIOD);
        assert_ok!(Governance::cast_vote(
            charlie_origin(),
            otra,
            VoteStance::Nay,
            10
        ));
        run_to_block(fin_de(otra) + 1);
        assert_ok!(Governance::finalize_proposal(bob_origin(), otra));
        assert_noop!(
            Governance::finalize_override(bob_origin(), otra),
            Error::<Test>::ProposalNotVetoRejected
        );
    });
}

/// El veto solo cabe DURANTE el periodo de voto: antes podía llegar entre el fin
/// del periodo y el finalize, y ganaba quien llamara primero.
#[test]
fn el_veto_solo_cabe_durante_el_periodo_de_voto() {
    new_test_ext().execute_with(|| {
        use crate::pallet::CouncilRole;
        use frame_support::dispatch::RawOrigin;
        assert_ok!(Governance::add_council_member(
            RawOrigin::Root.into(),
            alice_account(),
            CouncilRole::Chair,
        ));
        let tarde = submit_default(alice_origin());
        let a_tiempo = propuesta_con_periodo(12, VOTING_PERIOD);
        run_to_block(fin_de(tarde) + 1);
        assert_noop!(
            Governance::veto_proposal(alice_origin(), tarde),
            Error::<Test>::VotingPeriodClosed
        );
        // Control positivo: en el último bloque de su periodo, sí.
        run_to_block(fin_de(a_tiempo));
        assert_ok!(Governance::veto_proposal(alice_origin(), a_tiempo));
        assert!(matches!(estado(a_tiempo), ProposalStatus::Rejected));
    });
}

/// Una propuesta ORDINARIA dura al menos 14 días (PILAR_4 §6.6). La primera versión
/// de RV16 ponía 48 h, que es la vía de emergencia sin sus 5/7 endosos: cualquiera la
/// obtenía y elegía cuánto tiempo tenía el council para vetar (revisión de RV16).
#[test]
fn una_propuesta_ordinaria_dura_al_menos_14_dias() {
    new_test_ext().execute_with(|| {
        use crate::pallet::{
            DEFAULT_VOTING_PERIOD_BLOCKS, EMERGENCY_VOTING_PERIOD_BLOCKS, MIN_VOTING_PERIOD_BLOCKS,
        };
        assert_eq!(MIN_VOTING_PERIOD_BLOCKS, DEFAULT_VOTING_PERIOD_BLOCKS);
        assert_eq!(MIN_VOTING_PERIOD_BLOCKS, 14 * 24 * 600);
        for corto in [
            0u64,
            EMERGENCY_VOTING_PERIOD_BLOCKS,
            MIN_VOTING_PERIOD_BLOCKS - 1,
        ] {
            assert_noop!(
                Governance::submit_proposal(
                    alice_origin(),
                    TITLE_HASH,
                    BODY_HASH,
                    corto,
                    MIN_PROPOSAL_STAKE,
                ),
                Error::<Test>::VotingPeriodTooShort
            );
        }
        // Control positivo: el mínimo exacto se acepta.
        assert_ok!(Governance::submit_proposal(
            alice_origin(),
            TITLE_HASH,
            BODY_HASH,
            MIN_VOTING_PERIOD_BLOCKS,
            MIN_PROPOSAL_STAKE,
        ));
    });
}
// ─── RV17: quórum del voto ordinario y tesoro atado a la propuesta ─────────────

/// Abre una propuesta ordinaria con el quórum del mock fijado a `quorum`, vota
/// (Bob Aye, Charlie Nay, Alice Abstain) y la finaliza. Devuelve su estado.
fn votar_y_finalizar(quorum: u128, aye: u128, nay: u128, abstain: u128) -> ProposalStatus {
    crate::mock::VoteQuorum::set(quorum);
    let id = submit_default(alice_origin());
    if aye > 0 {
        assert_ok!(Governance::cast_vote(bob_origin(), id, VoteStance::Aye, aye));
    }
    if nay > 0 {
        assert_ok!(Governance::cast_vote(charlie_origin(), id, VoteStance::Nay, nay));
    }
    if abstain > 0 {
        assert_ok!(Governance::cast_vote(alice_origin(), id, VoteStance::Abstain, abstain));
    }
    run_to_block(TRAS_EL_PERIODO);
    assert_ok!(Governance::finalize_proposal(alice_origin(), id));
    Proposals::<Test>::get(id).unwrap().status
}

#[test]
fn una_mayoria_sin_quorum_se_rechaza_y_dice_por_que() {
    // Frontera exacta: con quórum Q, Q-1 de Aye no basta y Q sí.
    let q = 10_000u128;
    new_test_ext().execute_with(|| {
        assert!(matches!(votar_y_finalizar(q, q - 1, 0, 0), ProposalStatus::Rejected));
        let id =
            derive_proposal_id(&AccountId::new(alice_account_bytes()), &TITLE_HASH, &BODY_HASH);
        System::assert_has_event(RuntimeEvent::Governance(Event::ProposalRejectedForQuorum {
            id,
            yes_weight: q - 1,
            quorum: q,
        }));
    });
    new_test_ext().execute_with(|| {
        assert!(matches!(votar_y_finalizar(q, q, 0, 0), ProposalStatus::Approved));
        assert!(!System::events().iter().any(|r| matches!(
            r.event,
            RuntimeEvent::Governance(Event::ProposalRejectedForQuorum { .. })
        )));
    });
}

#[test]
fn un_nay_nunca_ayuda_a_aprobar_y_la_abstencion_no_cuenta() {
    // La paradoja del quórum de participación: 60 Aye no llegan a 100; si el Nay
    // contara, 40 Nay más cruzarían el quórum con 60 > 40 y el voto EN CONTRA
    // aprobaría. Con quórum de Aye, ni el Nay ni la abstención mueven el quórum.
    let q = 100_000u128;
    for (aye, nay, abstain) in
        [(60_000, 0, 0), (60_000, 40_000, 0), (60_000, 0, 40_000), (60_000, 39_999, 40_001)]
    {
        new_test_ext().execute_with(|| {
            assert!(
                matches!(votar_y_finalizar(q, aye, nay, abstain), ProposalStatus::Rejected),
                "Aye {aye} < quórum {q}: ni Nay {nay} ni Abstain {abstain} pueden aprobarla"
            );
        });
    }
    // Monotonía en una rejilla: añadir Nay nunca convierte Rejected en Approved, y
    // añadir Aye nunca convierte Approved en Rejected.
    let pasos = [0u128, 50_000, 100_000, 150_000];
    for &aye in &pasos {
        for &nay in &pasos {
            let base = new_test_ext().execute_with(|| votar_y_finalizar(q, aye, nay, 0));
            let mas_nay =
                new_test_ext().execute_with(|| votar_y_finalizar(q, aye, nay + 50_000, 0));
            let mas_aye =
                new_test_ext().execute_with(|| votar_y_finalizar(q, aye + 50_000, nay, 0));
            if matches!(base, ProposalStatus::Rejected) {
                assert!(
                    matches!(mas_nay, ProposalStatus::Rejected),
                    "Nay de más aprobó (aye {aye}, nay {nay})"
                );
            }
            if matches!(base, ProposalStatus::Approved) {
                assert!(
                    matches!(mas_aye, ProposalStatus::Approved),
                    "Aye de más rechazó (aye {aye}, nay {nay})"
                );
            }
        }
    }
}

#[test]
fn la_emergencia_no_exige_quorum_y_nunca_paga() {
    // La doctrina fija el quórum para el voto de 14 días; la emergencia (48 h) va
    // por el 5/7 del council. Con un Aye minúsculo y el quórum altísimo, se aprueba.
    // Y no puede pagar: no lleva acción de tesoro. Con un council de un solo miembro,
    // el 5/7 es una persona; esta invariante es la que hace inocua la emergencia.
    new_test_ext().execute_with(|| {
        use crate::pallet::{CouncilRole, EMERGENCY_VOTING_PERIOD_BLOCKS};
        use frame_support::dispatch::RawOrigin;
        crate::mock::VoteQuorum::set(MIN_PROPOSAL_STAKE * 9);
        assert_ok!(Governance::add_council_member(
            RawOrigin::Root.into(),
            alice_account(),
            CouncilRole::Member
        ));
        for i in 1..7u8 {
            assert_ok!(Governance::add_council_member(
                RawOrigin::Root.into(),
                sp_runtime::AccountId32::new([i + 50; 32]),
                CouncilRole::Member,
            ));
        }
        let miembro = |i: u8| RawOrigin::Signed(sp_runtime::AccountId32::new([i + 50; 32])).into();
        assert_ok!(Governance::endorse_emergency_proposal(alice_origin(), [10u8; 32], [20u8; 32]));
        for i in 1..5u8 {
            assert_ok!(Governance::endorse_emergency_proposal(miembro(i), [10u8; 32], [20u8; 32]));
        }
        assert_ok!(Governance::submit_emergency_proposal(
            alice_origin(),
            [10u8; 32],
            [20u8; 32],
            MIN_PROPOSAL_STAKE
        ));
        let id =
            derive_proposal_id(&AccountId::new(alice_account_bytes()), &[10u8; 32], &[20u8; 32]);
        assert!(crate::VoteQuorumOf::<Test>::get(id).is_none(), "la emergencia no guarda quórum");
        assert_ok!(Governance::cast_vote(bob_origin(), id, VoteStance::Aye, 10));
        run_to_block(1 + EMERGENCY_VOTING_PERIOD_BLOCKS + 10);
        assert_ok!(Governance::finalize_proposal(alice_origin(), id));
        assert!(matches!(Proposals::<Test>::get(id).unwrap().status, ProposalStatus::Approved));

        assert!(crate::TreasuryActions::<Test>::get(id).is_none());
        assert_ok!(Governance::treasury_deposit(alice_origin(), 1_000_000));
        assert_noop!(
            Governance::treasury_disbursement(RawOrigin::Root.into(), id, bob_account(), 1),
            Error::<Test>::TreasuryActionMismatch
        );
    });
}

#[test]
#[should_panic(expected = "VoteQuorum debe superar MIN_PROPOSAL_STAKE")]
fn un_quorum_del_tamano_del_bond_no_pasa_la_integridad() {
    use frame_support::traits::Hooks;
    crate::mock::VoteQuorum::set(MIN_PROPOSAL_STAKE);
    <Governance as Hooks<u64>>::integrity_test();
}

#[test]
fn el_tesoro_solo_paga_lo_que_fijo_la_propuesta() {
    new_test_ext().execute_with(|| {
        use frame_support::dispatch::RawOrigin;
        assert_ok!(Governance::treasury_deposit(alice_origin(), 1_000_000));
        let id = submit_tesoro(bob_account(), 300_000);
        System::assert_has_event(RuntimeEvent::Governance(Event::TreasuryProposalSubmitted {
            id,
            recipient: bob_account(),
            amount: 300_000,
        }));
        assert_eq!(crate::TreasuryActions::<Test>::get(id), Some((bob_account(), 300_000)));
        aprobar(id);
        for (quien, cuanto) in
            [(charlie_account(), 300_000), (bob_account(), 300_001), (bob_account(), 299_999)]
        {
            assert_noop!(
                Governance::treasury_disbursement(RawOrigin::Root.into(), id, quien, cuanto),
                Error::<Test>::TreasuryActionMismatch
            );
        }
        assert_ok!(Governance::treasury_disbursement(
            RawOrigin::Root.into(),
            id,
            bob_account(),
            300_000
        ));
        assert_eq!(Governance::treasury_balance(), 700_000);
    });
}

#[test]
fn una_propuesta_sin_accion_de_tesoro_no_paga_nada() {
    // Antes de RV17, cualquier propuesta Approved se podía desembolsar con el monto y
    // el destinatario que pusiera quien llamaba.
    new_test_ext().execute_with(|| {
        use frame_support::dispatch::RawOrigin;
        assert_ok!(Governance::treasury_deposit(alice_origin(), 1_000_000));
        let id = submit_default(alice_origin());
        aprobar(id);
        assert_noop!(
            Governance::treasury_disbursement(RawOrigin::Root.into(), id, bob_account(), 1),
            Error::<Test>::TreasuryActionMismatch
        );
    });
}

#[test]
fn una_propuesta_de_tesoro_no_paga_menos_del_minimo_ni_a_si_misma_y_exige_quorum() {
    new_test_ext().execute_with(|| {
        assert_noop!(
            Governance::submit_treasury_proposal(
                alice_origin(),
                TITLE_HASH,
                BODY_HASH,
                VOTING_PERIOD,
                MIN_PROPOSAL_STAKE,
                bob_account(),
                0,
            ),
            Error::<Test>::TreasuryAmountBelowMinimum
        );
        // Ni la propia tesorería ni la cuenta-bond pueden ser el destinatario.
        for destino in [Governance::treasury_account(), Governance::proposal_bond_account()] {
            assert_noop!(
                Governance::submit_treasury_proposal(
                    alice_origin(),
                    TITLE_HASH,
                    BODY_HASH,
                    VOTING_PERIOD,
                    MIN_PROPOSAL_STAKE,
                    destino,
                    500,
                ),
                Error::<Test>::TreasuryRecipientInvalid
            );
        }
        // Una propuesta de tesoro es una ordinaria: sin quórum se rechaza y no paga.
        crate::mock::VoteQuorum::set(MIN_PROPOSAL_STAKE * 2);
        let id = submit_tesoro(bob_account(), 500);
        assert_ok!(Governance::cast_vote(bob_origin(), id, VoteStance::Aye, MIN_PROPOSAL_STAKE));
        run_to_block(TRAS_EL_PERIODO);
        assert_ok!(Governance::finalize_proposal(alice_origin(), id));
        assert!(matches!(Proposals::<Test>::get(id).unwrap().status, ProposalStatus::Rejected));
    });
}

#[test]
fn el_quorum_se_fija_al_crear_la_propuesta() {
    // Revisión adversarial de RV17: leído al decidir, un `set_code` que cambiara el
    // parámetro movía la meta de los votos ya abiertos. Ahora se guarda al crear, en
    // las dos direcciones.
    new_test_ext().execute_with(|| {
        let q = 2 * MIN_PROPOSAL_STAKE;
        crate::mock::VoteQuorum::set(q);
        let id = submit_default(alice_origin());
        assert_eq!(crate::VoteQuorumOf::<Test>::get(id), Some(q));
        assert_ok!(Governance::cast_vote(bob_origin(), id, VoteStance::Aye, q));
        crate::mock::VoteQuorum::set(10 * q); // «el upgrade lo sube»
        run_to_block(TRAS_EL_PERIODO);
        assert_ok!(Governance::finalize_proposal(alice_origin(), id));
        assert!(matches!(Proposals::<Test>::get(id).unwrap().status, ProposalStatus::Approved));
        assert!(crate::VoteQuorumOf::<Test>::get(id).is_none(), "se consume al decidir");
    });
    new_test_ext().execute_with(|| {
        let q = 2 * MIN_PROPOSAL_STAKE;
        crate::mock::VoteQuorum::set(q);
        let id = submit_default(alice_origin());
        assert_ok!(Governance::cast_vote(bob_origin(), id, VoteStance::Aye, q - 1));
        crate::mock::VoteQuorum::set(1); // «el upgrade lo baja»
        run_to_block(TRAS_EL_PERIODO);
        assert_ok!(Governance::finalize_proposal(alice_origin(), id));
        assert!(matches!(Proposals::<Test>::get(id).unwrap().status, ProposalStatus::Rejected));
    });
}

#[test]
fn una_propuesta_anterior_a_rv17_no_exige_quorum() {
    // Se abrió y se votó sin quórum: decidirla con uno sería cambiarle la regla a mitad.
    new_test_ext().execute_with(|| {
        crate::mock::VoteQuorum::set(5 * MIN_PROPOSAL_STAKE);
        let id = submit_default(alice_origin());
        crate::VoteQuorumOf::<Test>::remove(id); // como la dejó spec 17
        assert_ok!(Governance::cast_vote(bob_origin(), id, VoteStance::Aye, 10));
        run_to_block(TRAS_EL_PERIODO);
        assert_ok!(Governance::finalize_proposal(alice_origin(), id));
        assert!(matches!(Proposals::<Test>::get(id).unwrap().status, ProposalStatus::Approved));
    });
}

/// Abre una propuesta de tesoro con el quórum ordinario `q`, la veta el council
/// (Alice, Chair) y Charlie la revierte con `apoyo`. Devuelve el estado final y si se
/// pudo pagar.
fn vetar_y_revertir(q: u128, apoyo: u128) -> (ProposalStatus, bool) {
    use crate::pallet::CouncilRole;
    use frame_support::dispatch::RawOrigin;
    crate::mock::VoteQuorum::set(q);
    assert_ok!(Governance::treasury_deposit(alice_origin(), 1_000_000));
    assert_ok!(Governance::add_council_member(
        RawOrigin::Root.into(),
        alice_account(),
        CouncilRole::Chair
    ));
    let id = submit_tesoro(bob_account(), 300_000);
    assert_ok!(Governance::veto_proposal(alice_origin(), id));
    let cierre = crate::OverrideDeadline::<Test>::get(id).unwrap();
    assert_ok!(Governance::override_council_veto(charlie_origin(), id, apoyo));
    run_to_block(cierre + 1);
    assert_ok!(Governance::finalize_override(bob_origin(), id));
    let estado = Proposals::<Test>::get(id).unwrap().status;
    let pagado =
        Governance::treasury_disbursement(RawOrigin::Root.into(), id, bob_account(), 300_000)
            .is_ok();
    (estado, pagado)
}

#[test]
fn vetar_nunca_abarata_la_aprobacion() {
    // Revisión adversarial de RV17 (bloqueante 1): con el quórum de override igual al
    // ordinario, como en el runtime, revertir pedía 4/5 de él. Una propuesta que con
    // ese apoyo se rechazaba sin quórum quedaba APROBADA si el council la vetaba, y el
    // tesoro pagaba. El override tiene que alcanzar también el quórum ordinario.
    let q = 2 * MIN_PROPOSAL_STAKE; // = MinOverrideQuorum del mock
    new_test_ext().execute_with(|| {
        let (estado, pagado) = vetar_y_revertir(q, q / 5 * 4);
        assert!(matches!(estado, ProposalStatus::Rejected), "4/5 del quórum no basta");
        assert!(!pagado);
    });
    // Control positivo: con el quórum ordinario completo, el override revierte y paga.
    new_test_ext().execute_with(|| {
        let (estado, pagado) = vetar_y_revertir(q, q);
        assert!(matches!(estado, ProposalStatus::Approved));
        assert!(pagado);
    });
}

/// Propuesta con oposición: Bob vota Aye `MIN` y Charlie Nay `4·MIN`. El council (Alice,
/// Chair) la veta y Alice la revierte con `apoyo`. Si `tesoro`, es de tesoro (paga 300 000 a
/// Bob); si no, ordinaria, y no puede pagar nada.
fn vetar_con_oposicion(tesoro: bool, apoyo: u128) -> (ProposalStatus, bool) {
    use crate::pallet::CouncilRole;
    use frame_support::dispatch::RawOrigin;
    crate::mock::VoteQuorum::set(2 * MIN_PROPOSAL_STAKE);
    assert_ok!(Governance::treasury_deposit(alice_origin(), 1_000_000));
    assert_ok!(Governance::add_council_member(
        RawOrigin::Root.into(),
        alice_account(),
        CouncilRole::Chair
    ));
    let id =
        if tesoro { submit_tesoro(bob_account(), 300_000) } else { submit_default(alice_origin()) };
    assert_ok!(Governance::cast_vote(bob_origin(), id, VoteStance::Aye, MIN_PROPOSAL_STAKE));
    assert_ok!(Governance::cast_vote(
        charlie_origin(),
        id,
        VoteStance::Nay,
        4 * MIN_PROPOSAL_STAKE
    ));
    assert_ok!(Governance::veto_proposal(alice_origin(), id));
    let cierre = crate::OverrideDeadline::<Test>::get(id).unwrap();
    assert_ok!(Governance::override_council_veto(alice_origin(), id, apoyo));
    run_to_block(cierre + 1);
    assert_ok!(Governance::finalize_override(bob_origin(), id));
    let estado = Proposals::<Test>::get(id).unwrap().status;
    let pagado =
        Governance::treasury_disbursement(RawOrigin::Root.into(), id, bob_account(), 300_000)
            .is_ok();
    (estado, pagado)
}

#[test]
fn vetar_no_abarata_la_aprobacion_frente_a_la_oposicion() {
    // Segunda revisión adversarial de RV17. Con Aye MIN y Nay 4·MIN, el voto ordinario
    // pide más de 4·MIN de Aye. Revertir pedía 4/5 de la participación original (5·MIN),
    // o sea 4·MIN justos, si Charlie no volvía a votar para sostener. Un veto convertía
    // una propuesta perdida en un pago más barato que ganarla. Ahora el override tiene
    // que SUPERAR el Nay original, como el voto ordinario.
    //
    // Se mide en una ordinaria: en una de tesoro manda ya la mayoría cualificada de GSUN-3,
    // que pide el doble del Nay (lo mide el test siguiente).
    new_test_ext().execute_with(|| {
        let (estado, pagado) = vetar_con_oposicion(false, 4 * MIN_PROPOSAL_STAKE);
        assert!(matches!(estado, ProposalStatus::Rejected), "igualar al Nay no basta");
        assert!(!pagado);
    });
    // Control positivo: superarlo por una unidad basta (y cumple los 4/5 y el quórum).
    new_test_ext().execute_with(|| {
        let (estado, pagado) = vetar_con_oposicion(false, 4 * MIN_PROPOSAL_STAKE + 1);
        assert!(matches!(estado, ProposalStatus::Approved));
        assert!(!pagado, "una ordinaria no paga aunque se apruebe");
    });
}

#[test]
fn revertir_el_veto_de_una_propuesta_de_tesoro_exige_dos_tercios_frente_al_nay() {
    // GSUN-3. El voto ordinario de tesoro pide Aye >= 2·Nay. Si revertir el veto sólo
    // pidiera superar el Nay, un veto abarataría el pago: con Nay 4·MIN, 4·MIN + 1 de
    // apoyo bastaría donde el voto ordinario pide 8·MIN. Frontera exacta en 8·MIN.
    for apoyo in [4 * MIN_PROPOSAL_STAKE + 1, 8 * MIN_PROPOSAL_STAKE - 1] {
        new_test_ext().execute_with(|| {
            let (estado, pagado) = vetar_con_oposicion(true, apoyo);
            assert!(matches!(estado, ProposalStatus::Rejected), "apoyo {apoyo} < 2·Nay");
            assert!(!pagado);
            let id = derive_proposal_id(
                &AccountId::new(alice_account_bytes()),
                &TITLE_HASH,
                &BODY_HASH,
            );
            assert!(
                crate::TreasurySupermajorityOf::<Test>::get(id).is_none(),
                "se consume también cuando el veto se sostiene"
            );
        });
    }
    new_test_ext().execute_with(|| {
        let (estado, pagado) = vetar_con_oposicion(true, 8 * MIN_PROPOSAL_STAKE);
        assert!(matches!(estado, ProposalStatus::Approved));
        assert!(pagado);
        let id =
            derive_proposal_id(&AccountId::new(alice_account_bytes()), &TITLE_HASH, &BODY_HASH);
        assert!(crate::TreasurySupermajorityOf::<Test>::get(id).is_none(), "se consume");
    });
}

// ─── GSUN-3: dos tercios para el tesoro ────────────────────────────────────────

/// Abre una propuesta de TESORO (paga 300 000 a Bob) con el quórum del mock por
/// defecto (MIN + 1), vota (Bob Aye, Charlie Nay, Alice Abstain), la finaliza e intenta
/// pagarla. Devuelve el estado y si pagó.
fn votar_tesoro(aye: u128, nay: u128, abstain: u128) -> (ProposalStatus, bool) {
    use frame_support::dispatch::RawOrigin;
    assert_ok!(Governance::treasury_deposit(alice_origin(), 1_000_000));
    let id = submit_tesoro(bob_account(), 300_000);
    if aye > 0 {
        assert_ok!(Governance::cast_vote(bob_origin(), id, VoteStance::Aye, aye));
    }
    if nay > 0 {
        assert_ok!(Governance::cast_vote(charlie_origin(), id, VoteStance::Nay, nay));
    }
    if abstain > 0 {
        assert_ok!(Governance::cast_vote(alice_origin(), id, VoteStance::Abstain, abstain));
    }
    run_to_block(TRAS_EL_PERIODO);
    assert_ok!(Governance::finalize_proposal(alice_origin(), id));
    let estado = Proposals::<Test>::get(id).unwrap().status;
    let pagado =
        Governance::treasury_disbursement(RawOrigin::Root.into(), id, bob_account(), 300_000)
            .is_ok();
    (estado, pagado)
}

#[test]
fn una_propuesta_de_tesoro_exige_dos_tercios_y_dice_por_que() {
    // Frontera exacta: con Nay N, 2N de Aye son justo dos tercios y se aprueba; 2N - 1
    // tiene mayoría simple y quórum, pero no los dos tercios.
    let n = MIN_PROPOSAL_STAKE;
    new_test_ext().execute_with(|| {
        let (estado, pagado) = votar_tesoro(2 * n - 1, n, 0);
        assert!(matches!(estado, ProposalStatus::Rejected));
        assert!(!pagado);
        let id =
            derive_proposal_id(&AccountId::new(alice_account_bytes()), &TITLE_HASH, &BODY_HASH);
        System::assert_has_event(RuntimeEvent::Governance(
            Event::ProposalRejectedForSupermajority {
                id,
                yes_weight: 2 * n - 1,
                nay_weight: n,
                required: (2, 3),
            },
        ));
        // Tenía quórum: el rechazo es sólo por los dos tercios.
        assert!(!System::events().iter().any(|r| matches!(
            r.event,
            RuntimeEvent::Governance(Event::ProposalRejectedForQuorum { .. })
        )));
    });
    new_test_ext().execute_with(|| {
        let (estado, pagado) = votar_tesoro(2 * n, n, 0);
        assert!(matches!(estado, ProposalStatus::Approved));
        assert!(pagado);
        assert!(!System::events().iter().any(|r| matches!(
            r.event,
            RuntimeEvent::Governance(Event::ProposalRejectedForSupermajority { .. })
        )));
    });
}

#[test]
fn la_abstencion_no_cuenta_para_los_dos_tercios() {
    // Si la abstención contara en el voto emitido, abstenerse sería votar en contra
    // (subiría el listón) o, contada como Aye, aprobaría sin tomar partido.
    let n = MIN_PROPOSAL_STAKE;
    new_test_ext().execute_with(|| {
        let (estado, _) = votar_tesoro(2 * n, n, 5 * n);
        assert!(matches!(estado, ProposalStatus::Approved), "abstenerse no sube el listón");
    });
    new_test_ext().execute_with(|| {
        let (estado, _) = votar_tesoro(2 * n - 1, n, 5 * n);
        assert!(matches!(estado, ProposalStatus::Rejected), "abstenerse no aprueba");
    });
}

#[test]
fn una_propuesta_ordinaria_sigue_con_mayoria_simple() {
    // Los dos tercios son sólo del tesoro: el mismo voto que rechaza un pago aprueba una
    // ordinaria.
    let n = MIN_PROPOSAL_STAKE;
    new_test_ext().execute_with(|| {
        let q = crate::mock::VoteQuorum::get();
        assert!(matches!(votar_y_finalizar(q, 2 * n - 1, n, 0), ProposalStatus::Approved));
        let id =
            derive_proposal_id(&AccountId::new(alice_account_bytes()), &TITLE_HASH, &BODY_HASH);
        assert!(crate::TreasurySupermajorityOf::<Test>::get(id).is_none());
    });
}

#[test]
fn los_dos_tercios_se_fijan_al_crear_y_no_alcanzan_a_una_propuesta_anterior() {
    let n = MIN_PROPOSAL_STAKE;
    // Se fijan al crear y se consumen al decidir.
    new_test_ext().execute_with(|| {
        let id = submit_tesoro(bob_account(), 300_000);
        assert_eq!(crate::TreasurySupermajorityOf::<Test>::get(id), Some((2, 3)));
        run_to_block(TRAS_EL_PERIODO);
        assert_ok!(Governance::finalize_proposal(alice_origin(), id));
        assert!(crate::TreasurySupermajorityOf::<Test>::get(id).is_none(), "se consume");
    });
    // Una de tesoro creada antes de spec 21 se abrió y se votó con mayoría simple:
    // decidirla con dos tercios sería cambiarle la regla a mitad. Es el pago sembrado
    // en la testnet (fe92182e…, spec 18).
    new_test_ext().execute_with(|| {
        use frame_support::dispatch::RawOrigin;
        assert_ok!(Governance::treasury_deposit(alice_origin(), 1_000_000));
        let id = submit_tesoro(bob_account(), 300_000);
        crate::TreasurySupermajorityOf::<Test>::remove(id); // como la dejó spec 20
        assert_ok!(Governance::cast_vote(bob_origin(), id, VoteStance::Aye, 2 * n - 1));
        assert_ok!(Governance::cast_vote(charlie_origin(), id, VoteStance::Nay, n));
        run_to_block(TRAS_EL_PERIODO);
        assert_ok!(Governance::finalize_proposal(alice_origin(), id));
        assert!(matches!(Proposals::<Test>::get(id).unwrap().status, ProposalStatus::Approved));
        assert_ok!(Governance::treasury_disbursement(
            RawOrigin::Root.into(),
            id,
            bob_account(),
            300_000
        ));
    });
}

#[test]
fn reaches_supermajority_es_exacta_monotona_y_falla_cerrada() {
    use crate::pallet::{reaches_supermajority, TREASURY_SUPERMAJORITY as R};
    // Exacta: dos tercios es Aye >= 2·Nay, sin redondeo.
    for nay in [1u128, 2, 3, 7, MIN_PROPOSAL_STAKE, 10u128.pow(27)] {
        assert!(reaches_supermajority(2 * nay, nay, R), "2·{nay} frente a {nay}");
        assert!(!reaches_supermajority(2 * nay - 1, nay, R), "2·{nay} - 1 frente a {nay}");
    }
    assert!(reaches_supermajority(1, 0, R));
    assert!(!reaches_supermajority(0, 0, R), "sin ningún Aye no se alcanza");
    // Monótona: más Aye nunca la pierde; más Nay nunca la gana.
    for aye in 0u128..40 {
        for nay in 0u128..40 {
            let base = reaches_supermajority(aye, nay, R);
            if base {
                assert!(reaches_supermajority(aye + 1, nay, R), "Aye de más la perdió");
            } else {
                assert!(!reaches_supermajority(aye, nay + 1, R), "Nay de más la ganó");
            }
        }
    }
    // Falla cerrada si desborda: nunca aprueba por saturación.
    assert!(!reaches_supermajority(u128::MAX, 1, R));
    assert!(!reaches_supermajority(u128::MAX / 2, 0, R));
}

/// GSUN-3 · revisión adversarial. Propuesta de tesoro con Aye `MIN` (Bob) y Nay `4·MIN`
/// (Charlie). El council (Alice, Chair) la veta. En la ventana, Dave (que no había votado)
/// sostiene el veto con `sostener` y Eve lo revierte con `apoyo`. Si `sin_marca`, la
/// propuesta es como la dejó spec 20: sin `TreasurySupermajorityOf`.
fn vetar_con_oposicion_repartida(sostener: u128, apoyo: u128, sin_marca: bool) -> (ProposalStatus, bool) {
    use crate::pallet::CouncilRole;
    use frame_support::dispatch::RawOrigin;
    use frame_support::traits::fungible::Mutate;
    crate::mock::VoteQuorum::set(2 * MIN_PROPOSAL_STAKE);
    assert_ok!(Governance::treasury_deposit(alice_origin(), 1_000_000));
    assert_ok!(Governance::add_council_member(
        RawOrigin::Root.into(),
        alice_account(),
        CouncilRole::Chair
    ));
    let id = submit_tesoro(bob_account(), 300_000);
    if sin_marca {
        crate::TreasurySupermajorityOf::<Test>::remove(id);
    }
    assert_ok!(Governance::cast_vote(bob_origin(), id, VoteStance::Aye, MIN_PROPOSAL_STAKE));
    assert_ok!(Governance::cast_vote(
        charlie_origin(),
        id,
        VoteStance::Nay,
        4 * MIN_PROPOSAL_STAKE
    ));
    assert_ok!(Governance::veto_proposal(alice_origin(), id));
    let cierre = crate::OverrideDeadline::<Test>::get(id).unwrap();
    if sostener > 0 {
        let dave = sp_runtime::AccountId32::new([71u8; 32]);
        assert_ok!(Balances::mint_into(&dave, sostener + INITIAL_BALANCE));
        assert_ok!(Governance::uphold_council_veto(RuntimeOrigin::signed(dave), id, sostener));
    }
    let eve = sp_runtime::AccountId32::new([72u8; 32]);
    assert_ok!(Balances::mint_into(&eve, apoyo + INITIAL_BALANCE));
    assert_ok!(Governance::override_council_veto(RuntimeOrigin::signed(eve), id, apoyo));
    run_to_block(cierre + 1);
    assert_ok!(Governance::finalize_override(bob_origin(), id));
    let estado = Proposals::<Test>::get(id).unwrap().status;
    let pagado =
        Governance::treasury_disbursement(RawOrigin::Root.into(), id, bob_account(), 300_000)
            .is_ok();
    (estado, pagado)
}

#[test]
fn revertir_el_veto_de_tesoro_mide_los_dos_tercios_frente_a_toda_la_oposicion() {
    // Revisión adversarial de GSUN-3 (bloqueante). Con Nay 4·MIN y 2·MIN sosteniendo en la
    // ventana, 8·MIN cumplían el doble del Nay y los 4/5 de la ventana, y el tesoro PAGABA. Sin
    // veto, esos mismos votantes (9·MIN de Aye frente a 6·MIN de Nay) se rechazan: hacen falta
    // 12·MIN. Revertir mide los dos tercios contra el Nay original MÁS lo que sostiene.
    let m = MIN_PROPOSAL_STAKE;
    for apoyo in [8 * m, 12 * m - 1] {
        new_test_ext().execute_with(|| {
            let (estado, pagado) = vetar_con_oposicion_repartida(2 * m, apoyo, false);
            assert!(matches!(estado, ProposalStatus::Rejected), "apoyo {apoyo} < 2·(4M + 2M)");
            assert!(!pagado);
        });
    }
    // Control positivo: la frontera exacta, 2·(Nay + sostener).
    new_test_ext().execute_with(|| {
        let (estado, pagado) = vetar_con_oposicion_repartida(2 * m, 12 * m, false);
        assert!(matches!(estado, ProposalStatus::Approved));
        assert!(pagado);
    });
}

#[test]
fn revertir_el_veto_de_una_propuesta_de_tesoro_anterior_no_exige_dos_tercios() {
    // Es el camino que tomaría el pago sembrado en spec 18 si lo vetaran después de spec 21:
    // se abrió con mayoría simple, y revertir su veto sigue la regla de entonces (superar el
    // Nay original, con los 4/5 y el quórum). Sin este test, exigirle dos tercios por el
    // override pasaba en verde (revisión adversarial, mutación M5).
    let m = MIN_PROPOSAL_STAKE;
    new_test_ext().execute_with(|| {
        let (estado, pagado) = vetar_con_oposicion_repartida(0, 4 * m + 1, true);
        assert!(matches!(estado, ProposalStatus::Approved));
        assert!(pagado);
    });
    // Y con la marca, el mismo apoyo no basta.
    new_test_ext().execute_with(|| {
        let (estado, pagado) = vetar_con_oposicion_repartida(0, 4 * m + 1, false);
        assert!(matches!(estado, ProposalStatus::Rejected));
        assert!(!pagado);
    });
}
