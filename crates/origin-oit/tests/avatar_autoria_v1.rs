//! Ata el vector ratificado de `origin-oit/avatar-autoria/v1` al verificador de la cadena.
//!
//! El vector lo generó Eunomia con Node (OpenSSL) y lo comprobó con Noble. Esta es otra
//! lectura, independiente de las dos: reconstruye los bytes firmados desde el cuerpo con su
//! propia canonicalización, recalcula la huella BLAKE3 del informe de Galatea, vuelve a
//! producir la firma con ed25519-dalek y la verifica con `verify_strict`, el mismo criterio
//! que aplica AgentIdentity.
//!
//! La forma ratificada: se firma `UTF8(dominio) || 0x00 || UTF8(JCS(cuerpo))`. El cuerpo
//! lleva los ocho campos de `entrar/v1` y dos más:
//! - `avatar_hash`: BLAKE3 de los bytes EXACTOS del informe, que debe venir ya canónico;
//! - `format`: el `formato` del informe (1), no la versión del cuerpo UBM (`cuerpo.format`).
//!
//! Firma la autoridad vigente de la identidad, no un equipo. La ventana es de 300 s como
//! mucho, con el reloj de quien emite el reto.
//!
//! Las huellas de los dos ficheros están fijadas: cambiar un byte del vector o del informe
//! exige cambiar estas constantes y volver a ratificar.

use ed25519_dalek::{Signature, Signer, SigningKey, VerifyingKey};
use origin_identity_core::{derive_birth_did, is_strong_ed25519_key};
use serde_json::Value;
use sha2::{Digest, Sha256};

const VECTOR: &str =
    include_str!("../../../docs/vectores/oit-v1/avatar-autoria-v1/avatar-autoria-v1.json");
const HUELLA: &str = "8380bbbce06d84507267d739e6c6d693d1774ed9a95b41b6003ae1466a722832";
const INFORME: &[u8] =
    include_bytes!("../../../docs/vectores/oit-v1/avatar-autoria-v1/informe-galatea.jcs");
const HUELLA_INFORME: &str = "1edd65874cb3408ff6f2b6fafd281fa4fdb1b2e2c21011f7bef502428555da19";
const ENTRAR: &str = include_str!("../../../docs/vectores/oit-v1/entrar-v1/entrar-v1.json");

const DOMINIO: &str = "origin-oit/avatar-autoria/v1";
const CAMPOS: [&str; 10] = [
    "aud",
    "avatar_hash",
    "did",
    "exp",
    "format",
    "generation",
    "iat",
    "nonce",
    "signer",
    "v",
];
const MAX_ENTERO: u64 = (1 << 53) - 1;
const MAX_INFORME: usize = 4096;
/// Semilla PÚBLICA de RFC 8032 §7.1, TEST 1: la misma con la que se generó el vector.
const SEMILLA_RFC8032: &str = "9d61b19deffd5a60ba844af492ec2cc44449c5697b326919703bac031cae7f60";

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

fn cadena(texto: &str, donde: &str) -> String {
    assert!(
        texto
            .bytes()
            .all(|c| (0x20..0x7f).contains(&c) && c != b'"' && c != b'\\'),
        "cadena fuera del perfil en {donde}"
    );
    format!("\"{texto}\"")
}

