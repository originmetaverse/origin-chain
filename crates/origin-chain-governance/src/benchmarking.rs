//! # Benchmarks para `pallet-origin-governance` (FRAME v2)
//!
//! Fuente de verdad de la forma del weight de los 13 extrinsics. Verificado por
//! `impl_benchmark_test_suite!` en el mock (`cargo test -p origin-chain-governance
//! --features runtime-benchmarks`). Números canónicos gated por HW/omni-bencher
//! (ver `weights.rs` §Estado).
//!
//! Los preconditions (proposal en un estado, membresía de council, endosos) se
//! siembran por storage directo en el setup — patrón estándar de benchmarking.
//! Los thresholds con council_size=1 son 1 (veto y emergency), así que un solo
//! miembro/endoso alcanza el umbral.

#![cfg(feature = "runtime-benchmarks")]

use super::*;
use frame_benchmarking::v2::*;
use frame_support::traits::fungible::{Inspect, Mutate};
use frame_support::traits::Get;
use frame_system::RawOrigin;
use origin_chain_types::AccountId;

/// Fondea `who` con holgura para bonds + treasury deposits.
fn fund<T: Config>(who: &T::AccountId) {
    let _ = T::Currency::mint_into(who, MIN_PROPOSAL_STAKE.saturating_mul(100));
}

/// Siembra una `Proposal` en el estado/end_block dados (bypass del extrinsic).
fn seed_proposal<T: Config>(id: ProposalId, status: ProposalStatus, end_block: u64) {
    let proposal = Proposal {
        id,
        proposer: AccountId::new([9u8; 32]),
        title_hash: [1u8; 32],
        body_hash: [2u8; 32],
        stake: MIN_PROPOSAL_STAKE,
        start_block: 0,
        end_block,
        status,
        yes_weight: 0,
        nay_weight: 0,
        abstain_weight: 0,
    };
    Proposals::<T>::insert(id, proposal);
}

/// Añade `who` al council (size=1) por storage directo.
fn seed_council<T: Config>(who: &T::AccountId) {
    let member = CouncilMember {
        account: AccountId::new([0u8; 32]),
        joined_at_block: 0,
        role: CouncilRole::Member,
    };
    Council::<T>::insert(who, member);
    CouncilSize::<T>::put(1u32);
}

/// RV15: siembra `n` votos vivos respaldados por `who` (propuestas distintas del
/// id de los benchmarks), con `until` dado. Es el peor caso de PoV: la lista de
/// respaldo se lee y se reescribe entera.
fn seed_backing<T: Config>(who: &T::AccountId, n: u32, until: u64) {
    for i in 0..n {
        Pallet::<T>::back_vote_with_funds(
            who,
            ProposalId([100u8.wrapping_add(i as u8); 32]),
            BackingKind::Vote,
            1_000u128.saturating_add(i as u128),
            until,
        )
        .expect("respaldo sembrado");
    }
}

/// Bond real de la propuesta `id`, con fondos en la cuenta-bond: la rama cara
/// del veto y del finalize es la que lo devuelve.
fn seed_bond<T: Config>(id: ProposalId) -> T::AccountId {
    let proposer: T::AccountId = account("proposer", 0, 0);
    let _ = T::Currency::mint_into(
        &Pallet::<T>::proposal_bond_account(),
        MIN_PROPOSAL_STAKE.saturating_mul(2),
    );
    ProposalBond::<T>::insert(id, (proposer.clone(), MIN_PROPOSAL_STAKE));
    proposer
}

const EM_TITLE: [u8; 32] = [3u8; 32];
const EM_BODY: [u8; 32] = [4u8; 32];

#[benchmarks]
mod benchmarks {
    use super::*;

    #[benchmark]
    fn submit_proposal() {
        let caller: T::AccountId = whitelisted_caller();
        fund::<T>(&caller);

        #[extrinsic_call]
        submit_proposal(
            RawOrigin::Signed(caller),
            [1u8; 32],
            [2u8; 32],
            MIN_VOTING_PERIOD_BLOCKS,
            MIN_PROPOSAL_STAKE,
        );

        assert_eq!(Proposals::<T>::iter().count(), 1);
    }

    #[benchmark]
    fn submit_treasury_proposal() {
        let caller: T::AccountId = whitelisted_caller();
        fund::<T>(&caller);
        let recipient: T::AccountId = account("recipient", 0, 0);

        #[extrinsic_call]
        submit_treasury_proposal(
            RawOrigin::Signed(caller),
            [1u8; 32],
            [2u8; 32],
            MIN_VOTING_PERIOD_BLOCKS,
            MIN_PROPOSAL_STAKE,
            recipient,
            MIN_PROPOSAL_STAKE,
        );

        assert_eq!(TreasuryActions::<T>::iter().count(), 1);
        assert_eq!(TreasurySupermajorityOf::<T>::iter().count(), 1);
    }

