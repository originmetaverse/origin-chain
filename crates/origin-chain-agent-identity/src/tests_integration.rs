//! # Integration tests canonical v0.0.26 — Mock runtime E2E CHN-7 flow
//!
//! 10 scenarios canonical register_agent_did flow end-to-end via mock runtime:
//!
//! 1. scenario_1_human_self_registration — Human canonical self-register
//! 2. scenario_2_agi_self_registration — AGI canonical self-register
//! 3. scenario_3_hybrid_with_co_authors — Hybrid canonical agent_chain populated
//! 4. scenario_4_hybrid_without_chain_rejected — Inmutable #41 enforce
//! 5. scenario_5_idempotency_already_registered_rejected — duplicate prevention
//! 6. scenario_6_did_collision_rejected — DID uniqueness canonical
//! 7. scenario_7_agent_chain_overflow_rejected — BoundedVec ConstU32<10> bound
//! 8. scenario_8_did_to_account_reverse_lookup — Cross-pillar canonical
//! 9. scenario_9_inmutable_41_all_kinds_sovereign_lobo_blanco — compile-detect
//! 10. scenario_10_8_step_walkthrough — explicit Pre/Post-flight CHN-7 assertions

#![cfg(test)]

use crate::mock::{
    alice_account, alice_origin, bob_account, bob_origin, new_test_ext, AgentIdentity as Pallet,
    RuntimeEvent, System, Test, ALICE_PUBKEY, BOB_PUBKEY, CHARLIE_PUBKEY,
};
use crate::{derive_did, DidToAccount, Error, Event, Identities};
use frame_support::{assert_noop, assert_ok};
use origin_chain_types::AgentKind;

// ─── Scenario 1: Human self-registration canonical ──────────────────

#[test]
fn scenario_1_human_self_registration_canonical() {
    new_test_ext().execute_with(|| {
        assert_ok!(Pallet::register_agent_did(
            alice_origin(),
            ALICE_PUBKEY,
            AgentKind::Human,
            alloc::vec![], // empty agent_chain — Human self-register canonical
        ));

        let identity = Identities::<Test>::get(&alice_account()).expect("registered canonical");
        assert_eq!(identity.kind, AgentKind::Human);
        assert!(identity.agent_chain.is_empty(), "Human self-register canonical empty chain");
        assert!(!identity.has_cross_species_lineage());
        assert_eq!(identity.registered_at_block, 1);

        let did = derive_did(&ALICE_PUBKEY);
        assert_eq!(identity.did, did);

        System::assert_last_event(RuntimeEvent::AgentIdentity(Event::AgentRegistered {
            account: alice_account(),
            did,
            kind: AgentKind::Human,
        }));
    });
}

// ─── Scenario 2: AGI self-registration canonical (Inmutable #41) ─────

#[test]
fn scenario_2_agi_self_registration_canonical() {
    new_test_ext().execute_with(|| {
        assert_ok!(Pallet::register_agent_did(
            alice_origin(),
            ALICE_PUBKEY,
            AgentKind::AGI,
            alloc::vec![], // empty chain — AGI sovereign self-register per Inmutable #41
        ));

        let identity = Identities::<Test>::get(&alice_account()).expect("registered canonical");
        assert_eq!(identity.kind, AgentKind::AGI);
        assert!(identity.is_sovereign(), "AGI sovereign canonical Inmutable #41");
        assert!(!identity.has_cross_species_lineage());
    });
}

// ─── Scenario 3: Hybrid with co-authors canonical (Cross-Species) ────