/// JCS del cuerpo firmado: claves ASCII en orden de bytes, cadenas ASCII sin escapes y
/// enteros seguros en decimal. Es todo lo que el perfil admite; lo demás se rechaza aquí.
fn jcs(cuerpo: &Value) -> String {
    let objeto = cuerpo.as_object().expect("el cuerpo es un objeto");
    let mut claves: Vec<&str> = objeto.keys().map(String::as_str).collect();
    claves.sort_unstable();
    assert_eq!(claves, CAMPOS, "los campos de avatar-autoria/v1");
    let pares: Vec<String> = claves
        .iter()
        .map(|clave| {
            let valor = match &objeto[*clave] {
                Value::String(texto) => cadena(texto, clave),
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

/// Forma canónica del INFORME de este vector: objetos con las claves ordenadas, sin
/// espacios, `null`, cadenas ASCII y números tal como los escribe serde_json. No es un JCS
/// general (no cubre los exponentes de ECMAScript): basta para decir que estos 426 bytes
/// ya vienen ordenados y compactos. El JCS completo lo prueban Galatea y el portal.
fn informe_canonico(valor: &Value, donde: &str) -> String {
    match valor {
        Value::Null => "null".to_owned(),
        Value::Number(numero) => numero.to_string(),
        Value::String(texto) => cadena(texto, donde),
        Value::Object(objeto) => {
            let mut claves: Vec<&str> = objeto.keys().map(String::as_str).collect();
            claves.sort_unstable();
            let pares: Vec<String> = claves
                .iter()
                .map(|clave| {
                    format!(
                        "{}:{}",
                        cadena(clave, donde),
                        informe_canonico(&objeto[*clave], clave)
                    )
                })
                .collect();
            format!("{{{}}}", pares.join(","))
        }
        otro => panic!("tipo fuera del informe en {donde}: {otro}"),
    }
}

fn mensaje_con(dominio: &str, cuerpo: &Value) -> Vec<u8> {
    let mut bytes = dominio.as_bytes().to_vec();
    bytes.push(0);
    bytes.extend_from_slice(jcs(cuerpo).as_bytes());
    bytes
}

fn mensaje(cuerpo: &Value) -> Vec<u8> {
    mensaje_con(DOMINIO, cuerpo)
}

fn firma_valida(firmante: &[u8; 32], bytes: &[u8], firma: &[u8; 64]) -> bool {
    is_strong_ed25519_key(firmante)
        && VerifyingKey::from_bytes(firmante).is_ok_and(|llave| {
            llave
                .verify_strict(bytes, &Signature::from_bytes(firma))
                .is_ok()
        })
}

fn vector() -> Value {
    let raiz: Value = serde_json::from_str(VECTOR).unwrap();
    assert_eq!(raiz["profile"], DOMINIO);
    raiz
}

#[test]
fn los_ficheros_son_los_ratificados() {
    let raiz = vector();
    assert_eq!(hex(&Sha256::digest(VECTOR.as_bytes())), HUELLA);
    assert_eq!(hex(&Sha256::digest(INFORME)), HUELLA_INFORME);
    assert_eq!(raiz["report_sha256"], HUELLA_INFORME);
    assert_eq!(raiz["report_length"], INFORME.len());
    assert_eq!(INFORME.len(), 426);
}

#[test]
fn los_bytes_firmados_salen_del_cuerpo() {
    let raiz = vector();
    let cuerpo = &raiz["body"];
    assert_eq!(jcs(cuerpo), raiz["jcs"].as_str().unwrap());
    assert_eq!(hex(&mensaje(cuerpo)), raiz["message_hex"].as_str().unwrap());
}

#[test]
fn la_huella_es_el_blake3_del_informe_exacto_y_el_formato_es_el_del_informe() {
    let raiz = vector();
    let cuerpo = &raiz["body"];
    assert_eq!(
        blake3::hash(INFORME).to_hex().as_str(),
        cuerpo["avatar_hash"].as_str().unwrap()
    );

    // El informe viene ya canónico: volver a escribirlo da los mismos bytes.
    assert!(INFORME.len() <= MAX_INFORME);
    let informe: Value = serde_json::from_slice(INFORME).unwrap();
    assert_eq!(informe_canonico(&informe, "informe").as_bytes(), INFORME);
    // Y esa comprobación sabe decir que no: las mismas claves en otro orden no pasan.
    let desordenado = br#"{"formato":1,"cuerpo":{"format":5}}"#;
    let valor: Value = serde_json::from_slice(desordenado).unwrap();
    assert_ne!(
        informe_canonico(&valor, "informe").as_bytes(),
        desordenado.as_slice()
    );
    // El mismo avatar escrito con otra sangría es otro fichero y otra huella.
    let con_sangria = serde_json::to_vec_pretty(&informe).unwrap();
    assert_ne!(
        blake3::hash(&con_sangria).to_hex().as_str(),
        cuerpo["avatar_hash"].as_str().unwrap()
    );

    // `format` es la versión del informe; la del cuerpo UBM es otra y no vale aquí.
    assert_eq!(informe["formato"], 1);
    assert_eq!(cuerpo["format"], informe["formato"]);
    assert_ne!(cuerpo["format"], informe["cuerpo"]["format"]);
}

#[test]
fn la_firma_vale_con_el_verificador_de_la_cadena_y_cada_campo_la_ata() {
    let raiz = vector();
    let cuerpo = &raiz["body"];
    let firmante: [u8; 32] = de_hex(cuerpo["signer"].as_str().unwrap());
    let firma: [u8; 64] = de_hex(raiz["signature_hex"].as_str().unwrap());
    assert!(
        firma_valida(&firmante, &mensaje(cuerpo), &firma),
        "la firma ratificada no verifica"
    );

    // Ed25519 es determinista: dalek, con la semilla pública del vector, da la misma firma.
    let llave = SigningKey::from_bytes(&de_hex(SEMILLA_RFC8032));
    assert_eq!(llave.verifying_key().to_bytes(), firmante);
    assert_eq!(llave.sign(&mensaje(cuerpo)).to_bytes(), firma);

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
        assert_ne!(mensaje(&alterado), mensaje(cuerpo), "{campo}");
        assert!(
            !firma_valida(&firmante, &mensaje(&alterado), &firma),
            "la firma sigue valiendo tras cambiar {campo}"
        );
    }

    // El mismo cuerpo bajo otro dominio tampoco vale, y una firma hecha para entrar
    // no sirve de autoría.
    for otro in ["origin-oit/entrar/v1", "origin-oit/vincular-agi/v1"] {
        assert!(
            !firma_valida(&firmante, &mensaje_con(otro, cuerpo), &firma),
            "vale bajo {otro}"
        );
        let firma_de_otro = llave.sign(&mensaje_con(otro, cuerpo)).to_bytes();
        assert!(
            !firma_valida(&firmante, &mensaje(cuerpo), &firma_de_otro),
            "una firma de {otro} vale como autoría"
        );
    }
}

#[test]
fn firma_la_autoridad_vigente_de_la_persona_del_corpus_de_entrada() {
    let raiz = vector();
    let cuerpo = &raiz["body"];
    assert_eq!(cuerpo["v"], 1);

    let (iat, exp) = (
        cuerpo["iat"].as_u64().unwrap(),
        cuerpo["exp"].as_u64().unwrap(),
    );
    assert!(exp > iat && exp - iat <= 300, "la ventana pasa de 300 s");

    let origen = cuerpo["aud"].as_str().unwrap();
    let resto = origen
        .strip_prefix("https://")
        .expect("aud es un origen HTTPS");
    assert!(
        !resto.is_empty() && !resto.contains(['/', '@', '*', '?', '#']),
        "aud lleva ruta, credenciales o comodín"
    );
    let _: [u8; 32] = de_hex(cuerpo["nonce"].as_str().unwrap());
    let _: [u8; 32] = de_hex(cuerpo["avatar_hash"].as_str().unwrap());

    // La identidad es la persona del corpus ratificado de entrar/v1.
    let entrar: Value = serde_json::from_str(ENTRAR).unwrap();
    let estado = entrar["examples"]
        .as_array()
        .unwrap()
        .iter()
        .map(|ejemplo| &ejemplo["state"])
        .find(|estado| estado["kind"] == "persona")
        .expect("el corpus de entrada trae una persona");
    let nacimiento: [u8; 32] = de_hex(estado["birth_key"].as_str().unwrap());
    assert_eq!(
        hex(&derive_birth_did(&nacimiento)),
        cuerpo["did"].as_str().unwrap()
    );
    assert_eq!(cuerpo["did"], estado["did"]);
    assert_eq!(cuerpo["generation"], estado["generation"]);

    // Firma la autoridad, no un equipo: para entrar basta un equipo, para la autoría no.
    assert_eq!(cuerpo["signer"], estado["authority"]);
    let equipos = estado["devices"].as_array().unwrap();
    assert!(!equipos.is_empty());
    assert!(
        equipos.iter().all(|equipo| *equipo != cuerpo["signer"]),
        "el vector de autoría lo firma un equipo"
    );
}
