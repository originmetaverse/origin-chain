//! Ata los vectores ratificados de `origin-oit/entrar/v1` al verificador de la cadena.
//!
//! Los vectores los generó Eunomia con Python y OpenSSL, y los comprobó con Noble.
//! Esta es la tercera lectura, independiente de las dos: reconstruye los bytes desde el
//! cuerpo con su propia canonicalización, y verifica la firma con `verify_strict` de
//! ed25519-dalek, el mismo criterio que aplica AgentIdentity.
//!
//! La forma ratificada (decisión §8, 18-nov-2026): se firma
//! `UTF8(dominio) || 0x00 || UTF8(JCS(cuerpo))`.
//!
//! La huella del fichero está fijada: cambiar un byte de los vectores congelados exige
//! cambiar también esta constante y volver a ratificar.

use ed25519_dalek::{Signature, VerifyingKey};
use origin_identity_core::{derive_birth_did, is_strong_ed25519_key};
use serde_json::Value;
use sha2::{Digest, Sha256};

const VECTORES: &str = include_str!("../../../docs/vectores/oit-v1/entrar-v1/entrar-v1.json");
const HUELLA: &str = "5cf0e181e8fb8c143e787dc850aca04a65aa7ae3ddb868b00f130e3ce7bfcbd5";
const DOMINIO: &str = "origin-oit/entrar/v1";
const CAMPOS: [&str; 8] = [
    "aud",
    "did",
    "exp",
    "generation",
    "iat",
    "nonce",
    "signer",
    "v",
];
const MAX_ENTERO: u64 = (1 << 53) - 1;

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|byte| format!("{byte:02x}")).collect()
}

fn de_hex<const N: usize>(texto: &str) -> [u8; N] {
    assert_eq!(texto.len(), 2 * N, "longitud de {texto}");
    assert!(
        texto
            .bytes()
            .all(|c| matches!(c, b'0'..=b'9' | b'a'..=b'f')),
        "hex en minúscula: {texto}"
    );
    let mut salida = [0u8; N];
    for (i, byte) in salida.iter_mut().enumerate() {
        *byte = u8::from_str_radix(&texto[2 * i..2 * i + 2], 16).unwrap();
    }
    salida
}

/// JCS del perfil: claves ASCII en orden de bytes, cadenas ASCII sin escapes y enteros
/// seguros en decimal. Es todo lo que el perfil admite; lo demás se rechaza aquí.
fn jcs(cuerpo: &Value) -> String {
    let objeto = cuerpo.as_object().expect("el cuerpo es un objeto");
    let mut claves: Vec<&str> = objeto.keys().map(String::as_str).collect();
    claves.sort_unstable();
    assert_eq!(claves, CAMPOS, "los campos de entrar/v1");
    let pares: Vec<String> = claves
        .iter()
        .map(|clave| {
            let valor = match &objeto[*clave] {
                Value::String(texto) => {
                    assert!(
                        texto
                            .bytes()
                            .all(|c| (0x20..0x7f).contains(&c) && c != b'"' && c != b'\\'),
                        "cadena fuera del perfil en {clave}"
                    );
                    format!("\"{texto}\"")
                }
                Value::Number(numero) => {
                    let entero = numero.as_u64().expect("entero sin signo");
                    assert!(entero <= MAX_ENTERO, "entero fuera de 0..2^53-1 en {clave}");
                    entero.to_string()
                }
                otro => panic!("tipo fuera del perfil en {clave}: {otro}"),
            };
            format!("\"{clave}\":{valor}")
        })
        .collect();
    format!("{{{}}}", pares.join(","))
}

fn mensaje(cuerpo: &Value) -> Vec<u8> {
    let mut bytes = DOMINIO.as_bytes().to_vec();
    bytes.push(0);
    bytes.extend_from_slice(jcs(cuerpo).as_bytes());
    bytes
}

fn firma_valida(firmante: &[u8; 32], bytes: &[u8], firma: &[u8; 64]) -> bool {
    is_strong_ed25519_key(firmante)
        && VerifyingKey::from_bytes(firmante).is_ok_and(|llave| {
            llave
                .verify_strict(bytes, &Signature::from_bytes(firma))
                .is_ok()
        })
}

fn ejemplos() -> Vec<Value> {
    let raiz: Value = serde_json::from_str(VECTORES).unwrap();
    assert_eq!(raiz["profile"], DOMINIO);
    raiz["examples"].as_array().unwrap().clone()
}

#[test]
fn los_vectores_son_los_ratificados() {
    assert_eq!(hex(&Sha256::digest(VECTORES.as_bytes())), HUELLA);
    let tipos: Vec<String> = ejemplos()
        .iter()
        .map(|e| e["state"]["kind"].as_str().unwrap().to_owned())
        .collect();
    assert_eq!(tipos, ["persona", "agi"]);
}