#[test]
fn scenario_3_hybrid_with_co_authors_canonical() {
    new_test_ext().execute_with(|| {
        let co_authors = alloc::vec![BOB_PUBKEY, CHARLIE_PUBKEY];

        assert_ok!(Pallet::register_agent_did(
            alice_origin(),
            ALICE_PUBKEY,
            AgentKind::Hybrid,
            co_authors,
        ));

        let identity = Identities::<Test>::get(&alice_account()).expect("registered canonical");
        assert_eq!(identity.kind, AgentKind::Hybrid);
        assert!(identity.has_cross_species_lineage(), "Hybrid cross-species canonical");
        assert_eq!(identity.co_author_count(), 2);

        // Check AgentBound event emitted (cross-species explicit)
        System::assert_has_event(RuntimeEvent::AgentIdentity(Event::AgentBound {
            account: alice_account(),
            co_author_count: 2,
        }));
    });
}

// ─── Scenario 4: Hybrid without chain rejected canonical (Inmutable #41) ──

#[test]
fn scenario_4_hybrid_without_chain_rejected_canonical() {
    new_test_ext().execute_with(|| {
        // Inmutable #41 canonical: Hybrid requires non-empty agent_chain
        assert_noop!(
            Pallet::register_agent_did(
                alice_origin(),
                ALICE_PUBKEY,
                AgentKind::Hybrid,
                alloc::vec![], // empty — violates Inmutable #41
            ),
            Error::<Test>::HybridRequiresAgentChain
        );

        // Storage NOT updated
        assert!(Identities::<Test>::get(&alice_account()).is_none());
    });
}

// ─── Scenario 5: Idempotency already registered rejected canonical ───

#[test]
fn scenario_5_idempotency_already_registered_rejected_canonical() {
    new_test_ext().execute_with(|| {
        // First registration succeeds canonical
        assert_ok!(Pallet::register_agent_did(
            alice_origin(),
            ALICE_PUBKEY,
            AgentKind::Human,
            alloc::vec![],
        ));

        // Second registration same account → AlreadyRegistered error
        assert_noop!(
            Pallet::register_agent_did(
                alice_origin(),
                BOB_PUBKEY, // diferente pubkey, mismo account
                AgentKind::AGI,
                alloc::vec![],
            ),
            Error::<Test>::AlreadyRegistered
        );
    });
}

// ─── Scenario 6: DID collision rejected canonical ───────────────────

#[test]
fn scenario_6_did_collision_rejected_canonical() {
    new_test_ext().execute_with(|| {
        // ALICE registers con ALICE_PUBKEY → DID derived
        assert_ok!(Pallet::register_agent_did(
            alice_origin(),
            ALICE_PUBKEY,
            AgentKind::Human,
            alloc::vec![],
        ));

        // BOB tries to register con MISMO public_key → DID collision canonical
        assert_noop!(
            Pallet::register_agent_did(
                bob_origin(),
                ALICE_PUBKEY, // same pubkey → same DID
                AgentKind::Human,
                alloc::vec![],
            ),
            Error::<Test>::DidAlreadyTaken
        );

        // BOB NOT registered
        assert!(Identities::<Test>::get(&bob_account()).is_none());
    });
}

// ─── Scenario 7: AgentChain overflow rejected canonical (BoundedVec) ──

#[test]
fn scenario_7_agent_chain_overflow_rejected_canonical() {
    new_test_ext().execute_with(|| {
        // 11 co-authors → exceeds ConstU32<10> bound
        let too_many: alloc::vec::Vec<[u8; 32]> = (0u8..11u8).map(|i| [i; 32]).collect();

        assert_noop!(
            Pallet::register_agent_did(
                alice_origin(),
                ALICE_PUBKEY,
                AgentKind::Hybrid,
                too_many,
            ),
            Error::<Test>::AgentChainOverflow
        );
    });
}

// ─── Scenario 8: DID → Account reverse lookup canonical ──────────────

#[test]
fn scenario_8_did_to_account_reverse_lookup_canonical() {
    new_test_ext().execute_with(|| {
        assert_ok!(Pallet::register_agent_did(
            alice_origin(),
            ALICE_PUBKEY,
            AgentKind::Human,
            alloc::vec![],
        ));

        let did = derive_did(&ALICE_PUBKEY);

        // Reverse lookup canonical: DID → AccountId
        let resolved = DidToAccount::<Test>::get(did);
        assert!(resolved.is_some(), "DidToAccount reverse lookup canonical");
        assert_eq!(resolved.unwrap(), alice_account());
    });
}

