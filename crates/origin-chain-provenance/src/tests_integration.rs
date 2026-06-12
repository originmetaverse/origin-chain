//! # Integration tests E2E — FIX-4 verificador attestation cross-runtime
//!
//! Prueban el dispatchable `attest_asset` contra **golden vectors generados
//! desde el oráculo REAL de Ergon** (`arkhe-noesis-core::attestation`, en
//! `/tmp/golden-asp3` con keypair seed [7u8;32], genesis 0xAB×32). Esto cierra
//! el caso V3-C1: una firma producida por el código real de Ergon (postcard +
//! mensaje domain-separado) verifica byte-fiel en el pallet Substrate.
//!
//! Vectores (hex):
//! - PAYLOAD1/SIG1: asset [1×32], atelier level 3, Passed/Info → ANCLA.
//! - PAYLOAD2/SIG2: asset [2×32], atelier level 3, Warning/Warning → ANCLA.
//! - PAYLOAD3/SIG3: asset [3×32], atelier level 3, Failed/Critical → NotAnchorable.
//! - PAYLOAD4/SIG4: asset [4×32], anonymous level 0, Passed/Info → TierInsufficient.

#![cfg(test)]

extern crate alloc;

use crate::mock::{
    alice_origin, bob_origin, new_test_ext, new_test_ext_with_genesis, register_golden_validator,
    Provenance, RuntimeEvent, RuntimeOrigin, System, Test, GOLDEN_GENESIS, GOLDEN_VALIDATOR_PUBKEY,
};
use crate::{Attestations, Error, Event};
use frame_support::{assert_noop, assert_ok, BoundedVec};

// ── Golden vectors (oráculo Ergon real) ──────────────────────────────
const PAYLOAD1: &str = "05312e302e300101010101010101010101010101010101010101010101010101010101010101146174656c6965725f63616e6f6e6963616c5f763103ea4a6c63e29c520abef5507b132ec5f9954776aebebe7b92421eea691446d22cd285d8cc0400002a";
const SIG1: &str = "e155043ad90df787d73e8ba4c3ee961427ecb228637ade77e19bd9b57bb727dcdf3c247462aa8e6facf5697887f3e08f96af1c5f2fdcab10fcfbd2daabe73204";
const PAYLOAD2: &str = "05312e302e300202020202020202020202020202020202020202020202020202020202020202146174656c6965725f63616e6f6e6963616c5f763103ea4a6c63e29c520abef5507b132ec5f9954776aebebe7b92421eea691446d22c8080f9c0c1c48203010107";
const SIG2: &str = "34aa4a272ea6b264a1a38af912a9dfee9e77a3d37f0ae2427634d9aa0e5582eca741787904b8d0199614f93c14f2d5f3b7a53e1414d29d7ee272e985591fee05";
const PAYLOAD3: &str = "05312e302e300303030303030303030303030303030303030303030303030303030303030303146174656c6965725f63616e6f6e6963616c5f763103ea4a6c63e29c520abef5507b132ec5f9954776aebebe7b92421eea691446d22c8080f9c0c1c48203020203";
const SIG3: &str = "2c91a93223a105e528ac17879bc6561444ab8af3aac5b0857d781cb6d2c2e52eca6e6ec6673c174dc3cdf28733add7a0dce23e2f543288721e3ad84ddb77fa05";
const PAYLOAD4: &str = "05312e302e30040404040404040404040404040404040404040404040404040404040404040413616e6f6e796d6f75735f63616e6f6e6963616c00ea4a6c63e29c520abef5507b132ec5f9954776aebebe7b92421eea691446d22c8080f9c0c1c48203000001";
const SIG4: &str = "53898be4c2dfea096fb991a9d37b2ffe078f8ff2a20003612bb6930eefd0ddeeb0056a48b4a55453c519eb75bbfb5d6b05295a5f91050f53087125145b392702";

fn unhex(s: &str) -> alloc::vec::Vec<u8> {
    (0..s.len()).step_by(2).map(|i| u8::from_str_radix(&s[i..i + 2], 16).unwrap()).collect()
}

