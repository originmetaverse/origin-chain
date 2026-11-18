use wasm_bindgen::prelude::*;

use crate::{import_mnemonic, new_mnemonic, PublicIdentity};

#[wasm_bindgen]
pub struct OitPublicIdentity(PublicIdentity);

#[wasm_bindgen]
impl OitPublicIdentity {
    #[wasm_bindgen(getter, js_name = portalAddress)]
    pub fn portal_address(&self) -> String {
        self.0.oit.portal_address()
    }

    #[wasm_bindgen(getter, js_name = birthDid)]
    pub fn birth_did(&self) -> Vec<u8> {
        self.0.birth_did.as_bytes().to_vec()
    }

    #[wasm_bindgen(getter, js_name = valueAccount)]
    pub fn value_account(&self) -> Vec<u8> {
        self.0.value_account.as_bytes().to_vec()
    }
}

/// Punto de entrada del origen de identidad. Devuelve sólo datos públicos.
#[wasm_bindgen(js_name = inspectMnemonic)]
pub fn inspect_mnemonic(phrase: &str) -> Result<OitPublicIdentity, JsError> {
    let imported = import_mnemonic(phrase).map_err(|_| JsError::new("invalid OIT import"))?;
    Ok(OitPublicIdentity(imported.public()))
}

/// El origen de identidad suministra los bytes de Web Crypto.
#[wasm_bindgen(js_name = generateMnemonic)]
pub fn generate_mnemonic(entropy: &[u8]) -> Result<String, JsError> {
    let entropy: &[u8; 32] = entropy
        .try_into()
        .map_err(|_| JsError::new("OIT generation requires 32 bytes of entropy"))?;
    Ok(new_mnemonic(entropy).to_string())
}
