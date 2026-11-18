use origin_oit::{import_mnemonic, new_mnemonic, BirthDid, ImportError, OitPublicKey};
use serde_json::Value;

const CORPUS: &str = include_str!("../../../docs/vectores/oit-v1/candidatos.json");

fn corpus() -> Value {
    serde_json::from_str(CORPUS).expect("corpus OIT versionado")
}

fn field<'a>(row: &'a Value, key: &str) -> &'a str {
    row[key].as_str().expect("campo textual del corpus")
}

fn from_hex<const N: usize>(s: &str) -> [u8; N] {
    assert_eq!(s.len(), 2 * N);
    std::array::from_fn(|i| u8::from_str_radix(&s[2 * i..2 * i + 2], 16).unwrap())
}

#[test]
fn reproduces_frozen_oit_and_base_value_accounts() {
    let corpus = corpus();
    for case in corpus["cases"].as_array().unwrap() {
        let id = field(case, "id");
        let public = import_mnemonic(field(case, "mnemonic_public_test_only"))
            .unwrap_or_else(|error| panic!("{id}: {error:?}"))
            .public();
        let expected_oit = field(case, "expected_portal_address");
        assert_eq!(public.oit.portal_address(), expected_oit, "{id}");
        let value = corpus["value_cases"]
            .as_array()
            .unwrap()
            .iter()
            .find(|row| {
                field(row, "mnemonic_public_test_only")
                    == field(case, "mnemonic_public_test_only").trim()
                    && field(row, "derivation").is_empty()
            })
            .unwrap();
        assert_eq!(
            public.value_account.as_bytes(),
            &from_hex(field(value, "expected_public_key_hex")),
            "{id}"
        );
        assert_ne!(
            public.oit.as_bytes(),
            public.value_account.as_bytes(),
            "{id}"
        );
    }
}

#[test]
fn both_derivations_share_the_historical_import_gate() {
    let corpus = corpus();
    let canonical = &corpus["cases"][0];
    let expected = import_mnemonic(field(canonical, "mnemonic_public_test_only"))
        .unwrap()
        .public();
    for case in corpus["import_cases"].as_array().unwrap() {
        let id = field(case, "id");
        let actual = import_mnemonic(field(case, "mnemonic_public_test_only"));
        if case["expected_valid"].as_bool().unwrap() {
            assert_eq!(actual.unwrap().public(), expected, "{id}");
        } else {
            assert!(matches!(actual, Err(ImportError::InvalidMnemonic)), "{id}");
        }
    }
}

#[test]
fn generation_preserves_the_24_word_profile() {
    let phrase = new_mnemonic(&[0; 32]);
    assert_eq!(phrase.split(' ').count(), 24);
    assert_eq!(
        phrase.as_str(),
        field(&corpus()["cases"][0], "mnemonic_public_test_only")
    );
}

#[test]
fn birth_did_matches_agent_identity_and_rejects_weak_keys() {
    let key = OitPublicKey::from_bytes(from_hex(
        "d04ab232742bb4ab3a1368bd4615e4e6d0224ab71a016baf8520a332c9778737",
    ))
    .unwrap();
    assert_eq!(
        BirthDid::from_birth_key(key).as_bytes(),
        &from_hex("ea484da28858c031dd846d75f443efa429c142466e68df478ec0761dcb1bc544")
    );
    let mut weak = [0; 32];
    weak[0] = 1;
    assert!(OitPublicKey::from_bytes(weak).is_none());
}

#[test]
fn historical_auth_matches_the_frozen_portal_signature() {
    let corpus = corpus();
    let imported =
        import_mnemonic(field(&corpus["cases"][0], "mnemonic_public_test_only")).unwrap();
    let challenge = [0x5a; 32];
    let expected = from_hex(include_str!("historical-auth-signature.hex").trim());
    let signature = imported.sign_historical_auth(&challenge);
    assert_eq!(signature, expected);
    let public = imported.public().oit;
    assert!(public.verify_historical_auth(&challenge, &signature));
    assert!(!public.verify_historical_auth(&[0x6a; 32], &signature));
}
