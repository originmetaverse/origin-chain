//! # Integration tests canonical — Mock runtime E2E CHN-7 flow + FIX-3 DID binding
//!
//! Scenarios register_agent_did end-to-end via mock runtime. Post FIX-3 (V3-H1):
//! cada registro presenta una firma Ed25519 de binding (AGENT_DID_REGISTER_DOMAIN
//! || who.encode()) firmada por la private key de public_key → prueba de control.
//!
//! 1. human self-registration
//! 2. AGI self-registration (Inmutable #41)
//! 3. Hybrid con co-authors
//! 4. Hybrid sin chain rechazado (Inmutable #41)
//! 5. idempotency (AlreadyRegistered, antes del verify de firma)
//! 6. front-running rechazado (FIX-3: registrar pubkey ajeno sin la key → InvalidSignature)
//! 7. agent_chain overflow (BoundedVec ConstU32<10>)
//! 8. DID → Account reverse lookup
//! 9. all kinds sovereign (Inmutable #41)
//! 10. 8-step walkthrough explicit
//! 11. firma inválida explícita rechazada (FIX-3)
//! 12. DID collision genuino (mismo key-holder, dos cuentas → DidAlreadyTaken)

#![cfg(test)]

extern crate alloc;

use crate::mock::{
    alice_account, alice_origin, alice_pair, alice_pubkey, bob_account, bob_origin, bob_pair,
    bob_pubkey, charlie_pubkey, new_test_ext, sign_registration, AgentIdentity as Pallet,
    RuntimeEvent, RuntimeOrigin, System, Test,
};
use crate::{derive_did, DidToAccount, Error, Event, Identities};
use frame_support::{assert_noop, assert_ok};
use origin_chain_types::AgentKind;

// ─── Scenario 1: Human self-registration canonical (con firma de binding) ──

#[test]
fn scenario_1_human_self_registration_canonical() {
    new_test_ext().execute_with(|| {
        let sig = sign_registration(&alice_pair(), &alice_account());
        assert_ok!(Pallet::register_agent_did(
            alice_origin(),
            alice_pubkey(),
            AgentKind::Human,
            alloc::vec![],
            sig,
        ));

        let identity = Identities::<Test>::get(&alice_account()).expect("registered canonical");
        assert_eq!(identity.kind, AgentKind::Human);
        assert!(identity.agent_chain.is_empty(), "Human self-register empty chain");
        assert!(!identity.has_cross_species_lineage());
        assert_eq!(identity.registered_at_block, 1);

        let did = derive_did(&alice_pubkey());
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
        let sig = sign_registration(&alice_pair(), &alice_account());
        assert_ok!(Pallet::register_agent_did(
            alice_origin(),
            alice_pubkey(),
            AgentKind::AGI,
            alloc::vec![],
            sig,
        ));

        let identity = Identities::<Test>::get(&alice_account()).expect("registered canonical");
        assert_eq!(identity.kind, AgentKind::AGI);
        assert!(identity.is_sovereign(), "AGI sovereign Inmutable #41");
        assert!(!identity.has_cross_species_lineage());
    });
}

// ─── Scenario 3: Hybrid with co-authors canonical (Cross-Species) ────

#[test]
fn scenario_3_hybrid_with_co_authors_canonical() {
    new_test_ext().execute_with(|| {
        let co_authors = alloc::vec![bob_pubkey(), charlie_pubkey()];
        let sig = sign_registration(&alice_pair(), &alice_account());

        assert_ok!(Pallet::register_agent_did(
            alice_origin(),
            alice_pubkey(),
            AgentKind::Hybrid,
            co_authors,
            sig,
        ));

        let identity = Identities::<Test>::get(&alice_account()).expect("registered canonical");
        assert_eq!(identity.kind, AgentKind::Hybrid);
        assert!(identity.has_cross_species_lineage(), "Hybrid cross-species");
        assert_eq!(identity.co_author_count(), 2);

        System::assert_has_event(RuntimeEvent::AgentIdentity(Event::AgentBound {
            account: alice_account(),
            co_author_count: 2,
        }));
    });
}

