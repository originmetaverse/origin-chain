//! # origin-chain-node
//!
//! Origin Chain node binary. **Scaffold v0.0.2** — full Substrate node service
//! lands Phase 1.6 of [Charon roadmap].
//!
//! [Charon roadmap]: https://git.originmetaverse.com/Origin_Metaverse/arkhe-origin-chain
//!
//! ## Target functionality (Phase 1.6)
//!
//! - Aura block production (4-second slots, PoA Phase 1)
//! - GRANDPA finality (separates production from confirmation)
//! - JSON-RPC endpoint (Substrate canonical: chain_getBlock, system_health, etc.)
//! - Telemetry (network health monitoring)
//! - Validator key management (Ed25519 session keys)
//! - CLI: dev mode, validator mode, archive mode
//!
//! ## Hardware target canonical (CHN-1)
//!
//! - **Minimum**: Raspberry Pi 5 + NVMe SSD (EmbeddedArm tier)
//! - **Recommended**: 4-8 cores >3.4GHz, 16-32GB RAM, 1Gbps high-availability
//! - **Uptime**: 99.9% required for validator selection per epoch (4h rotation)
//!
//! ## Smoldot light client
//!
//! Non-validator users embed Smoldot light client in `Origin World Navigator`
//! (<1% CPU). NOT this binary — light client is separate crate Phase 2+.

use origin_chain_runtime::RUNTIME_VERSION;

fn main() {
    // Scaffold v0.0.2 — full node service implementation lands Phase 1.6.
    println!("Origin Chain node — scaffold v0.0.2");
    println!("Runtime version: {RUNTIME_VERSION}");
    println!();
    println!("⚓ Not yet a real node. Phase 1.6 lands the Substrate service.");
    println!("   See: https://git.originmetaverse.com/Origin_Metaverse/arkhe-origin-chain");
    println!();
    println!("\"Todo valor pide un puente; toda identidad pide un testigo.\"");
    println!("                                                      — Charon ⚓");
}