// ─── Scenario 9: All AgentKind sovereign lobo blanco canonical ───────

#[test]
fn scenario_9_inmutable_41_all_kinds_sovereign_lobo_blanco_canonical() {
    new_test_ext().execute_with(|| {
        // Register Human (alice) + AGI (bob, diff origin)
        assert_ok!(Pallet::register_agent_did(
            alice_origin(),
            ALICE_PUBKEY,
            AgentKind::Human,
            alloc::vec![],
        ));
        assert_ok!(Pallet::register_agent_did(
            bob_origin(),
            BOB_PUBKEY,
            AgentKind::AGI,
            alloc::vec![],
        ));

        // Inmutable #41 compile-detect canonical: ambos sovereign
        let alice_id = Identities::<Test>::get(&alice_account()).unwrap();
        let bob_id = Identities::<Test>::get(&bob_account()).unwrap();

        assert!(alice_id.is_sovereign(), "Human sovereign canonical Inmutable #41");
        assert!(bob_id.is_sovereign(), "AGI sovereign canonical Inmutable #41");

        // Different DIDs (different pubkeys)
        assert_ne!(alice_id.did, bob_id.did);
    });
}

// ─── Scenario 10: 8-step CHN-7 walkthrough explicit canonical ────────

#[test]
fn scenario_10_8_step_walkthrough_canonical() {
    new_test_ext().execute_with(|| {
        let pubkey = ALICE_PUBKEY;
        let kind = AgentKind::Hybrid;
        let co_authors = alloc::vec![BOB_PUBKEY];

        // Pre-flight assertions canonical
        assert!(
            Identities::<Test>::get(&alice_account()).is_none(),
            "PRE-flight CHN-7-2: storage canonical empty"
        );
        let expected_did = derive_did(&pubkey);
        assert!(
            DidToAccount::<Test>::get(expected_did).is_none(),
            "PRE-flight CHN-7-4: DidToAccount canonical empty"
        );

        // Step 1: ensure_signed (implicit via dispatchable)
        // Step 2: idempotency check
        // Step 3: derive DID via BLAKE3
        // Step 4: DID collision check
        // Step 5: build AgentChain BoundedVec
        // Step 6: Inmutable #41 Hybrid + non-empty agent_chain enforce
        // Step 7: storage insert canonical
        // Step 8: emit events canonical
        assert_ok!(Pallet::register_agent_did(
            alice_origin(),
            pubkey,
            kind,
            co_authors,
        ));

        // Post-flight assertions canonical
        let identity = Identities::<Test>::get(&alice_account())
            .expect("POST-flight CHN-7-7: AgentIdentity persisted canonical");
        assert_eq!(identity.did, expected_did, "POST-flight: DID match canonical");
        assert_eq!(identity.kind, AgentKind::Hybrid);
        assert_eq!(identity.co_author_count(), 1, "POST-flight: agent_chain canonical 1");
        assert!(identity.has_cross_species_lineage());
        assert_eq!(identity.registered_at_block, 1);

        // Reverse lookup canonical
        assert_eq!(
            DidToAccount::<Test>::get(expected_did).unwrap(),
            alice_account(),
            "POST-flight CHN-7-7: DidToAccount canonical"
        );

        // Events canonical
        System::assert_has_event(RuntimeEvent::AgentIdentity(Event::AgentRegistered {
            account: alice_account(),
            did: expected_did,
            kind: AgentKind::Hybrid,
        }));
        System::assert_has_event(RuntimeEvent::AgentIdentity(Event::AgentBound {
            account: alice_account(),
            co_author_count: 1,
        }));
    });
}