// ─── Scenario 4: Hybrid without chain rejected (Inmutable #41) ──

#[test]
fn scenario_4_hybrid_without_chain_rejected_canonical() {
    new_test_ext().execute_with(|| {
        // Firma válida; el rechazo es por la regla #41 (step 6, post-firma).
        let sig = sign_registration(&alice_pair(), &alice_account());
        assert_noop!(
            Pallet::register_agent_did(
                alice_origin(),
                alice_pubkey(),
                AgentKind::Hybrid,
                alloc::vec![],
                sig,
            ),
            Error::<Test>::HybridRequiresAgentChain
        );
        assert!(Identities::<Test>::get(&alice_account()).is_none());
    });
}

// ─── Scenario 5: Idempotency already registered rejected ───
// La idempotency (step 2) corta ANTES del verify de firma → la 2ª llamada ni
// siquiera necesita firma válida.

#[test]
fn scenario_5_idempotency_already_registered_rejected_canonical() {
    new_test_ext().execute_with(|| {
        let sig = sign_registration(&alice_pair(), &alice_account());
        assert_ok!(Pallet::register_agent_did(
            alice_origin(),
            alice_pubkey(),
            AgentKind::Human,
            alloc::vec![],
            sig,
        ));

        // Segunda registración mismo account → AlreadyRegistered (firma dummy, no se chequea).
        assert_noop!(
            Pallet::register_agent_did(
                alice_origin(),
                bob_pubkey(),
                AgentKind::AGI,
                alloc::vec![],
                [0u8; 64],
            ),
            Error::<Test>::AlreadyRegistered
        );
    });
}

// ─── Scenario 6: FIX-3 front-running rechazado ───────────────────────
// BOB intenta registrar la pubkey de ALICE pero no controla su private key →
// no puede producir una firma válida sobre su propio `who` → InvalidSignature.
// (Antes de FIX-3 esto pasaba el check y solo lo frenaba el DID collision; ahora
// se corta en la prueba de control de key.)

#[test]
fn scenario_6_front_running_rejected_canonical() {
    new_test_ext().execute_with(|| {
        // BOB firma con SU key sobre su who, pero declara la pubkey de ALICE.
        let bad_sig = sign_registration(&bob_pair(), &bob_account());
        assert_noop!(
            Pallet::register_agent_did(
                bob_origin(),
                alice_pubkey(), // pubkey ajena
                AgentKind::Human,
                alloc::vec![],
                bad_sig,
            ),
            Error::<Test>::InvalidSignature
        );
        assert!(Identities::<Test>::get(&bob_account()).is_none());
    });
}

// ─── Scenario 7: AgentChain overflow rejected (BoundedVec) ──

#[test]
fn scenario_7_agent_chain_overflow_rejected_canonical() {
    new_test_ext().execute_with(|| {
        let too_many: alloc::vec::Vec<[u8; 32]> = (0u8..11u8).map(|i| [i; 32]).collect();
        let sig = sign_registration(&alice_pair(), &alice_account());

        assert_noop!(
            Pallet::register_agent_did(
                alice_origin(),
                alice_pubkey(),
                AgentKind::Hybrid,
                too_many,
                sig,
            ),
            Error::<Test>::AgentChainOverflow
        );
    });
}

// ─── Scenario 8: DID → Account reverse lookup canonical ──────────────

#[test]
fn scenario_8_did_to_account_reverse_lookup_canonical() {
    new_test_ext().execute_with(|| {
        let sig = sign_registration(&alice_pair(), &alice_account());
        assert_ok!(Pallet::register_agent_did(
            alice_origin(),
            alice_pubkey(),
            AgentKind::Human,
            alloc::vec![],
            sig,
        ));

        let did = derive_did(&alice_pubkey());
        let resolved = DidToAccount::<Test>::get(did);
        assert!(resolved.is_some(), "DidToAccount reverse lookup");
        assert_eq!(resolved.unwrap(), alice_account());
    });
}

// ─── Scenario 9: All AgentKind sovereign canonical ───────

