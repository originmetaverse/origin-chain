//! # Benchmarks para `pallet-agent-identity` (FRAME v2)
//!
//! Fuente de verdad de la forma del weight de `register_agent_did`. Verificado por
//! `impl_benchmark_test_suite!` en el mock (`cargo test -p origin-chain-agent-identity
//! --features runtime-benchmarks`). Números canónicos gated por HW/omni-bencher
//! (ver `weights.rs` §Estado).
//!
//! ## Sin firmar en no_std (mismo patrón que provenance)
//!
//! `register_agent_did` verifica una firma Ed25519 de binding sobre
//! `AGENT_DID_REGISTER_DOMAIN || who.encode()`. El benchmark no puede firmar en
//! no_std, así que usa un **golden vector determinista**: caller fijo `[1u8;32]`
//! (= `alice_account` del mock), keypair seed `[0x11;32]` (= `alice_pair`), y la
//! firma precomputada de ese par sobre el mensaje de ESE caller. Como el mensaje
//! depende de `who`, el caller DEBE ser exactamente `[1u8;32]`.

#![cfg(feature = "runtime-benchmarks")]

use super::*;
use frame_benchmarking::v2::*;
use frame_support::pallet_prelude::Decode;
use frame_system::pallet_prelude::BlockNumberFor;
use frame_system::RawOrigin;
use sp_runtime::traits::Zero;
// `AgentKind` llega vía `super::*` (re-exportado en el crate root).

use alloc::vec::Vec;

/// Caller golden: `alice_account` del mock = `AccountId32::new([1u8;32])`.
const CALLER: [u8; 32] = [1u8; 32];
/// Pubkey golden: `alice_pair` (seed `[0x11;32]`).
const BENCH_PUBKEY: &str = "d04ab232742bb4ab3a1368bd4615e4e6d0224ab71a016baf8520a332c9778737";
/// Firma golden: `alice_pair` sobre `AGENT_DID_REGISTER_DOMAIN || [1u8;32].encode()`.
const BENCH_SIG: &str = "9f593fc1941f09b36b41f9001a9da9ecde506edd08627a35e571c0c9994c2dccbd9e44b371751fdbed85f7bc0ce0c011653b2e5304ac96da5a948c63557c0b04";

fn hexval(c: u8) -> u8 {
    match c {
        b'0'..=b'9' => c - b'0',
        b'a'..=b'f' => c - b'a' + 10,
        b'A'..=b'F' => c - b'A' + 10,
        _ => 0,
    }
}

fn unhex(s: &str) -> Vec<u8> {
    let bytes = s.as_bytes();
    let mut out = Vec::with_capacity(bytes.len() / 2);
    let mut i = 0;
    while i + 1 < bytes.len() {
        out.push((hexval(bytes[i]) << 4) | hexval(bytes[i + 1]));
        i += 2;
    }
    out
}

fn to_32(s: &str) -> [u8; 32] {
    let v = unhex(s);
    let mut out = [0u8; 32];
    out.copy_from_slice(&v[..32]);
    out
}

fn to_64(s: &str) -> [u8; 64] {
    let v = unhex(s);
    let mut out = [0u8; 64];
    out.copy_from_slice(&v[..64]);
    out
}

#[benchmarks]
mod benchmarks {
    use super::*;

    #[benchmark]
    fn register_agent_did() {
        // Caller EXACTO `[1u8;32]` para que el mensaje firmado coincida.
        // Asume `T::AccountId = AccountId32` (mock + runtime real).
        let who: T::AccountId =
            Decode::decode(&mut &CALLER[..]).expect("AccountId32 decodes from 32 bytes");
        let pubkey = to_32(BENCH_PUBKEY);
        let signature = to_64(BENCH_SIG);
        let co_authors: Vec<[u8; 32]> = Vec::new();

        #[extrinsic_call]
        register_agent_did(
            RawOrigin::Signed(who.clone()),
            pubkey,
            AgentKind::Human,
            co_authors,
            signature,
        );

        // Post-estado: la identidad quedó registrada para el caller.
        assert!(Identities::<T>::contains_key(&who));
    }

    /// Rotación ALICE→DAVE con las dos firmas dorados (`crate::benchmark_golden`).
    ///
    /// Mide el camino FELIZ completo: dos verificaciones Ed25519 y las cuatro
    /// escrituras. Si las firmas quedaran viejas, la primera verificación fallaría y
    /// el benchmark mediría el error temprano — por eso el assert del final, y por
    /// eso un test fija los vectores contra el builder del mensaje.
    #[benchmark]
    fn rotate_agent_key() {
        let who: T::AccountId =
            Decode::decode(&mut &CALLER[..]).expect("AccountId32 decodes from 32 bytes");
        // El mensaje de rotación lleva el génesis (anti-replay entre cadenas). Las firmas
        // doradas se calcularon con `0xAB×32`, el mismo valor que siembra el mock; en el
        // runtime real `block_hash(0)` es otro, así que hay que sembrarlo aquí.
        //
        // Sin esta línea el benchmark pasaba en el mock y FALLABA en el WASM real con
        // `InvalidCurrentKeySignature`: lo cazó el bencher en el primer intento de medir
        // RV14. Si no fallara ruidoso, habría medido el camino de error y producido un
        // peso falso — por eso el assert del final existe.
        let genesis: T::Hash =
            Decode::decode(&mut &[0xABu8; 32][..]).expect("H256 decodes from 32 bytes");
        frame_system::BlockHash::<T>::insert(BlockNumberFor::<T>::zero(), genesis);
        // Precondición: ALICE registrada con su llave de nacimiento.
        Pallet::<T>::register_agent_did(
            RawOrigin::Signed(who.clone()).into(),
            to_32(BENCH_PUBKEY),
            AgentKind::Human,
            Vec::new(),
            to_64(BENCH_SIG),
        )
        .expect("registro dorado válido");

        let new_key = to_32(crate::benchmark_golden::ROT_DAVE_PUBKEY);
        let sig_current = to_64(crate::benchmark_golden::ROT_SIG_CURRENT);
        let sig_new = to_64(crate::benchmark_golden::ROT_SIG_NEW);

        #[extrinsic_call]
        rotate_agent_key(
            RawOrigin::Signed(who.clone()),
            new_key,
            sig_current,
            sig_new,
        );

        // Si esto falla, se midió el camino de error y el peso es falso.
        let did = crate::derive_did(&to_32(BENCH_PUBKEY));
        assert_eq!(CurrentKey::<T>::get(did), Some(new_key));
    }

    impl_benchmark_test_suite!(Pallet, crate::mock::new_test_ext(), crate::mock::Test);
}