    #[benchmark]
    fn cast_vote() {
        let caller: T::AccountId = whitelisted_caller();
        // RV15: el peso sale del saldo. Peor caso: la cuenta ya respalda
        // MaxActiveVotes - 1 votos vivos (lista y freeze que leer y reescribir).
        fund::<T>(&caller);
        seed_backing::<T>(
            &caller,
            T::MaxActiveVotes::get().saturating_sub(1),
            1_000_000u64,
        );
        let id = ProposalId([7u8; 32]);
        seed_proposal::<T>(id, ProposalStatus::Voting, 1_000_000u64);

        #[extrinsic_call]
        cast_vote(RawOrigin::Signed(caller.clone()), id, VoteStance::Aye, 100u128);

        assert!(Votes::<T>::contains_key(id, &caller));
    }

    #[benchmark]
    fn finalize_proposal() {
        let caller: T::AccountId = whitelisted_caller();
        let id = ProposalId([7u8; 32]);
        // RV17 + GSUN-3: propuesta de TESORO con mayoría simple, pero sin quórum y
        // sin los dos tercios (3 Aye, 2 Nay, quórum 4). Es la rama más cara: consume el
        // quórum y la mayoría cualificada, rechaza, devuelve el bond y emite TRES
        // eventos (ProposalFinalized, ProposalRejectedForQuorum y
        // ProposalRejectedForSupermajority).
        seed_proposal::<T>(id, ProposalStatus::Voting, MIN_VOTING_PERIOD_BLOCKS);
        Proposals::<T>::mutate(id, |p| {
            if let Some(p) = p {
                p.yes_weight = 3;
                p.nay_weight = 2;
            }
        });
        VoteQuorumOf::<T>::insert(id, 4u128);
        TreasurySupermajorityOf::<T>::insert(id, TREASURY_SUPERMAJORITY);
        // Rama cara: devuelve el bond (transfer real desde la cuenta-bond).
        let proposer = seed_bond::<T>(id);
        // current_block debe ser > end_block → avanza más allá del periodo.
        frame_system::Pallet::<T>::set_block_number(
            ((MIN_VOTING_PERIOD_BLOCKS + 2) as u32).into(),
        );

        #[extrinsic_call]
        finalize_proposal(RawOrigin::Signed(caller), id);

        // Que de verdad midió la rama del quórum (la revisión de RV17 vio que con
        // `!Voting` el benchmark seguía verde sin ella).
        assert!(matches!(Proposals::<T>::get(id).unwrap().status, ProposalStatus::Rejected));
        frame_system::Pallet::<T>::assert_has_event(
            <T as Config>::RuntimeEvent::from(Event::<T>::ProposalRejectedForQuorum {
                id,
                yes_weight: 3,
                quorum: 4,
            })
            .into(),
        );
        frame_system::Pallet::<T>::assert_last_event(
            <T as Config>::RuntimeEvent::from(Event::<T>::ProposalRejectedForSupermajority {
                id,
                yes_weight: 3,
                nay_weight: 2,
                required: TREASURY_SUPERMAJORITY,
            })
            .into(),
        );
        assert!(!VoteQuorumOf::<T>::contains_key(id));
        assert!(!TreasurySupermajorityOf::<T>::contains_key(id));
        assert!(!ProposalBond::<T>::contains_key(id));
        assert_eq!(T::Currency::balance(&proposer), MIN_PROPOSAL_STAKE);
    }

    #[benchmark]
    fn add_council_member() {
        let acct: T::AccountId = account("member", 0, 0);

        #[extrinsic_call]
        add_council_member(RawOrigin::Root, acct.clone(), CouncilRole::Member);

        assert!(Council::<T>::contains_key(&acct));
    }

    #[benchmark]
    fn remove_council_member() {
        let acct: T::AccountId = account("member", 0, 0);
        seed_council::<T>(&acct);

        #[extrinsic_call]
        remove_council_member(RawOrigin::Root, acct.clone());

        assert!(!Council::<T>::contains_key(&acct));
    }