#[test]
fn los_bytes_firmados_salen_del_cuerpo() {
    for ejemplo in ejemplos() {
        let cuerpo = &ejemplo["body"];
        assert_eq!(jcs(cuerpo), ejemplo["jcs"].as_str().unwrap());
        assert_eq!(
            hex(&mensaje(cuerpo)),
            ejemplo["message_hex"].as_str().unwrap()
        );
    }
}

#[test]
fn la_firma_vale_con_el_verificador_de_la_cadena_y_cada_campo_la_ata() {
    for ejemplo in ejemplos() {
        let cuerpo = &ejemplo["body"];
        let tipo = ejemplo["state"]["kind"].as_str().unwrap();
        let firmante: [u8; 32] = de_hex(cuerpo["signer"].as_str().unwrap());
        let firma: [u8; 64] = de_hex(ejemplo["signature_hex"].as_str().unwrap());
        assert!(
            firma_valida(&firmante, &mensaje(cuerpo), &firma),
            "{tipo}: la firma ratificada no verifica"
        );

        // Cambiar cualquier campo, uno a uno, invalida la firma.
        for campo in CAMPOS {
            if campo == "v" {
                continue; // el perfil sólo admite v = 1; se comprueba aparte
            }
            let mut alterado = cuerpo.clone();
            alterado[campo] = match &cuerpo[campo] {
                Value::Number(numero) => Value::from(numero.as_u64().unwrap() + 1),
                Value::String(texto) if campo == "aud" => Value::from(format!("{texto}x")),
                Value::String(texto) => {
                    let ultimo = if texto.ends_with('0') { '1' } else { '0' };
                    Value::from(format!("{}{ultimo}", &texto[..texto.len() - 1]))
                }
                _ => unreachable!(),
            };
            assert_ne!(mensaje(&alterado), mensaje(cuerpo), "{tipo}: {campo}");
            assert!(
                !firma_valida(&firmante, &mensaje(&alterado), &firma),
                "{tipo}: la firma sigue valiendo tras cambiar {campo}"
            );
        }

        // Otro dominio con el mismo cuerpo tampoco vale.
        let mut otro = b"origin-oit/emparejar/v1\0".to_vec();
        otro.extend_from_slice(jcs(cuerpo).as_bytes());
        assert!(!firma_valida(&firmante, &otro, &firma), "{tipo}: dominio");
    }
}

#[test]
fn el_estado_de_cada_ejemplo_es_coherente_con_el_perfil() {
    for ejemplo in ejemplos() {
        let (cuerpo, estado) = (&ejemplo["body"], &ejemplo["state"]);
        let tipo = estado["kind"].as_str().unwrap();
        assert_eq!(cuerpo["v"], 1, "{tipo}");

        let (iat, exp) = (
            cuerpo["iat"].as_u64().unwrap(),
            cuerpo["exp"].as_u64().unwrap(),
        );
        assert!(
            exp > iat && exp - iat <= 300,
            "{tipo}: la ventana pasa de 300 s"
        );

        let origen = cuerpo["aud"].as_str().unwrap();
        let resto = origen
            .strip_prefix("https://")
            .expect("aud es un origen HTTPS");
        assert!(
            !resto.is_empty() && !resto.contains(['/', '@', '*', '?', '#']),
            "{tipo}: aud lleva ruta, credenciales o comodín"
        );
        let _: [u8; 32] = de_hex(cuerpo["nonce"].as_str().unwrap());

        // El DID es siempre el de nacimiento, también después de rotar la llave.
        let nacimiento: [u8; 32] = de_hex(estado["birth_key"].as_str().unwrap());
        assert_eq!(
            hex(&derive_birth_did(&nacimiento)),
            cuerpo["did"].as_str().unwrap(),
            "{tipo}"
        );
        assert_eq!(cuerpo["did"], estado["did"], "{tipo}");
        assert_eq!(cuerpo["generation"], estado["generation"], "{tipo}");

        let firmante = cuerpo["signer"].as_str().unwrap();
        let autoridad = estado["authority"].as_str().unwrap();
        let equipos = estado["devices"].as_array().unwrap();
        match tipo {
            // Una persona entra con un equipo autorizado vigente.
            "persona" => assert!(
                equipos.iter().any(|e| e == firmante),
                "equipo no autorizado"
            ),
            // Una AGI entra con su llave vigente, que ya no es la de nacimiento.
            "agi" => {
                assert_eq!(firmante, autoridad);
                assert_ne!(firmante, estado["birth_key"].as_str().unwrap());
                assert!(equipos.is_empty());
            }
            otro => panic!("tipo de identidad desconocido: {otro}"),
        }
    }
}