fn payload(s: &str) -> BoundedVec<u8, crate::pallet::MaxPayloadLen> {
    BoundedVec::try_from(unhex(s)).expect("payload within bound")
}

fn sig(s: &str) -> [u8; 64] {
    unhex(s).try_into().expect("64-byte sig")
}

// ── Camino feliz: firma real de Ergon ancla on-chain ─────────────────

#[test]
fn golden_passed_info_anchors_cross_runtime() {
    new_test_ext().execute_with(|| {
        register_golden_validator(3); // governance habilita al validador
        assert_ok!(Provenance::attest_asset(alice_origin(), payload(PAYLOAD1), sig(SIG1)));
        let hash = origin_chain_types::AssetHash::new([1u8; 32]);
        let stored = Attestations::<Test>::get(hash).expect("anclado");
        // creator = el VALIDADOR (su pubkey Ed25519), no el submitter.
        assert_eq!(stored.creator.as_bytes(), &GOLDEN_VALIDATOR_PUBKEY[..]);
        // block real (no el placeholder 0 del scaffold).
        assert_eq!(stored.anchored_at_block, 1);
        System::assert_has_event(RuntimeEvent::Provenance(Event::AssetAttested {
            asset_hash: hash,
            block_number: 1,
        }));
    });
}

#[test]
fn golden_warning_warning_anchors() {
    new_test_ext().execute_with(|| {
        register_golden_validator(3);
        assert_ok!(Provenance::attest_asset(alice_origin(), payload(PAYLOAD2), sig(SIG2)));
        assert!(Attestations::<Test>::contains_key(origin_chain_types::AssetHash::new([2u8; 32])));
    });
}

// ── FIX-4: legitimidad ON-CHAIN (cierra squat + tier-forgery) ────────

#[test]
fn unregistered_validator_rejected_closes_squat() {
    // Firma VÁLIDA + level 3 en el payload, pero la pubkey NO está registrada
    // → rechazo. Cierra el squat: un atacante anónimo no ancla nada.
    new_test_ext().execute_with(|| {
        assert_noop!(
            Provenance::attest_asset(alice_origin(), payload(PAYLOAD1), sig(SIG1)),
            Error::<Test>::ValidatorNotAuthorized
        );
        assert!(!Attestations::<Test>::contains_key(origin_chain_types::AssetHash::new([1u8; 32])));
    });
}

#[test]
fn registered_but_low_level_rejected() {
    new_test_ext().execute_with(|| {
        register_golden_validator(1); // registrado, pero nivel < 3
        assert_noop!(
            Provenance::attest_asset(alice_origin(), payload(PAYLOAD1), sig(SIG1)),
            Error::<Test>::ValidatorTierInsufficient
        );
    });
}

#[test]
fn registry_level_overrides_payload_self_claimed_level() {
    // PAYLOAD4 declara identifier "anonymous" + level 0 EN EL PAYLOAD, pero la
    // pubkey está registrada a nivel 3 → ancla. La VERDAD es el registro, no el
    // self-attested del payload (esto es exactamente lo que cierra el forgery).
    new_test_ext().execute_with(|| {
        register_golden_validator(3);
        assert_ok!(Provenance::attest_asset(alice_origin(), payload(PAYLOAD4), sig(SIG4)));
        assert!(Attestations::<Test>::contains_key(origin_chain_types::AssetHash::new([4u8; 32])));
    });
}

#[test]
fn register_validator_is_root_only() {
    new_test_ext().execute_with(|| {
        // Signed origin → BadOrigin (solo governance habilita validadores).
        assert_noop!(
            Provenance::register_validator(alice_origin(), GOLDEN_VALIDATOR_PUBKEY, 3),
            sp_runtime::DispatchError::BadOrigin
        );
    });
}

#[test]
fn revoked_validator_cannot_anchor() {
    new_test_ext().execute_with(|| {
        register_golden_validator(3);
        assert_ok!(Provenance::revoke_validator(RuntimeOrigin::root(), GOLDEN_VALIDATOR_PUBKEY));
        assert_noop!(
            Provenance::attest_asset(alice_origin(), payload(PAYLOAD1), sig(SIG1)),
            Error::<Test>::ValidatorNotAuthorized
        );
    });
}