    #[benchmark]
    fn veto_proposal() {
        // Rama cara: council LLENO (7), 4 vetos vivos previos, y el del caller es el
        // 5.º que alcanza el umbral 2/3 → recorre todos los vetos, flipa a Rejected,
        // abre la ventana de override (RV15) y devuelve el bond.
        let caller: T::AccountId = whitelisted_caller();
        let id = ProposalId([7u8; 32]);
        seed_proposal::<T>(id, ProposalStatus::Voting, 1_000_000u64);
        let proposer = seed_bond::<T>(id);
        let mut miembros: alloc::vec::Vec<T::AccountId> = (0..MAX_COUNCIL_SIZE - 1)
            .map(|i| account("council", i, 0))
            .collect();
        miembros.push(caller.clone());
        for m in &miembros {
            Council::<T>::insert(
                m,
                CouncilMember {
                    account: AccountId::new([0u8; 32]),
                    joined_at_block: 0,
                    role: CouncilRole::Member,
                },
            );
        }
        CouncilSize::<T>::put(MAX_COUNCIL_SIZE);
        let previos = council_veto_threshold(MAX_COUNCIL_SIZE) - 1;
        for m in miembros.iter().take(previos as usize) {
            VetoVotes::<T>::insert(id, m, ());
        }

        #[extrinsic_call]
        veto_proposal(RawOrigin::Signed(caller.clone()), id);

        assert!(VetoVotes::<T>::contains_key(id, &caller));
        assert!(matches!(
            Proposals::<T>::get(id).unwrap().status,
            ProposalStatus::Rejected
        ));
        assert!(OverrideDeadline::<T>::contains_key(id));
        assert_eq!(T::Currency::balance(&proposer), MIN_PROPOSAL_STAKE);
    }

    #[benchmark]
    fn mark_as_advisor() {
        let acct: T::AccountId = account("advisor", 0, 0);

        #[extrinsic_call]
        mark_as_advisor(RawOrigin::Root, acct.clone());

        assert!(AdvisorFlags::<T>::contains_key(&acct));
    }

    #[benchmark]
    fn unmark_as_advisor() {
        let acct: T::AccountId = account("advisor", 0, 0);
        AdvisorFlags::<T>::insert(&acct, ());

        #[extrinsic_call]
        unmark_as_advisor(RawOrigin::Root, acct.clone());

        assert!(!AdvisorFlags::<T>::contains_key(&acct));
    }

    #[benchmark]
    fn override_council_veto() {
        let caller: T::AccountId = whitelisted_caller();
        let id = ProposalId([7u8; 32]);
        seed_proposal::<T>(id, ProposalStatus::Rejected, 0u64);
        VetoRejected::<T>::insert(id, ());
        // RV15: ventana abierta, peso respaldado por saldo y la lista de respaldo casi
        // llena (peor caso). RV16: el voto ya no decide nada; eso es finalize_override.
        OverrideDeadline::<T>::insert(id, 1_000_000u64);
        fund::<T>(&caller);
        seed_backing::<T>(
            &caller,
            T::MaxActiveVotes::get().saturating_sub(1),
            1_000_000u64,
        );

        #[extrinsic_call]
        override_council_veto(RawOrigin::Signed(caller.clone()), id, MIN_PROPOSAL_STAKE);

        assert!(OverrideVotes::<T>::contains_key(id, &caller));
    }

    #[benchmark]
    fn submit_emergency_proposal() {
        let caller: T::AccountId = whitelisted_caller();
        fund::<T>(&caller);
        seed_council::<T>(&caller);
        // council_size=1 ⇒ emergency threshold=1; un endoso VIVO del caller basta.
        let content_id = crate::emergency_content_id(&EM_TITLE, &EM_BODY);
        EmergencyEndorsements::<T>::insert(content_id, &caller, ());

        #[extrinsic_call]
        submit_emergency_proposal(RawOrigin::Signed(caller), EM_TITLE, EM_BODY, MIN_PROPOSAL_STAKE);

        assert!(Proposals::<T>::iter().count() >= 1);
    }

    #[benchmark]
    fn treasury_disbursement() {
        let id = ProposalId([7u8; 32]);
        seed_proposal::<T>(id, ProposalStatus::Approved, 0u64);
        let recipient: T::AccountId = account("recipient", 0, 0);
        // Fondea la tesorería para que el transfer real tenga de dónde salir.
        let _ = T::Currency::mint_into(
            &Pallet::<T>::treasury_account(),
            MIN_PROPOSAL_STAKE.saturating_mul(10),
        );

        // RV17: la acción fijada al crear la propuesta, que el desembolso tiene que igualar.
        TreasuryActions::<T>::insert(id, (recipient.clone(), MIN_PROPOSAL_STAKE));

        #[extrinsic_call]
        treasury_disbursement(RawOrigin::Root, id, recipient, MIN_PROPOSAL_STAKE);

        assert!(Disbursed::<T>::contains_key(id));
    }

