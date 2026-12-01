//! WASM memory exchange for @origin/oit. The module has no host imports.
//!
//! The JS wrapper owns the instance. It writes the input into a single buffer
//! between calls, reads the result synchronously and clears the buffer before
//! returning. Rust keeps ownership throughout and accepts no host pointers.

use std::cell::RefCell;
use std::ptr;

use zeroize::{Zeroize, Zeroizing};

use crate::{import_mnemonic, new_mnemonic, ImportError};

mod avatar;

const ENTROPY_SIZE: usize = 32;
const RESULT_CAPACITY: usize = 512;
const INVALID_MNEMONIC: i32 = -1;
const INVALID_DERIVED_KEY: i32 = -2;
const INVALID_ENTROPY: i32 = -3;

thread_local! {
    static BUFFER: RefCell<Zeroizing<Vec<u8>>> = RefCell::new(Zeroizing::new(Vec::new()));
}

// SAFETY: These five symbols are unique to this wasm32 ABI in the final module.
// Only the export attributes need the unsafe-code exemption.
#[allow(unsafe_code)]
#[unsafe(no_mangle)]
extern "C" fn oit_prepare(input_size: usize) -> *mut u8 {
    BUFFER.with_borrow_mut(|buffer| {
        buffer.zeroize();
        // Reserve both the input and maximum result to keep the address stable
        // while a command replaces the input with its output.
        if buffer
            .try_reserve_exact(input_size.max(RESULT_CAPACITY))
            .is_err()
        {
            return ptr::null_mut();
        }
        buffer.resize(input_size, 0);
        buffer.as_mut_ptr()
    })
}

#[allow(unsafe_code)]
#[unsafe(no_mangle)]
extern "C" fn oit_generate() -> i32 {
    BUFFER.with_borrow_mut(|buffer| {
        let Ok(entropy) = <&[u8; ENTROPY_SIZE]>::try_from(buffer.as_slice()) else {
            buffer.zeroize();
            return INVALID_ENTROPY;
        };
        if entropy.iter().all(|&byte| byte == 0) {
            buffer.zeroize();
            return INVALID_ENTROPY;
        }
        let phrase = new_mnemonic(entropy);
        buffer.zeroize();
        buffer.extend_from_slice(phrase.as_bytes());
        buffer.len() as i32
    })
}

#[allow(unsafe_code)]
#[unsafe(no_mangle)]
extern "C" fn oit_inspect() -> i32 {
    BUFFER.with_borrow_mut(|buffer| {
        let imported = std::str::from_utf8(buffer.as_slice())
            .map_err(|_| ImportError::InvalidMnemonic)
            .and_then(import_mnemonic);
        buffer.zeroize();
        let public = match imported {
            Ok(identity) => identity.public(),
            Err(ImportError::InvalidMnemonic) => return INVALID_MNEMONIC,
            Err(ImportError::InvalidDerivedKey) => return INVALID_DERIVED_KEY,
        };
        buffer.extend_from_slice(public.oit.portal_address().as_bytes());
        buffer.extend_from_slice(public.birth_did.as_bytes());
        buffer.extend_from_slice(public.value_account.as_bytes());
        buffer.len() as i32
    })
}

#[allow(unsafe_code)]
#[unsafe(no_mangle)]
extern "C" fn oit_sign_avatar() -> i32 {
    BUFFER.with_borrow_mut(|buffer| {
        let result = avatar::sign_avatar(buffer.as_slice());
        buffer.zeroize();
        match result {
            Ok(signature) => {
                buffer.extend_from_slice(&signature);
                signature.len() as i32
            }
            Err(code) => code,
        }
    })
}

#[allow(unsafe_code)]
#[unsafe(no_mangle)]
extern "C" fn oit_clear() {
    BUFFER.with_borrow_mut(|buffer| buffer.zeroize());
}
