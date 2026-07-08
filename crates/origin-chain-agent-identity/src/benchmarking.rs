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
use frame_system::RawOrigin;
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

    impl_benchmark_test_suite!(Pallet, crate::mock::new_test_ext(), crate::mock::Test);
}