    #[benchmark]
    fn treasury_deposit() {
        let caller: T::AccountId = whitelisted_caller();
        fund::<T>(&caller);

        #[extrinsic_call]
        treasury_deposit(RawOrigin::Signed(caller), MIN_PROPOSAL_STAKE);

        assert!(T::Currency::balance(&Pallet::<T>::treasury_account()) >= MIN_PROPOSAL_STAKE);
    }

    #[benchmark]
    fn endorse_emergency_proposal() {
        let caller: T::AccountId = whitelisted_caller();
        seed_council::<T>(&caller);

        #[extrinsic_call]
        endorse_emergency_proposal(RawOrigin::Signed(caller.clone()), EM_TITLE, EM_BODY);

        let content_id = crate::emergency_content_id(&EM_TITLE, &EM_BODY);
        assert!(EmergencyEndorsements::<T>::contains_key(content_id, &caller));
    }

    #[benchmark]
    fn unlock_vote_funds() {
        // Peor caso: lista de respaldo LLENA, la mitad vencida (until = 1) y la otra
        // mitad viva → se poda, se recalcula el máximo y se reescribe la lista.
        let caller: T::AccountId = whitelisted_caller();
        let votante: T::AccountId = account("votante", 0, 0);
        fund::<T>(&votante);
        let max = T::MaxActiveVotes::get();
        let vencidos = max / 2;
        seed_backing::<T>(&votante, vencidos, 1u64);
        for i in vencidos..max {
            Pallet::<T>::back_vote_with_funds(
                &votante,
                ProposalId([100u8.wrapping_add(i as u8); 32]),
                BackingKind::Vote,
                500u128,
                1_000_000u64,
            )
            .expect("respaldo vivo");
        }
        frame_system::Pallet::<T>::set_block_number(2u32.into());

        #[extrinsic_call]
        unlock_vote_funds(RawOrigin::Signed(caller), votante.clone());

        assert_eq!(VoteLocks::<T>::get(&votante).len() as u32, max - vencidos);
    }

    #[benchmark]
    fn uphold_council_veto() {
        // Mismo peor caso que override_council_veto, por el otro lado.
        let caller: T::AccountId = whitelisted_caller();
        let id = ProposalId([7u8; 32]);
        seed_proposal::<T>(id, ProposalStatus::Rejected, 0u64);
        VetoRejected::<T>::insert(id, ());
        OverrideDeadline::<T>::insert(id, 1_000_000u64);
        fund::<T>(&caller);
        seed_backing::<T>(
            &caller,
            T::MaxActiveVotes::get().saturating_sub(1),
            1_000_000u64,
        );

        #[extrinsic_call]
        uphold_council_veto(RawOrigin::Signed(caller.clone()), id, MIN_PROPOSAL_STAKE);

        assert!(UpholdVotes::<T>::contains_key(id, &caller));
    }

    #[benchmark]
    fn finalize_override() {
        // Rama cara: el override REVIERTE el veto (escribe la propuesta y el evento).
        let caller: T::AccountId = whitelisted_caller();
        let id = ProposalId([7u8; 32]);
        seed_proposal::<T>(id, ProposalStatus::Rejected, 0u64);
        VetoRejected::<T>::insert(id, ());
        OverrideDeadline::<T>::insert(id, 1u64);
        OverrideQuorum::<T>::insert(id, T::MinOverrideQuorum::get());
        // RV17: el override también lee (y consume) el quórum ordinario guardado.
        VoteQuorumOf::<T>::insert(id, T::VoteQuorum::get());
        // GSUN-3: y, si es de tesoro, su mayoría cualificada (sin Nay, se alcanza).
        TreasurySupermajorityOf::<T>::insert(id, TREASURY_SUPERMAJORITY);
        OverrideStakeTotal::<T>::insert(
            id,
            T::MinOverrideQuorum::get().max(T::VoteQuorum::get()).max(1),
        );
        frame_system::Pallet::<T>::set_block_number(2u32.into());

        #[extrinsic_call]
        finalize_override(RawOrigin::Signed(caller), id);

        assert!(matches!(
            Proposals::<T>::get(id).unwrap().status,
            ProposalStatus::Approved
        ));
        assert!(!OverrideDeadline::<T>::contains_key(id));
        assert!(!VoteQuorumOf::<T>::contains_key(id));
        assert!(!TreasurySupermajorityOf::<T>::contains_key(id));
    }

    impl_benchmark_test_suite!(Pallet, crate::mock::new_test_ext(), crate::mock::Test);
}