// ── Gate anchorable ──────────────────────────────────────────────────

#[test]
fn golden_failed_critical_rejected_not_anchorable() {
    new_test_ext().execute_with(|| {
        register_golden_validator(3);
        assert_noop!(
            Provenance::attest_asset(alice_origin(), payload(PAYLOAD3), sig(SIG3)),
            Error::<Test>::NotAnchorable
        );
    });
}

// ── Crypto: tamper + anti-replay cross-chain (V3-C1) ─────────────────

#[test]
fn tampered_signature_rejected() {
    new_test_ext().execute_with(|| {
        register_golden_validator(3);
        let mut bad = sig(SIG1);
        bad[0] ^= 0xFF;
        assert_noop!(
            Provenance::attest_asset(alice_origin(), payload(PAYLOAD1), bad),
            Error::<Test>::InvalidSignature
        );
    });
}

#[test]
fn tampered_payload_rejected() {
    new_test_ext().execute_with(|| {
        register_golden_validator(3);
        // PAYLOAD2 con SIG1: la firma no corresponde a estos bytes.
        assert_noop!(
            Provenance::attest_asset(alice_origin(), payload(PAYLOAD2), sig(SIG1)),
            Error::<Test>::InvalidSignature
        );
    });
}

#[test]
fn wrong_genesis_rejected_anti_replay_cross_chain() {
    // V3-C1: la MISMA attestation firmada para la cadena 0xAB no verifica en
    // una cadena con genesis distinto (0xCC) — el genesis_hash liga la firma.
    new_test_ext_with_genesis([0xCCu8; 32]).execute_with(|| {
        register_golden_validator(3);
        assert_noop!(
            Provenance::attest_asset(alice_origin(), payload(PAYLOAD1), sig(SIG1)),
            Error::<Test>::InvalidSignature
        );
    });
}

// ── Replay intra-chain: rechazo EXPLÍCITO (decisión Pilar 4) ─────────

#[test]
fn replay_same_attestation_rejected_explicitly() {
    new_test_ext().execute_with(|| {
        register_golden_validator(3);
        assert_ok!(Provenance::attest_asset(alice_origin(), payload(PAYLOAD1), sig(SIG1)));
        // Re-submit del MISMO attestation firmado (incluso por otro submitter):
        // mismo asset_id (BLAKE3 content hash) → rechazo explícito.
        assert_noop!(
            Provenance::attest_asset(bob_origin(), payload(PAYLOAD1), sig(SIG1)),
            Error::<Test>::AlreadyAttested
        );
    });
}

// ── Malformed payload ────────────────────────────────────────────────

#[test]
fn malformed_payload_rejected() {
    new_test_ext().execute_with(|| {
        let mut bytes = unhex(PAYLOAD1);
        bytes.push(0x99); // trailing byte → decoder estricto rechaza
        let bad = BoundedVec::try_from(bytes).unwrap();
        assert_noop!(
            Provenance::attest_asset(alice_origin(), bad, sig(SIG1)),
            Error::<Test>::MalformedValidationAttestation
        );
    });
}

#[test]
fn empty_payload_rejected() {
    new_test_ext().execute_with(|| {
        let empty = BoundedVec::try_from(alloc::vec::Vec::new()).unwrap();
        assert_noop!(
            Provenance::attest_asset(alice_origin(), empty, [0u8; 64]),
            Error::<Test>::MalformedValidationAttestation
        );
    });
}

// ── Determinismo: el genesis correcto SÍ ancla ───────────────────────

#[test]
fn correct_genesis_verifies() {
    new_test_ext_with_genesis(GOLDEN_GENESIS).execute_with(|| {
        register_golden_validator(3);
        assert_ok!(Provenance::attest_asset(alice_origin(), payload(PAYLOAD1), sig(SIG1)));
    });
}
