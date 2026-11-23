//! Defiende `is_small_order_account_id`, que hasta hoy no tenía un test propio.
//!
//! `origin-oit` la usa al importar una frase, para negar una cuenta de valor cuyo
//! `AccountId32` sea un punto de orden pequeño. Por ese camino no se puede probar: haría
//! falta una frase cuya llave sr25519 cayera en uno de esos puntos. Así que cargo-mutants
//! cambiaba el cuerpo por `false` y los tests seguían verdes (23-nov-2026).
//!
//! Los ocho literales son el oráculo, y no salen de la biblioteca que se prueba: son las
//! codificaciones canónicas del subgrupo de torsión de Curve25519. El segundo test los
//! compara con `EIGHT_TORSION`, para que un literal mal copiado falle con su nombre.

use curve25519_dalek::constants::{ED25519_BASEPOINT_COMPRESSED, EIGHT_TORSION};
use curve25519_dalek::edwards::CompressedEdwardsY;
use origin_identity_core::{is_small_order_account_id, is_strong_ed25519_key};

const ORDEN_PEQUENO: [&str; 8] = [
    "0100000000000000000000000000000000000000000000000000000000000000",
    "ecffffffffffffffffffffffffffffffffffffffffffffffffffffffffffff7f",
    "0000000000000000000000000000000000000000000000000000000000000000",
    "0000000000000000000000000000000000000000000000000000000000000080",
    "26e8958fc2b227b045c3f489f2ef98f0d5dfac05d3c63339b13802886d53fc05",
    "26e8958fc2b227b045c3f489f2ef98f0d5dfac05d3c63339b13802886d53fc85",
    "c7176a703d4dd84fba3c0b760d10670f2a2053fa2c39ccc64ec7fd7792ac037a",
    "c7176a703d4dd84fba3c0b760d10670f2a2053fa2c39ccc64ec7fd7792ac03fa",
];

/// Las mismas dos primeras, escritas con `y` sin reducir (`y = p + 1` y `y = p`).
const ORDEN_PEQUENO_SIN_REDUCIR: [&str; 2] = [
    "eeffffffffffffffffffffffffffffffffffffffffffffffffffffffffffff7f",
    "edffffffffffffffffffffffffffffffffffffffffffffffffffffffffffff7f",
];

fn de_hex(s: &str) -> [u8; 32] {
    assert_eq!(s.len(), 64, "32 bytes en hex: {s}");
    let mut salida = [0u8; 32];
    for (i, byte) in salida.iter_mut().enumerate() {
        *byte = u8::from_str_radix(&s[2 * i..2 * i + 2], 16).expect("hex");
    }
    salida
}

#[test]
fn las_ocho_codificaciones_de_orden_pequeno_se_detectan() {
    for hex in ORDEN_PEQUENO {
        let bytes = de_hex(hex);
        assert!(
            is_small_order_account_id(&bytes),
            "orden pequeño sin detectar: {hex}"
        );
        assert!(
            !is_strong_ed25519_key(&bytes),
            "llave débil aceptada como OIT: {hex}"
        );
    }
}

#[test]
fn los_literales_son_el_subgrupo_de_torsion() {
    let mut esperado: Vec<[u8; 32]> = ORDEN_PEQUENO.iter().map(|hex| de_hex(hex)).collect();
    let mut medido: Vec<[u8; 32]> = EIGHT_TORSION
        .iter()
        .map(|punto| punto.compress().to_bytes())
        .collect();
    esperado.sort_unstable();
    medido.sort_unstable();
    assert_eq!(esperado, medido);
}

#[test]
fn una_codificacion_sin_reducir_tambien_se_detecta() {
    for hex in ORDEN_PEQUENO_SIN_REDUCIR {
        let bytes = de_hex(hex);
        assert!(
            is_small_order_account_id(&bytes),
            "orden pequeño sin detectar: {hex}"
        );
        assert!(
            !is_strong_ed25519_key(&bytes),
            "llave débil aceptada como OIT: {hex}"
        );
    }
}

#[test]
fn una_llave_ordinaria_no_es_de_orden_pequeno() {
    let base = ED25519_BASEPOINT_COMPRESSED.to_bytes();
    assert!(!is_small_order_account_id(&base));
    assert!(is_strong_ed25519_key(&base));
}

#[test]
fn lo_que_no_es_un_punto_no_es_de_orden_pequeno() {
    // Una cuenta sr25519 no tiene por qué decodificar como Ed25519: eso no la hace débil.
    let mut vistos = 0;
    for y in 2u8..=255 {
        let mut bytes = [0u8; 32];
        bytes[0] = y;
        if CompressedEdwardsY(bytes).decompress().is_none() {
            vistos += 1;
            assert!(!is_small_order_account_id(&bytes), "y = {y}");
            assert!(!is_strong_ed25519_key(&bytes), "y = {y}");
        }
    }
    assert!(
        vistos > 0,
        "la prueba no encontró ningún y fuera de la curva"
    );
}
