//! Defiende `derive_birth_did` desde el propio núcleo.
//!
//! Hasta hoy sólo la cubría `origin-oit`, con un vector: quien probara este crate solo
//! no veía cambiar el DID de nacimiento por ceros (cargo-mutants, 23-nov-2026).
//!
//! Los tres vectores son los de `origin-chain-agent-identity`
//! (`IDENTITY_GOLDEN_VECTORS`), los mismos que fija arkhe-fabric-core para
//! `OitFingerprint::from_ed25519_pubkey`. Si aquí cambia un byte, el núcleo ha dejado de
//! nombrar a una persona igual que la cadena y que OCF.

use origin_identity_core::{derive_birth_did, DID_CONTEXT};

const LLAVE_REAL: &str = "d04ab232742bb4ab3a1368bd4615e4e6d0224ab71a016baf8520a332c9778737";

fn de_hex(s: &str) -> [u8; 32] {
    assert_eq!(s.len(), 64, "32 bytes en hex: {s}");
    let mut salida = [0u8; 32];
    for (i, byte) in salida.iter_mut().enumerate() {
        *byte = u8::from_str_radix(&s[2 * i..2 * i + 2], 16).expect("hex");
    }
    salida
}

#[test]
fn el_did_de_nacimiento_es_el_de_la_cadena_y_el_de_ocf() {
    let vectores: [([u8; 32], &str); 3] = [
        (
            [0x00; 32],
            "d2d1e2fa7be9e8424f1528de50ec58c4e87c357c6b98204882272be56fb8f7db",
        ),
        (
            [0x11; 32],
            "668b46ad620dc9dd0b5f17abceb6357de9bfa5a6102a4174b03c8e13cdbac85b",
        ),
        (
            de_hex(LLAVE_REAL),
            "ea484da28858c031dd846d75f443efa429c142466e68df478ec0761dcb1bc544",
        ),
    ];
    for (llave, esperado) in vectores {
        assert_eq!(derive_birth_did(&llave), de_hex(esperado));
    }
}

#[test]
fn el_contexto_es_el_ratificado() {
    assert_eq!(DID_CONTEXT, "origin/identity/v1");
}