#[test]
fn scenario_9_inmutable_41_all_kinds_sovereign_lobo_blanco_canonical() {
    new_test_ext().execute_with(|| {
        let alice_sig = sign_registration(&alice_pair(), &alice_account());
        assert_ok!(Pallet::register_agent_did(
            alice_origin(),
            alice_pubkey(),
            AgentKind::Human,
            alloc::vec![],
            alice_sig,
        ));
        let bob_sig = sign_registration(&bob_pair(), &bob_account());
        assert_ok!(Pallet::register_agent_did(
            bob_origin(),
            bob_pubkey(),
            AgentKind::AGI,
            alloc::vec![],
            bob_sig,
        ));

        let alice_id = Identities::<Test>::get(&alice_account()).unwrap();
        let bob_id = Identities::<Test>::get(&bob_account()).unwrap();

        assert!(alice_id.is_sovereign(), "Human sovereign Inmutable #41");
        assert!(bob_id.is_sovereign(), "AGI sovereign Inmutable #41");
        assert_ne!(alice_id.did, bob_id.did);
    });
}

// ─── Scenario 10: 8-step CHN-7 walkthrough explicit ────────

#[test]
fn scenario_10_8_step_walkthrough_canonical() {
    new_test_ext().execute_with(|| {
        let pubkey = alice_pubkey();
        let kind = AgentKind::Hybrid;
        let co_authors = alloc::vec![bob_pubkey()];
        let sig = sign_registration(&alice_pair(), &alice_account());

        assert!(
            Identities::<Test>::get(&alice_account()).is_none(),
            "PRE-flight CHN-7-2: storage empty"
        );
        let expected_did = derive_did(&pubkey);
        assert!(
            DidToAccount::<Test>::get(expected_did).is_none(),
            "PRE-flight CHN-7-4: DidToAccount empty"
        );

        assert_ok!(Pallet::register_agent_did(
            alice_origin(),
            pubkey,
            kind,
            co_authors,
            sig,
        ));

        let identity = Identities::<Test>::get(&alice_account())
            .expect("POST-flight CHN-7-7: AgentIdentity persisted");
        assert_eq!(identity.did, expected_did, "POST-flight: DID match");
        assert_eq!(identity.kind, AgentKind::Hybrid);
        assert_eq!(identity.co_author_count(), 1, "POST-flight: agent_chain 1");
        assert!(identity.has_cross_species_lineage());
        assert_eq!(identity.registered_at_block, 1);

        assert_eq!(
            DidToAccount::<Test>::get(expected_did).unwrap(),
            alice_account(),
            "POST-flight CHN-7-7: DidToAccount"
        );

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

// ─── Scenario 11: FIX-3 firma inválida explícita rechazada ───────────

#[test]
fn scenario_11_invalid_signature_rejected_canonical() {
    new_test_ext().execute_with(|| {
        // Firma basura ([0;64]) para la propia pubkey → InvalidSignature.
        assert_noop!(
            Pallet::register_agent_did(
                alice_origin(),
                alice_pubkey(),
                AgentKind::Human,
                alloc::vec![],
                [0u8; 64],
            ),
            Error::<Test>::InvalidSignature
        );
        assert!(Identities::<Test>::get(&alice_account()).is_none());
    });
}

// ─── Scenario 12: DID collision genuino (mismo key-holder, dos cuentas) ──
// El holder de ALICE_PUBKEY la registra en alice_account; luego autoriza (firma)
// el registro de la MISMA pubkey en una segunda cuenta → la 2ª firma es válida
// (controla la key) pero el DID ya existe → DidAlreadyTaken.

#[test]
fn scenario_12_genuine_did_collision_rejected_canonical() {
    new_test_ext().execute_with(|| {
        let sig1 = sign_registration(&alice_pair(), &alice_account());
        assert_ok!(Pallet::register_agent_did(
            alice_origin(),
            alice_pubkey(),
            AgentKind::AGI,
            alloc::vec![],
            sig1,
        ));

        // Segunda cuenta controlada por el mismo key-holder de ALICE_PUBKEY.
        let second_acct = sp_runtime::AccountId32::new([9u8; 32]);
        let second_origin = RuntimeOrigin::signed(second_acct.clone());
        let sig2 = sign_registration(&alice_pair(), &second_acct); // firma válida: alice key sobre 2ª who

        assert_noop!(
            Pallet::register_agent_did(
                second_origin,
                alice_pubkey(), // misma pubkey → mismo DID
                AgentKind::AGI,
                alloc::vec![],
                sig2,
            ),
            Error::<Test>::DidAlreadyTaken
        );
        assert!(Identities::<Test>::get(&second_acct).is_none());
    });
}

// ═══════════════════════════════════════════════════════════════
// CONDICIÓN DE MATHI al retirar la #4 (DC ORIGIN IDENTITY UNIFICATION V1,
// ruling 2026-09-01): el prefijo `did:origin:<kind>:` es ETIQUETA DE DISPLAY,
// JAMÁS autoridad. Su exigencia textual: «ningún consumidor puede decidir
// leyendo el prefijo, y debe existir un test que lo demuestre».
//
// En MI capa eso se prueba de raíz: si el DID no PORTA el kind, ningún
// consumidor puede inferirlo de él aunque quiera — la única fuente posible
// es la atestación on-chain firmada. Esto no es una convención: es una
// imposibilidad aritmética, y este test la fija.
// ═══════════════════════════════════════════════════════════════

#[test]
fn kind_authority_is_the_attestation_never_the_did() {
    new_test_ext().execute_with(|| {
        // Alice se registra como HYBRID (el Inmutable #41 exige co-autor).
        let sig = sign_registration(&alice_pair(), &alice_account());
        assert_ok!(Pallet::register_agent_did(
            alice_origin(),
            alice_pubkey(),
            AgentKind::Hybrid,
            alloc::vec![bob_pubkey()],
            sig,
        ));
        let identity = Identities::<Test>::get(&alice_account()).expect("registrada");

        // ── 1. EL DID NO SABE NADA DEL KIND ────────────────────────────
        // Es byte-idéntico al que produce la derivación PURA de la pubkey.
        // Un Human con esta misma llave tendría EXACTAMENTE este DID.
        assert_eq!(
            identity.did,
            derive_did(&alice_pubkey()),
            "el DID debe depender SOLO de la pubkey; si depende del kind, \
             la condición #4 se coló y un cambio de rol rotaría la identidad"
        );

        // ── 2. LA AUTORIDAD ES LA ATESTACIÓN ───────────────────────────
        // El kind vive en el registro firmado on-chain, y ahí es donde un
        // consumidor DEBE preguntarlo.
        assert_eq!(identity.kind, AgentKind::Hybrid);

        // ── 3. EL CONTRAFACTUAL (la mitad que hace que esto pruebe algo) ─
        // Así se vería el DID si el `kind` HUBIERA entrado al material
        // hasheado, que es exactamente lo que la condición #4 proponía.
        // DEBE DIFERIR del real: si algún día coincidieran, el kind se
        // habría colado a la derivación y este test se pone rojo.
        let mut material_con_kind = alice_pubkey().to_vec();
        material_con_kind.push(2u8); // discriminante de Hybrid
        let did_si_el_kind_entrara =
            blake3::derive_key(crate::ORIGIN_IDENTITY_KDF_CONTEXT, &material_con_kind);
        assert_ne!(
            identity.did.as_bytes(),
            &did_si_el_kind_entrara,
            "el DID real coincide con el que produciría meter el kind al KDF: \
             la condición #4 RETIRADA volvió a entrar por la puerta de atrás"
        );

        // ── 4. Y LA CONSECUENCIA QUE MATHI QUERÍA PROTEGER ─────────────
        // Como el DID es el mismo para cualquier kind, un consumidor que
        // decidiera «por el prefijo» estaría decidiendo sobre un dato que
        // el identificador NO contiene. Cambiar de Human a Hybrid deja el
        // DID intacto — la identidad SOBREVIVE a la transición que el
        // Inmutable #41 permite.
        let did_antes_de_cualquier_rol = derive_did(&alice_pubkey());
        assert_eq!(identity.did, did_antes_de_cualquier_rol);
    });
}
