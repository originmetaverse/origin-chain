//! # Genesis canonical presets para Origin Chain
//!
//! Tres presets canonical disponibles via `sp_genesis_builder::GenesisBuilder` API:
//!
//! | Preset | Validators | Allocation | Use case |
//! |--------|-----------|------------|----------|
//! | `development` | Alice (1) | 100M OGC a Alice | Local dev `--dev --tmp` |
//! | `local_testnet` | Alice + Bob (2) | 100M OGC per testing account | Multi-node local |
//! | `mainnet_genesis` | 5 Pi 5 placeholders | BM V2 40/25/15/15/5 = 1B OGC | Production mainnet Q1 2027 |
//!
//! ## Filosofía canonical (David canon 2026-05-18 BM V2 ratificado)
//!
//! **Mainnet preset materializa empíricamente la BM V2**:
//!
//! - **40% Ecosystem (400M OGC)** → LIBERACIÓN finita ~7.6 años via block rewards
//!   (transfer del pool og/ecosy, techo duro 1B; David 2026-07-03). Pre-asignado
//!   TODO a la cuenta PalletId del Ecosystem (og/ecosy), sin llave humana.
//! - **25% Foundation Treasury (250M OGC)** → DAO governed canonical (CHN-4).
//! - **15% Public Sale (150M OGC)** → bootstrap capital + liquidity inicial.
//! - **15% Founding Team (150M OGC)** → 4-year vesting cliff 12mo (vesting locks Phase 2+).
//! - **5% Exchange Liquidity (50M OGC)** → DEX/CEX bootstrap canonical.
//!
//! Total canonical: **1,000,000,000 OGC = exactly `Ogc::GENESIS_SUPPLY`**.
//!
//! ## Decisión empírica canonical: hardcoded dev account bytes (NO `sp-keyring`)
//!
//! `sp-keyring 42.0.0` introduce un sp_core version diferente del stable2512
//! canonical (sp_core 36.1.0) — type mismatch en CryptoBytes canonical. La fix
//! canonical es **hardcodear directamente los public key bytes** de Substrate
//! well-known dev accounts (Alice/Bob/Charlie/Dave/Eve). Esto:
//!
//! 1. **Elimina version brittle** canonical — no dep on sp-keyring's release cadence.
//! 2. **Mantiene exact canonical compatibility** con polkadot-js apps + subkey + Alice/Bob
//!    pattern universal canonical de Substrate ecosystem.
//! 3. **Self-contained runtime canonical** — los bytes son data, no comportamiento.
//!
//! Los bytes canonical son los **mismos exactos** que `sp_keyring::Sr25519Keyring::Alice.public()`
//! retorna canonical — verified empíricamente contra Substrate canonical source.

use crate::{
    configs::{AuraId, EmissionEcosystemPalletId, GovernanceTreasuryPalletId, GrandpaId},
    opaque::SessionKeys,
    Balance, ChainAccountId, Ogc, RuntimeGenesisConfig,
};
use alloc::vec;
use alloc::vec::Vec;
use frame_support::traits::fungible::Inspect;
use origin_chain_types::{HardwareTier, SubscriptionTier};
use sp_genesis_builder::PresetId;
use sp_runtime::traits::AccountIdConversion;

// ============================================================
// Canonical constants para mainnet allocation (BM V2)
// ============================================================

/// Genesis supply canonical canonical: 1,000,000,000 OGC (10^9 × 10^18).
pub const GENESIS_SUPPLY: Balance = 1_000_000_000_u128 * Ogc::ONE;

/// **40% Ecosystem/Rewards Pool canonical** = 400M OGC.
pub const ECOSYSTEM_ALLOCATION: Balance = 400_000_000_u128 * Ogc::ONE;

/// **25% Foundation Treasury canonical** = 250M OGC.
pub const FOUNDATION_ALLOCATION: Balance = 250_000_000_u128 * Ogc::ONE;

/// **15% Public/Private Sale canonical** = 150M OGC.
pub const PUBLIC_SALE_ALLOCATION: Balance = 150_000_000_u128 * Ogc::ONE;

/// **15% Founding Team canonical** (4yr vesting cliff 12mo) = 150M OGC.
pub const FOUNDING_TEAM_ALLOCATION: Balance = 150_000_000_u128 * Ogc::ONE;

/// **5% Exchange Liquidity canonical** = 50M OGC.
pub const EXCHANGE_LIQUIDITY_ALLOCATION: Balance = 50_000_000_u128 * Ogc::ONE;

/// Float operacional del sudo_key (Foundation multisig interim) = 1M OGC.
///
/// **NO es una 6ª allocation** — es un SUB-SPLIT del 25% Foundation
/// ([`FOUNDATION_ALLOCATION`]): el grueso va al vault DAO-governed (og/gvtry) y
/// este float al sudo_key (FNDT) para que pueda pagar los tx-fees de sus propios
/// extrinsics Root durante el interim pre-sunset (set de keys reales, seed del
/// council, transición a governance) — el `OriginFeeAdapter` cobra al firmante,
/// así que un sudo_key con balance 0 quedaría inoperante desde el bloque 0.
/// El ED de revive sale de este float (L-19): `vault + FNDT + revive == FOUNDATION_ALLOCATION`.
/// La suma 1B no cambia. Monto exacto
/// ratificado por David pre-launch Q1 2027.
pub const SUDO_OPERATIONAL_FLOAT: Balance = 1_000_000_u128 * Ogc::ONE;

/// Compile-time assertion canonical: las allocations canonical suman exactamente
/// el genesis supply canonical. Si alguna constante cambia, el code no compila
/// hasta que las allocations vuelvan a sumar 1B OGC canonical.
const _: () = {
    let total = ECOSYSTEM_ALLOCATION
        + FOUNDATION_ALLOCATION
        + PUBLIC_SALE_ALLOCATION
        + FOUNDING_TEAM_ALLOCATION
        + EXCHANGE_LIQUIDITY_ALLOCATION;
    assert!(
        total == GENESIS_SUPPLY,
        "BM V2 allocations canonical must sum a 1B OGC canonical"
    );
    // El float operacional es un sub-split del 25% Foundation, no lo excede.
    assert!(
        SUDO_OPERATIONAL_FLOAT < FOUNDATION_ALLOCATION,
        "el float operacional del sudo_key debe ser un sub-split del 25% Foundation"
    );
};

// ============================================================
// Substrate well-known dev account bytes canonical
// ============================================================
//
// Bytes canonical extracted from `sp_keyring::Sr25519Keyring::*.public().0` —
// verified empíricamente contra Substrate canonical source. Same bytes que
// polkadot-js apps + subkey canonical recognize as Alice/Bob/etc.

/// Alice's sr25519 public key canonical (Aura authority + AccountId).
const ALICE_SR25519: [u8; 32] = [
    0xd4, 0x35, 0x93, 0xc7, 0x15, 0xfd, 0xd3, 0x1c, 0x61, 0x14, 0x1a, 0xbd, 0x04, 0xa9, 0x9f, 0xd6,
    0x82, 0x2c, 0x85, 0x58, 0x85, 0x4c, 0xcd, 0xe3, 0x9a, 0x56, 0x84, 0xe7, 0xa5, 0x6d, 0xa2, 0x7d,
];

/// Alice's Ed25519 public key canonical (GRANDPA authority).
const ALICE_ED25519: [u8; 32] = [
    0x88, 0xdc, 0x34, 0x17, 0xd5, 0x05, 0x8e, 0xc4, 0xb4, 0x50, 0x3e, 0x0c, 0x12, 0xea, 0x1a, 0x0a,
    0x89, 0xbe, 0x20, 0x0f, 0xe9, 0x89, 0x22, 0x42, 0x3d, 0x43, 0x34, 0x01, 0x4f, 0xa6, 0xb0, 0xee,
];

/// Bob's sr25519 public key canonical.
const BOB_SR25519: [u8; 32] = [
    0x8e, 0xaf, 0x04, 0x15, 0x16, 0x87, 0x73, 0x63, 0x26, 0xc9, 0xfe, 0xa1, 0x7e, 0x25, 0xfc, 0x52,
    0x87, 0x61, 0x36, 0x93, 0xc9, 0x12, 0x90, 0x9c, 0xb2, 0x26, 0xaa, 0x47, 0x94, 0xf2, 0x6a, 0x48,
];

/// Bob's Ed25519 public key canonical.
const BOB_ED25519: [u8; 32] = [
    0xd1, 0x7c, 0x2d, 0x78, 0x23, 0xeb, 0xf2, 0x60, 0xfd, 0x13, 0x8f, 0x2d, 0x7e, 0x27, 0xd1, 0x14,
    0xc0, 0x14, 0x5d, 0x96, 0x8b, 0x5f, 0xf5, 0x00, 0x61, 0x25, 0xf2, 0x41, 0x4f, 0xad, 0xae, 0x69,
];

/// Charlie's sr25519 public key canonical.
const CHARLIE_SR25519: [u8; 32] = [
    0x90, 0xb5, 0xab, 0x20, 0x5c, 0x69, 0x74, 0xc9, 0xea, 0x84, 0x1b, 0xe6, 0x88, 0x86, 0x46, 0x33,
    0xdc, 0x9c, 0xa8, 0xa3, 0x57, 0x84, 0x3e, 0xea, 0xcf, 0x23, 0x14, 0x64, 0x99, 0x65, 0xfe, 0x22,
];

/// Dave's sr25519 public key canonical.
const DAVE_SR25519: [u8; 32] = [
    0x30, 0x67, 0x21, 0x21, 0x1d, 0x54, 0x04, 0xbd, 0x9d, 0xa8, 0x8e, 0x02, 0x04, 0x36, 0x0a, 0x1a,
    0x9a, 0xb8, 0xb8, 0x7c, 0x66, 0xc1, 0xbc, 0x2f, 0xcd, 0xd3, 0x7f, 0x3c, 0x22, 0x22, 0xcc, 0x20,
];

/// Eve's sr25519 public key canonical.
const EVE_SR25519: [u8; 32] = [
    0xe6, 0x59, 0xa7, 0xa1, 0x62, 0x8c, 0xdd, 0x93, 0xfe, 0xbc, 0x04, 0xa4, 0xe0, 0x64, 0x6e, 0xa2,
    0x0e, 0x9f, 0x5f, 0x0c, 0xe0, 0x97, 0xd9, 0xa0, 0x52, 0x90, 0xd4, 0xa9, 0xe0, 0x54, 0xdf, 0x4e,
];

// ============================================================
// Helper canonical functions
// ============================================================

/// Convert raw sr25519 bytes a `ChainAccountId` canonical.
fn account_from_sr25519(bytes: [u8; 32]) -> ChainAccountId {
    use sp_runtime::traits::IdentifyAccount;
    sp_runtime::MultiSigner::Sr25519(sp_core::sr25519::Public::from_raw(bytes)).into_account()
}

/// Build canonical `AuraId` (sr25519) from raw bytes.
fn aura_id_from_sr25519(bytes: [u8; 32]) -> AuraId {
    sp_core::sr25519::Public::from_raw(bytes).into()
}

/// Build canonical `GrandpaId` (Ed25519) from raw bytes.
fn grandpa_id_from_ed25519(bytes: [u8; 32]) -> GrandpaId {
    sp_consensus_grandpa::AuthorityId::from(sp_core::ed25519::Public::from_raw(bytes))
}

/// Build canonical `(ChainAccountId, AuraId, GrandpaId)` triple para Alice
/// (or any well-known dev account).
fn dev_authority_triple(
    sr25519_bytes: [u8; 32],
    ed25519_bytes: [u8; 32],
) -> (ChainAccountId, AuraId, GrandpaId) {
    (
        account_from_sr25519(sr25519_bytes),
        aura_id_from_sr25519(sr25519_bytes),
        grandpa_id_from_ed25519(ed25519_bytes),
    )
}

/// Canonical placeholder mainnet validator account canonical.
///
/// Pre-launch Q1 2027 canonical: David ratificará con keys reales canonical de
/// los 5-7 validators Dream House Studios + universidades aliadas canonical.
/// Mientras tanto, usamos zero-padded placeholders canonical para preset structure.
fn placeholder_mainnet_validator(index: u8) -> (ChainAccountId, AuraId, GrandpaId) {
    let mut bytes = [0u8; 32];
    bytes[0] = 0xCA; // 'C' canonical Charon prefix
    bytes[1] = 0xFE; // 'F' fanfare canonical
    bytes[2] = index; // distinguishable canonical
    (
        account_from_sr25519(bytes),
        aura_id_from_sr25519(bytes),
        grandpa_id_from_ed25519(bytes),
    )
}

/// Build canonical `SessionKeys` opaque struct from authority triple components.
fn session_keys_canonical(aura: AuraId, grandpa: GrandpaId) -> SessionKeys {
    SessionKeys { aura, grandpa }
}

// ============================================================
// Preset constructors canonical
// ============================================================

/// Build canonical `RuntimeGenesisConfig` para un preset given:
/// - `endowed_accounts`: cuentas pre-funded con sus balances canonical
/// - `validators`: tuplas (AccountId, AuraId, GrandpaId) para initial validator set canonical
fn build_genesis(
    endowed_accounts: Vec<(ChainAccountId, Balance)>,
    validators: Vec<(ChainAccountId, AuraId, GrandpaId)>,
    sudo_key: ChainAccountId,
    // FIX-6 Stage 2a: perfiles de fee a sembrar en block 0. En dev/local las
    // cuentas de prueba arrancan en un tier que puede desplegar contratos (Free
    // está gated de DeployContract por Inmutable #37); en mainnet va vacío.
    initial_fee_profiles: Vec<(ChainAccountId, HardwareTier, SubscriptionTier)>,
) -> RuntimeGenesisConfig {
    use crate::{
        AuraConfig, BalancesConfig, FeesConfig, GrandpaConfig, ReviveConfig, SessionConfig,
        StakingConfig, SudoConfig, SystemConfig, TransactionPaymentConfig,
    };
    use pallet_staking::Forcing;
    RuntimeGenesisConfig {
        system: SystemConfig::default(),
        balances: BalancesConfig {
            balances: endowed_accounts,
            dev_accounts: None,
        },
        transaction_payment: TransactionPaymentConfig::default(),
        // FIX-6 Stage 2a: perfiles de tier sembrados (el fee-path vivo los lee).
        fees: FeesConfig {
            initial_profiles: initial_fee_profiles,
        },
        // VACIOS A PROPOSITO — con `pallet-session` (Index 6) cableado, las
        // authorities de Aura y Grandpa las instala la SESSION, no el genesis
        // de cada pallet. `initialize_authorities` corta con
        // `assert!(Authorities::get().is_empty(), "Authorities are already
        // initialized!")` en cuanto la lista NO esta vacia, y `SessionConfig`
        // ya la habia puesto: poblar los tres es un panic garantizado en
        // `build_state`. Se descubrio el 2026-09-09 al correr `omni-bencher`,
        // que construye el estado de verdad; ningun test lo hacia, asi que los
        // TRES presets llevaban desde su nacimiento sin construir un genesis
        // valido ni una sola vez. El test `los_tres_presets_construyen_estado`
        // existe para que eso no pueda repetirse.
        aura: AuraConfig {
            authorities: vec![],
        },
        grandpa: GrandpaConfig {
            authorities: vec![],
            _config: core::marker::PhantomData,
        },
        session: SessionConfig {
            keys: validators
                .iter()
                .map(|(account, aura, grandpa)| {
                    (
                        account.clone(),
                        account.clone(),
                        session_keys_canonical(aura.clone(), grandpa.clone()),
                    )
                })
                .collect(),
            non_authority_keys: vec![],
        },
        // Phase 3 Slice 3.1 v0.0.39: pallet-revive genesis canonical.
        // Slice 3.1 SCAFFOLD: default empty (no pre-mapped accounts, no genesis
        // contracts). Phase 3.x maduración añade dev mapped_accounts canonical
        // para Alice/Bob testing + genesis contract templates (Slices 3.2-3.6).
        revive: ReviveConfig::default(),
        // FIX-5 governability: sudo key inicial = Root origin para las
        // dispatchables admin de Governance (sunset → governance real pre-mainnet).
        sudo: SudoConfig {
            key: Some(sudo_key),
        },
        // FIX-6 Stage 2b NPoS — INFRA DORMIDA (Paso A): staking presente pero el
        // set sigue viniendo de session/genesis (PoA-equivalente). force_era =
        // ForceNone congela cualquier elección; sin `stakers` no se disparan los
        // asserts de genesis. Los validadores se siembran como stakers
        // invulnerables + el SessionManager swap encienden NPoS en el siguiente
        // paso (post-gates CHN-1 = governance flag ForceNew).
        staking: StakingConfig {
            force_era: Forcing::ForceNone,
            validator_count: 0,
            minimum_validator_count: 0,
            invulnerables: vec![],
            ..Default::default()
        },
        // Spec 22: copia en su génesis el conjunto que instala `session` (va antes).
        validators: Default::default(),
    }
}

/// **Development preset canonical** (`development`): 1 validator Alice + 100M
/// OGC a Alice para testing. Use con `origin-chain-node --dev --tmp` canonical.
pub fn development_config_genesis() -> RuntimeGenesisConfig {
    let alice_authority = dev_authority_triple(ALICE_SR25519, ALICE_ED25519);
    let alice_account = alice_authority.0.clone();

    build_genesis(
        vec![(alice_account.clone(), 100_000_000_u128 * Ogc::ONE)],
        vec![alice_authority],
        alice_account.clone(), // FIX-5: Alice = sudo key (Root) en dev
        // FIX-6 Stage 2a: Alice arranca Ultra para poder desplegar contratos
        // out-of-the-box en --dev (los Slices 3.x de contract testing no se
        // bloquean por el entitlement-gate Free+DeployContract).
        vec![(alice_account, HardwareTier::Ultra, SubscriptionTier::Ultra)],
    )
}

/// **Local testnet preset canonical** (`local_testnet`): Alice + Bob como
/// validators + 100M OGC per cuenta dev (Alice, Bob, Charlie, Dave, Eve).
/// Use para multi-node local testing canonical pre-deployment.
pub fn local_testnet_config_genesis() -> RuntimeGenesisConfig {
    let alice_authority = dev_authority_triple(ALICE_SR25519, ALICE_ED25519);
    let bob_authority = dev_authority_triple(BOB_SR25519, BOB_ED25519);

    let alice = alice_authority.0.clone();
    let bob = bob_authority.0.clone();
    let charlie = account_from_sr25519(CHARLIE_SR25519);
    let dave = account_from_sr25519(DAVE_SR25519);
    let eve = account_from_sr25519(EVE_SR25519);

    let endowment: Balance = 100_000_000_u128 * Ogc::ONE; // 100M OGC per cuenta dev canonical

    build_genesis(
        vec![
            (alice.clone(), endowment),
            (bob.clone(), endowment),
            (charlie.clone(), endowment),
            (dave.clone(), endowment),
            (eve.clone(), endowment),
        ],
        vec![alice_authority, bob_authority],
        alice.clone(), // FIX-5: Alice = sudo key (Root) en local_testnet
        // FIX-6 Stage 2a: las 5 cuentas dev arrancan Ultra para testing
        // completo (contratos + compute) sin upgrade manual.
        vec![
            (alice, HardwareTier::Ultra, SubscriptionTier::Ultra),
            (bob, HardwareTier::Ultra, SubscriptionTier::Ultra),
            (charlie, HardwareTier::Ultra, SubscriptionTier::Ultra),
            (dave, HardwareTier::Ultra, SubscriptionTier::Ultra),
            (eve, HardwareTier::Ultra, SubscriptionTier::Ultra),
        ],
    )
}

/// **Mainnet genesis canonical** (`mainnet_genesis`): BM V2 allocation completa
/// 1B OGC distribuido canonical 40/25/15/15/5 entre 5 institutional accounts +
/// 5 validators Pi 5 placeholders.
///
/// **PRE-LAUNCH WARNING canonical Q1 2027**: David debe ratificar las
/// institutional accounts canonical reales antes del mainnet launch canonical.
/// Los placeholders aquí (`ECO!...`/`FNDT...`/`SALE...`/`TEAM...`/`LIQD...`) son
/// **estructurales canonical** — el preset funciona arquitectónicamente pero
/// los keys reales son TBD David ratification canonical pre-launch.
pub fn mainnet_genesis_config_genesis() -> RuntimeGenesisConfig {
    // Institutional placeholder accounts canonical (David ratifica pre-launch Q1 2027).
    let make_placeholder = |tag: &[u8]| -> ChainAccountId {
        let mut bytes = [0u8; 32];
        bytes[..tag.len()].copy_from_slice(tag);
        account_from_sr25519(bytes)
    };

    // El 40% Ecosystem (400M) se asigna a la cuenta PalletId `og/ecosy` — la
    // MISMA de la que `pallet-origin-emission` LIBERA las recompensas de bloque
    // (transfer, techo duro 1B; David 2026-07-03). No es un placeholder key-
    // controlado: es la cuenta determinista del pool, sin llave humana.
    let ecosystem_pool: ChainAccountId = EmissionEcosystemPalletId::get().into_account_truncating();
    let foundation_treasury = make_placeholder(b"FNDT"); // Foundation multisig = sudo_key interim
    let public_sale = make_placeholder(b"SALE"); // Public Sale canonical
    let founding_team = make_placeholder(b"TEAM"); // Founding Team canonical (4yr vesting)
    let exchange_liquidity = make_placeholder(b"LIQD"); // Exchange Liquidity canonical

    // El 25% Foundation Treasury (250M) se asigna al VAULT de governance (og/gvtry),
    // NO a una cuenta key-controlada — materializa "DAO governed (CHN-4)" desde el
    // bloque 0. Es la MISMA cuenta de la que `treasury_disbursement` gasta (gated por
    // governance council) y que emission/staking alimentan. El placeholder FNDT queda
    // SOLO como sudo_key interim (Root) hasta el sunset a governance pre-mainnet.
    let governance_vault: ChainAccountId =
        GovernanceTreasuryPalletId::get().into_account_truncating();
    // El 25% Foundation se carva: el grueso al vault DAO-governed, un float
    // operacional al sudo_key (FNDT) para que pueda pagar los fees de sus propios
    // extrinsics Root pre-sunset (el OriginFeeAdapter cobra al firmante; un sudo_key
    // con balance 0 quedaría inoperante). `vault + float == FOUNDATION_ALLOCATION`.
    let vault_allocation: Balance = FOUNDATION_ALLOCATION - SUDO_OPERATIONAL_FLOAT;
    // L-19: revive 0.10.1 acuña su ED en génesis si su cuenta no existe.
    // Lo financiamos dentro del reparto, desde el float, antes de construir storage.
    let revive_account = pallet_revive::Pallet::<crate::Runtime>::account_id();
    let revive_ed = crate::Balances::minimum_balance();
    let sudo_float = SUDO_OPERATIONAL_FLOAT
        .checked_sub(revive_ed)
        .filter(|resto| *resto >= revive_ed)
        .expect("el float debe cubrir el ED de revive y conservar viva la cuenta de sudo");

    // 5 initial validators canonical Pi 5 placeholders (Dream House Studios + universities).
    let validators = vec![
        placeholder_mainnet_validator(0),
        placeholder_mainnet_validator(1),
        placeholder_mainnet_validator(2),
        placeholder_mainnet_validator(3),
        placeholder_mainnet_validator(4),
    ];

    build_genesis(
        // BM V2 allocation canonical exact: 40/25/15/15/5 → 1B OGC total
        vec![
            (ecosystem_pool, ECOSYSTEM_ALLOCATION),
            (governance_vault, vault_allocation), // grueso del 25% → vault og/gvtry (DAO-governed)
            (foundation_treasury.clone(), sudo_float), // float menos el ED de revive
            (revive_account, revive_ed),
            (public_sale, PUBLIC_SALE_ALLOCATION),
            (founding_team, FOUNDING_TEAM_ALLOCATION),
            (exchange_liquidity, EXCHANGE_LIQUIDITY_ALLOCATION),
        ],
        validators,
        // FIX-5: el placeholder FNDT (Foundation multisig humano) = sudo key interim
        // (Root) en mainnet, con un float operacional para fees. PRE-LAUNCH Q1 2027:
        // David ratifica la key real + sunset a governance (DC GOVERNANCE_SUNSET_V1).
        // El grueso del treasury (250M − float) vive en el vault og/gvtry, gastable
        // solo vía governance.
        foundation_treasury,
        // FIX-6 Stage 2a: mainnet arranca SIN perfiles sembrados — todos en el
        // Default conservador (Desktop+Free) hasta que la attestation real
        // (Mathi PerceptionAdapter + DID binding) asigne tiers verificados.
        vec![],
    )
}

// ============================================================
// `sp_genesis_builder::GenesisBuilder` integration canonical
// ============================================================

/// Canonical preset id `"development"` para dev mode canonical.
pub const PRESET_DEVELOPMENT: &str = "development";
/// Canonical preset id `"local_testnet"` para multi-node local canonical.
pub const PRESET_LOCAL_TESTNET: &str = "local_testnet";
/// Canonical preset id `"mainnet_genesis"` para Q1 2027 launch canonical.
pub const PRESET_MAINNET_GENESIS: &str = "mainnet_genesis";

/// Canonical `get_preset` callback canonical: dado un preset id, devuelve el
/// JSON-serialized `RuntimeGenesisConfig` canonical, o `None` si el id no es
/// reconocido canonical.
pub fn get_preset(id: &PresetId) -> Option<Vec<u8>> {
    let preset_str: &str = id.as_ref();
    let config: RuntimeGenesisConfig = match preset_str {
        PRESET_DEVELOPMENT => development_config_genesis(),
        PRESET_LOCAL_TESTNET => local_testnet_config_genesis(),
        PRESET_MAINNET_GENESIS => mainnet_genesis_config_genesis(),
        _ => return None,
    };
    Some(
        serde_json::to_string(&config)
            .expect("RuntimeGenesisConfig serde canonical infallible")
            .into_bytes(),
    )
}

/// Canonical `preset_names` callback canonical: devuelve los 3 preset ids
/// canonical disponibles.
pub fn preset_names() -> Vec<PresetId> {
    vec![
        PresetId::from(PRESET_DEVELOPMENT),
        PresetId::from(PRESET_LOCAL_TESTNET),
        PresetId::from(PRESET_MAINNET_GENESIS),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    /// LOS TRES PRESETS TIENEN QUE CONSTRUIR ESTADO DE VERDAD, no solo serializar.
    ///
    /// Este test nace de un fallo que sobrevivio a toda la vida del crate: los
    /// tres presets poblaban `aura.authorities` Y `session.keys` a la vez, y
    /// `pallet_session::GenesisConfig::build` instala las authorities de Aura
    /// via `on_genesis_session`, con lo que el `build` de Aura reventaba con
    /// «Authorities are already initialized!». Ningun test lo veia porque todos
    /// inspeccionaban el JSON del preset — la caja por fuera — y `build_state`
    /// no se ejecutaba en ninguna parte. Lo destapo `frame-omni-bencher`, que
    /// construye el estado porque no le queda mas remedio.
    ///
    /// Un preset que serializa pero no construye es un genesis que no existe.
    #[test]
    fn los_tres_presets_construyen_estado() {
        for id in preset_names() {
            let json = get_preset(&id).unwrap_or_else(|| panic!("preset {id:?} sin JSON"));
            let mut ext = sp_io::TestExternalities::new_empty();
            ext.execute_with(|| {
                frame_support::genesis_builder_helper::build_state::<RuntimeGenesisConfig>(
                    json.clone(),
                )
                .unwrap_or_else(|e| panic!("preset {id:?} no construye estado: {e}"));
            });
        }
    }

    #[test]
    fn bm_v2_allocations_sum_canonical_to_one_billion_ogc() {
        let total = ECOSYSTEM_ALLOCATION
            + FOUNDATION_ALLOCATION
            + PUBLIC_SALE_ALLOCATION
            + FOUNDING_TEAM_ALLOCATION
            + EXCHANGE_LIQUIDITY_ALLOCATION;
        assert_eq!(total, GENESIS_SUPPLY);
        assert_eq!(total, Ogc::GENESIS_SUPPLY.as_base_units());
    }

    #[test]
    fn bm_v2_allocation_ratios_canonical() {
        // 40 / 25 / 15 / 15 / 5 = 100% canonical
        let one_pct = GENESIS_SUPPLY / 100;
        assert_eq!(ECOSYSTEM_ALLOCATION, 40 * one_pct);
        assert_eq!(FOUNDATION_ALLOCATION, 25 * one_pct);
        assert_eq!(PUBLIC_SALE_ALLOCATION, 15 * one_pct);
        assert_eq!(FOUNDING_TEAM_ALLOCATION, 15 * one_pct);
        assert_eq!(EXCHANGE_LIQUIDITY_ALLOCATION, 5 * one_pct);
    }

    #[test]
    fn preset_names_canonical_three_presets() {
        let names = preset_names();
        assert_eq!(names.len(), 3);
    }

    #[test]
    fn get_preset_unknown_id_returns_none_canonical() {
        let unknown = PresetId::from("unknown_preset_canonical");
        assert!(get_preset(&unknown).is_none());
    }

    #[test]
    fn development_preset_returns_json_canonical() {
        let dev = PresetId::from(PRESET_DEVELOPMENT);
        let json = get_preset(&dev).expect("dev preset canonical exists");
        let parsed: serde_json::Value =
            serde_json::from_slice(&json).expect("valid JSON canonical");
        assert!(
            parsed.is_object(),
            "preset is RuntimeGenesisConfig JSON object"
        );
    }

    #[test]
    fn alice_account_bytes_canonical_substrate() {
        // Sanity check canonical: Alice's sr25519 public key bytes son los
        // canonical Substrate well-known dev account bytes (verified contra
        // sp_keyring::Sr25519Keyring::Alice.public().0).
        assert_eq!(ALICE_SR25519[0..4], [0xd4, 0x35, 0x93, 0xc7]);
    }

    #[test]
    fn mainnet_sudo_key_tiene_float_operacional_para_fees() {
        // Regresión cerrada (auditoría ultra MEDIUM): al mover los 250M al vault,
        // el sudo_key (FNDT) NO debe quedar con balance 0 — el OriginFeeAdapter
        // cobra fees al firmante, y el sudo_key debe poder pagar sus extrinsics
        // Root pre-sunset. Tiene el float operacional.
        let cfg = mainnet_genesis_config_genesis();
        let sudo_key = cfg.sudo.key.expect("mainnet tiene sudo_key");
        let sudo_balance = cfg
            .balances
            .balances
            .iter()
            .find(|(acc, _)| *acc == sudo_key)
            .map(|(_, bal)| *bal)
            .expect("el sudo_key debe estar endowed (si no, queda inoperante)");
        assert_eq!(
            sudo_balance,
            SUDO_OPERATIONAL_FLOAT - crate::Balances::minimum_balance()
        );
        assert!(
            sudo_balance > 0,
            "sudo_key con balance 0 = no paga fees = inoperante"
        );
    }

    #[test]
    fn mainnet_balances_suman_genesis_supply_1b() {
        // El split Foundation (vault + float) no altera la suma total: 1B OGC.
        let cfg = mainnet_genesis_config_genesis();
        let total: Balance = cfg.balances.balances.iter().map(|(_, b)| *b).sum();
        assert_eq!(
            total, GENESIS_SUPPLY,
            "el split vault/float preserva la suma 1B"
        );
    }

    #[test]
    fn mainnet_estado_construido_tiene_emision_exacta_de_mil_millones() {
        use frame_support::traits::fungible::Inspect;
        let json = get_preset(&PresetId::from(PRESET_MAINNET_GENESIS)).expect("preset mainnet");
        sp_io::TestExternalities::new_empty().execute_with(|| {
            frame_support::genesis_builder_helper::build_state::<RuntimeGenesisConfig>(json)
                .expect("mainnet construye estado");
            assert_eq!(
                crate::Balances::total_issuance(),
                GENESIS_SUPPLY,
                "construir la génesis no puede acuñar el ED de revive fuera del reparto"
            );
            assert_eq!(
                crate::Balances::balance(&pallet_revive::Pallet::<crate::Runtime>::account_id()),
                crate::Balances::minimum_balance(),
                "revive nace con su ED financiado dentro del 1B"
            );
        });
    }

    #[test]
    fn mainnet_financia_revive_una_sola_vez_desde_el_float() {
        use frame_support::traits::fungible::Inspect;
        let cfg = mainnet_genesis_config_genesis();
        let revive = pallet_revive::Pallet::<crate::Runtime>::account_id();
        let ed = crate::Balances::minimum_balance();
        let entradas: Vec<_> = cfg
            .balances
            .balances
            .iter()
            .filter(|(a, _)| *a == revive)
            .collect();
        assert_eq!(
            entradas.len(),
            1,
            "una única entrada de revive en el preset"
        );
        assert_eq!(entradas[0].1, ed);
        let sudo = cfg.sudo.key.expect("sudo mainnet");
        let float = cfg
            .balances
            .balances
            .iter()
            .find(|(a, _)| *a == sudo)
            .expect("float")
            .1;
        assert_eq!(float + ed, SUDO_OPERATIONAL_FLOAT);
        let vault: ChainAccountId = GovernanceTreasuryPalletId::get().into_account_truncating();
        let vault_balance = cfg
            .balances
            .balances
            .iter()
            .find(|(a, _)| *a == vault)
            .expect("vault")
            .1;
        assert_eq!(vault_balance + float + ed, FOUNDATION_ALLOCATION);
    }

    #[test]
    fn mainnet_vault_recibe_el_grueso_del_25pct_foundation() {
        // El grueso del 25% Foundation (250M − float) va al vault og/gvtry, y
        // vault + float == FOUNDATION_ALLOCATION (cero pérdida del 25%).
        let vault_allocation = FOUNDATION_ALLOCATION - SUDO_OPERATIONAL_FLOAT;
        assert_eq!(
            vault_allocation + SUDO_OPERATIONAL_FLOAT,
            FOUNDATION_ALLOCATION
        );
        assert!(
            vault_allocation > SUDO_OPERATIONAL_FLOAT,
            "el grueso va al vault"
        );
    }

    #[test]
    fn mainnet_pool_ecosystem_400m_es_la_cuenta_de_la_que_libera_la_emision() {
        // TECHO DURO — invariante de cableado CRÍTICO (audit ultra 2026-07-04): la
        // cuenta que el génesis fondea con los 400M DEBE ser EXACTAMENTE la que
        // `pallet-origin-emission` transfiere (og/ecosy). Si divergieran, el pool
        // de la emisión estaría vacío y los validadores NUNCA cobrarían (o, peor,
        // la emisión no tendría fuente y el techo duro sería vacuo). Este test
        // ata las dos puntas: génesis ←→ runtime emission Config.
        let emission_source: ChainAccountId =
            EmissionEcosystemPalletId::get().into_account_truncating();
        let cfg = mainnet_genesis_config_genesis();
        let funded = cfg
            .balances
            .balances
            .iter()
            .find(|(acc, _)| *acc == emission_source)
            .map(|(_, bal)| *bal)
            .expect("la cuenta de la que libera la emisión DEBE estar fondeada en génesis");
        assert_eq!(
            funded, ECOSYSTEM_ALLOCATION,
            "el pool og/ecosy debe tener exactamente los 400M que la emisión libera"
        );
    }

    /// RV15 con la configuración REAL del runtime (no el mock): un voto congela su
    /// OGC en `pallet-balances`, lo congelado no sale, y vencido el voto un TERCERO
    /// lo libera. Sin este test, un cambio de configuración (por ejemplo
    /// `MaxFreezes = 0`) haría fallar en producción todo voto con peso sin que
    /// ningún test del pallet lo viera (revisión adversaria de RV15).
    #[test]
    fn un_voto_congela_ogc_con_la_configuracion_real_del_runtime() {
        use crate::{Balances, Governance, RuntimeFreezeReason, RuntimeOrigin, System};
        use frame_support::assert_ok;
        use frame_support::traits::fungible::{Inspect, InspectFreeze};
        use origin_chain_governance::{FreezeReason, MIN_PROPOSAL_STAKE, MIN_VOTING_PERIOD_BLOCKS};
        use origin_chain_types::VoteStance;

        let json = get_preset(&PresetId::from(PRESET_LOCAL_TESTNET)).expect("preset");
        let mut ext = sp_io::TestExternalities::new_empty();
        ext.execute_with(|| {
            frame_support::genesis_builder_helper::build_state::<RuntimeGenesisConfig>(json)
                .expect("el preset construye estado");
            System::set_block_number(1);
            let alice = account_from_sr25519(ALICE_SR25519);
            let bob = account_from_sr25519(BOB_SR25519);
            let charlie = account_from_sr25519(CHARLIE_SR25519);

            let (titulo, cuerpo, periodo) = ([1u8; 32], [2u8; 32], MIN_VOTING_PERIOD_BLOCKS);
            assert_ok!(Governance::submit_proposal(
                RuntimeOrigin::signed(alice.clone()),
                titulo,
                cuerpo,
                periodo,
                MIN_PROPOSAL_STAKE,
            ));
            let id = origin_chain_governance::derive_proposal_id(
                &origin_chain_types::AccountId::new(ALICE_SR25519),
                &titulo,
                &cuerpo,
            );

            let saldo = Balances::balance(&bob);
            assert!(saldo > 0, "el preset local debe fondear a Bob");
            assert_ok!(Governance::cast_vote(
                RuntimeOrigin::signed(bob.clone()),
                id,
                VoteStance::Aye,
                saldo,
            ));
            let razon: RuntimeFreezeReason = FreezeReason::GovernanceVote.into();
            assert_eq!(Balances::balance_frozen(&razon, &bob), saldo);
            assert!(
                Balances::transfer_allow_death(
                    RuntimeOrigin::signed(bob.clone()),
                    charlie.clone().into(),
                    1,
                )
                .is_err(),
                "salió OGC congelado por un voto vivo"
            );

            System::set_block_number(1 + periodo as u32 + 1);
            assert_ok!(Governance::unlock_vote_funds(
                RuntimeOrigin::signed(charlie.clone()),
                bob.clone(),
            ));
            assert_eq!(Balances::balance_frozen(&razon, &bob), 0);
            // Control positivo: liberado, el OGC vuelve a moverse.
            assert_ok!(Balances::transfer_allow_death(
                RuntimeOrigin::signed(bob),
                charlie.into(),
                1,
            ));
        });
    }

    /// Una cuenta de pallet, por su `PalletId`, NOMBRADA aquí y no sacada de las listas del
    /// runtime: así un error en las listas no se esconde detrás de sí mismo.
    fn de_pallet(id: &[u8; 8]) -> ChainAccountId {
        frame_support::PalletId(*id).into_account_truncating()
    }

    /// RV16 y RV17: los dos quórums del runtime son el 10 % de lo que PUEDE VOTAR, redondeado
    /// hacia arriba y nunca por debajo del bond. Lo que puede votar es la emisión menos los pools y
    /// el vault: lo que nadie puede firmar ni recuperar. Se mide sobre el estado que construye cada
    /// preset, no sobre una constante. Sin este test pasaba la suite cualquiera de estos errores:
    /// - un typo como `{ 100_000_000 }` sin `* OGC`, o `ConstU128<0>` (revisión de RV16);
    /// - dividir entre 100, u olvidar el piso;
    /// - volver a medir sobre la emisión total;
    /// - restar los bonds o los depósitos de revive.
    #[test]
    fn quorums_del_runtime() {
        use frame_support::traits::{fungible::Inspect, fungible::Mutate, Get};
        type Gob = crate::Runtime;
        let voto = || <<Gob as origin_chain_governance::Config>::VoteQuorum as Get<u128>>::get();
        let veto =
            || <<Gob as origin_chain_governance::Config>::MinOverrideQuorum as Get<u128>>::get();
        let ogc = crate::configs::OGC;
        // pallet-revive acuña un depósito existencial en su cuenta al construir el génesis
        // (`mint_into(account_id, minimum_balance())`): la emisión es la suma de las
        // asignaciones MÁS ese ED, y ese ED cuenta como votable (ver `cuentas_sin_llave`).
        let ed = crate::configs::EXISTENTIAL_DEPOSIT;

        // Sin estado (así corre `integrity_test`): el piso, que supera el bond.
        sp_io::TestExternalities::new_empty().execute_with(|| {
            assert_eq!(voto(), origin_chain_governance::MIN_PROPOSAL_STAKE + 1);
            assert_eq!(veto(), voto());
            // «El 10 %» se redondea hacia ARRIBA: con 10·k + 1 de emisión, k no llega al 10 %.
            let k = 10_000_000 * ogc;
            pallet_balances::TotalIssuance::<crate::Runtime>::put(10 * k + 1);
            assert_eq!(voto(), k + 1);
            assert_eq!(veto(), k + 1);
        });
        // Cada cuenta de pallet, por su nombre: las que no vuelven a nadie se restan, y las que
        // vuelven a una cuenta con llave (bonds y depósitos de revive) cuentan como votables.
        sp_io::TestExternalities::new_empty().execute_with(|| {
            let k = 10_000_000 * ogc;
            let mint = |cuenta: &ChainAccountId| {
                <crate::Balances as Mutate<ChainAccountId>>::mint_into(cuenta, 7 * k).expect("mint")
            };
            <crate::Balances as Mutate<ChainAccountId>>::mint_into(
                &account_from_sr25519(ALICE_SR25519),
                10 * k,
            )
            .expect("mint");
            // Spec 23: og/cntrs paga los depósitos del código que sube la gobernanza; no tiene llave.
            for no_vota in [b"og/ecosy", b"og/subsy", b"og/gvtry", b"og/cntrs"] {
                mint(&de_pallet(no_vota));
            }
            for vuelve in [de_pallet(b"og/props"), de_pallet(b"py/reviv")] {
                mint(&vuelve);
            }
            assert_eq!(
                <crate::Balances as Inspect<ChainAccountId>>::total_issuance(),
                52 * k
            );
            assert_eq!(
                voto(),
                24 * k / 10,
                "10 + 7 + 7 votan; los 28 de pools, vault y contratos, no"
            );
            assert_eq!(veto(), voto());
        });

        for (preset, votable, quorum) in [
            // 1B exacto: el ED de revive ya está dentro del float; ambos votan.
            (PRESET_MAINNET_GENESIS, 351_000_000 * ogc, 35_100_000 * ogc),
            // 100M de Alice + el ED de revive.
            (
                PRESET_DEVELOPMENT,
                100_000_000 * ogc + ed,
                10_000_000 * ogc + ed / 10,
            ),
        ] {
            let json = get_preset(&PresetId::from(preset)).expect("preset");
            sp_io::TestExternalities::new_empty().execute_with(|| {
                frame_support::genesis_builder_helper::build_state::<RuntimeGenesisConfig>(json)
                    .expect("el preset construye estado");
                let total = <crate::Balances as Inspect<ChainAccountId>>::total_issuance();
                let no_votan: u128 = [b"og/ecosy", b"og/subsy", b"og/gvtry", b"og/cntrs"]
                    .iter()
                    .map(|id| {
                        <crate::Balances as Inspect<ChainAccountId>>::total_balance(&de_pallet(id))
                    })
                    .sum();
                assert_eq!(total - no_votan, votable, "{preset}: lo que puede votar");
                assert_eq!(voto(), quorum, "{preset}");
                assert_eq!(
                    veto(),
                    voto(),
                    "{preset}: los dos quórums son el mismo 10 %"
                );
                assert!(voto() > origin_chain_governance::MIN_PROPOSAL_STAKE);
            });
        }
    }

    /// Revisión adversaria de spec 19: si los bonds se restaran, una cuenta grande aparcaba OGC en
    /// una propuesta de relleno y el quórum de las que se crearan mientras tanto BAJABA, y luego
    /// recuperaba su bond entero. Se mide con la configuración real sobre el génesis de mainnet.
    /// Aparcar un bond no mueve el quórum de nadie; lo que entra en el vault, que no vuelve, sí.
    #[test]
    fn aparcar_un_bond_no_baja_el_quorum() {
        use crate::{Governance, RuntimeOrigin, System};
        use frame_support::assert_ok;
        use origin_chain_governance::{derive_proposal_id, VoteQuorumOf, MIN_VOTING_PERIOD_BLOCKS};
        let ogc = crate::configs::OGC;
        let placeholder = |tag: &[u8]| {
            let mut b = [0u8; 32];
            b[..tag.len()].copy_from_slice(tag);
            b
        };
        let (liqd, sale) = (placeholder(b"LIQD"), placeholder(b"SALE"));
        // Crea, desde `quien`, una propuesta con `stake` de bond y devuelve su quórum guardado.
        let proponer = |quien: [u8; 32], titulo: u8, stake: u128| {
            assert_ok!(Governance::submit_proposal(
                RuntimeOrigin::signed(account_from_sr25519(quien)),
                [titulo; 32],
                [0u8; 32],
                MIN_VOTING_PERIOD_BLOCKS,
                stake,
            ));
            let id = derive_proposal_id(
                &origin_chain_types::AccountId::new(quien),
                &[titulo; 32],
                &[0u8; 32],
            );
            VoteQuorumOf::<crate::Runtime>::get(id).expect("quórum guardado")
        };
        let medir = |antes: &dyn Fn()| {
            let json = get_preset(&PresetId::from(PRESET_MAINNET_GENESIS)).expect("preset");
            let mut ext = sp_io::TestExternalities::new_empty();
            ext.execute_with(|| {
                frame_support::genesis_builder_helper::build_state::<RuntimeGenesisConfig>(json)
                    .expect("el preset construye estado");
                System::set_block_number(1);
                antes();
                proponer(sale, 2, origin_chain_governance::MIN_PROPOSAL_STAKE)
            })
        };
        let control = medir(&|| {});
        let con_bond_aparcado = medir(&|| {
            proponer(liqd, 1, 49_900_000 * ogc);
        });
        assert_eq!(
            con_bond_aparcado, control,
            "un bond aparcado bajó el quórum"
        );
        // Control positivo: lo que entra en el vault no vuelve, y sí baja el quórum (X/10).
        let con_deposito = medir(&|| {
            assert_ok!(Governance::treasury_deposit(
                RuntimeOrigin::signed(account_from_sr25519(liqd)),
                10_000_000 * ogc,
            ));
        });
        assert_eq!(control - con_deposito, 1_000_000 * ogc);
    }

    /// Toda cuenta derivada de un `PalletId` («modl» + id) con saldo tiene que estar clasificada:
    /// o no vota (`cuentas_sin_llave`) o su OGC vuelve a una cuenta con llave
    /// (`cuentas_de_pallet_que_si_cuentan`). Mira el génesis de los tres presets. Una pallet que
    /// acumule OGC sólo en ejecución no la vería: para eso está la nota de `cuentas_sin_llave`.
    #[test]
    fn toda_cuenta_de_pallet_con_saldo_esta_clasificada() {
        use frame_support::traits::fungible::Inspect;
        let sin_llave = crate::configs::cuentas_sin_llave();
        let cuentan = crate::configs::cuentas_de_pallet_que_si_cuentan();
        let todas: alloc::collections::BTreeSet<_> =
            sin_llave.iter().chain(cuentan.iter()).collect();
        assert_eq!(
            todas.len(),
            sin_llave.len() + cuentan.len(),
            "una cuenta en dos listas"
        );
        for preset in preset_names() {
            let json = get_preset(&preset).expect("preset");
            sp_io::TestExternalities::new_empty().execute_with(|| {
                frame_support::genesis_builder_helper::build_state::<RuntimeGenesisConfig>(json)
                    .expect("el preset construye estado");
                let mut vistas = 0;
                for (cuenta, _) in frame_system::Account::<crate::Runtime>::iter() {
                    let con_saldo =
                        <crate::Balances as Inspect<ChainAccountId>>::total_balance(&cuenta) > 0;
                    let es_de_pallet = AsRef::<[u8]>::as_ref(&cuenta).starts_with(b"modl");
                    if con_saldo && es_de_pallet {
                        vistas += 1;
                        assert!(
                            todas.contains(&cuenta),
                            "{preset:?}: {cuenta} es de pallet y no está clasificada"
                        );
                    }
                }
                assert!(
                    vistas >= 1,
                    "{preset:?}: al menos la cuenta de revive tiene saldo"
                );
            });
        }
    }

    /// Spec 22: en cada preset, el conjunto de `validators` es el que instaló `session` con sus
    /// llaves de génesis. Si no coincidiera, el primer `add_validator` dejaría fuera a los
    /// validadores del génesis.
    #[test]
    fn el_conjunto_de_validadores_del_genesis_es_el_de_la_sesion() {
        for id in preset_names() {
            let json = get_preset(&id).unwrap_or_else(|| panic!("preset {id:?} sin JSON"));
            let mut ext = sp_io::TestExternalities::new_empty();
            ext.execute_with(|| {
                frame_support::genesis_builder_helper::build_state::<RuntimeGenesisConfig>(
                    json.clone(),
                )
                .unwrap_or_else(|e| panic!("preset {id:?} no construye estado: {e}"));
                let sesion = pallet_session::Validators::<crate::Runtime>::get();
                let conjunto =
                    origin_chain_validators::Validators::<crate::Runtime>::get().into_inner();
                assert!(
                    !sesion.is_empty(),
                    "{id:?}: el génesis no tiene validadores"
                );
                assert_eq!(conjunto, sesion, "{id:?}");
            });
        }
    }

    /// Spec 22: el tope del conjunto cabe en Aura y en GRANDPA. Si lo superara, Aura recortaría la
    /// lista y los dos consensos quedarían con conjuntos distintos.
    #[test]
    fn el_tope_de_validadores_cabe_en_aura_y_en_grandpa() {
        use frame_support::traits::Get;
        type R = crate::Runtime;
        let max = <<R as origin_chain_validators::Config>::MaxValidators as Get<u32>>::get();
        assert!(max <= <<R as pallet_aura::Config>::MaxAuthorities as Get<u32>>::get());
        assert!(max <= <<R as pallet_grandpa::Config>::MaxAuthorities as Get<u32>>::get());
    }

    /// Spec 22: el runtime no puede cobrar cero por las llamadas del conjunto de validadores. Los
    /// pesos salen del banco, nunca de `()` (lo de `DbWeight = ()` en RV14).
    #[test]
    fn el_runtime_no_cobra_cero_por_el_conjunto_de_validadores() {
        use origin_chain_validators::WeightInfo;
        type W = <crate::Runtime as origin_chain_validators::Config>::WeightInfo;
        for (f, w) in [
            ("add_validator", W::add_validator()),
            ("remove_validator", W::remove_validator()),
            ("forzar_rotacion", W::forzar_rotacion()),
        ] {
            assert!(
                w.ref_time() > 0 && w.proof_size() > 0,
                "{f} cobra {w:?}: hay que medirlo en el banco"
            );
        }
    }

    fn estado_de(id: &PresetId) -> sp_io::TestExternalities {
        let json = get_preset(id).unwrap_or_else(|| panic!("preset {id:?} sin JSON"));
        let mut ext = sp_io::TestExternalities::new_empty();
        ext.execute_with(|| {
            frame_support::genesis_builder_helper::build_state::<RuntimeGenesisConfig>(json)
                .unwrap_or_else(|e| panic!("preset {id:?} no construye estado: {e}"));
        });
        ext
    }

    /// Spec 22 · revisión adversarial (bloqueante): la cadena viva NO tiene ninguna clave del
    /// pallet nuevo, y `Executive` llama a `before_all_runtime_migrations`, que le pone la versión
    /// del código ANTES del hook. Por el mismo camino que la rp1: el conjunto tiene que salir
    /// igual al ACTIVO. Con la migración condicionada a la versión, esto reprobaba.
    #[test]
    fn la_migracion_del_conjunto_corre_por_executive_en_la_cadena_viva() {
        let mut ext = estado_de(&sp_genesis_builder::DEV_RUNTIME_PRESET.into());
        ext.execute_with(|| {
            let activos = pallet_session::Validators::<crate::Runtime>::get();
            assert!(!activos.is_empty());
            let prefijo = sp_io::hashing::twox_128(b"Validators");
            let _ = frame_support::storage::unhashed::clear_prefix(&prefijo, None, None);
            assert!(!origin_chain_validators::Validators::<crate::Runtime>::exists());
            crate::Executive::execute_on_runtime_upgrade();
            assert_eq!(
                origin_chain_validators::Validators::<crate::Runtime>::get().into_inner(),
                activos
            );
        });
    }

    /// Spec 22 · revisión adversarial: la guarda de la finalidad lee GRANDPA de verdad. Con un
    /// cambio forzado pedido que GRANDPA aún no admite (`Stalled` + `NextForced` > ahora), ni se
    /// fuerza ni se rota por periodo; con `NextForced` ya alcanzado, sí.
    #[test]
    fn la_finalidad_ocupada_sale_de_grandpa_y_frena_la_rotacion() {
        use frame_support::traits::UnfilteredDispatchable;
        use origin_chain_validators::Finalidad;
        use pallet_session::ShouldEndSession;
        type R = crate::Runtime;
        type Fin = crate::configs::FinalidadDeGrandpa;
        type Rotar = <R as pallet_session::Config>::ShouldEndSession;
        let mut ext = estado_de(&sp_genesis_builder::DEV_RUNTIME_PRESET.into());
        ext.execute_with(|| {
            let periodo = crate::configs::SessionPeriod::get();
            frame_system::Pallet::<R>::set_block_number(periodo - 10);
            assert!(!Fin::ocupada(periodo - 10));
            pallet_grandpa::Stalled::<R>::put((5, 0));
            pallet_grandpa::NextForced::<R>::put(periodo + 100);
            assert!(Fin::ocupada(periodo - 10));
            let forzar =
                crate::RuntimeCall::Validators(origin_chain_validators::Call::forzar_rotacion {});
            assert!(forzar
                .clone()
                .dispatch_bypass_filter(crate::RuntimeOrigin::root())
                .is_err());
            assert!(
                !Rotar::should_end_session(periodo),
                "la rotación periódica espera"
            );
            // Control: con NextForced alcanzado, GRANDPA ya admite el forzado.
            pallet_grandpa::NextForced::<R>::put(periodo - 20);
            assert!(!Fin::ocupada(periodo - 10));
            assert!(Rotar::should_end_session(periodo));
            assert!(forzar
                .dispatch_bypass_filter(crate::RuntimeOrigin::root())
                .is_ok());
        });
    }

    /// Spec 22 · revisión adversarial: `session.purge_keys` está filtrado. Borrar las llaves del
    /// último de la lista no lo sacaba de Aura ni de GRANDPA, y las del único dejaba la sesión
    /// vacía. Las demás llamadas pasan.
    #[test]
    fn el_runtime_filtra_purge_keys_y_nada_mas_de_la_sesion() {
        use frame_support::traits::Contains;
        type F = <crate::Runtime as frame_system::Config>::BaseCallFilter;
        assert!(!F::contains(&crate::RuntimeCall::Session(
            pallet_session::Call::purge_keys {}
        )));
        assert!(F::contains(&crate::RuntimeCall::System(
            frame_system::Call::remark { remark: vec![] }
        )));
        assert!(F::contains(&crate::RuntimeCall::Validators(
            origin_chain_validators::Call::forzar_rotacion {}
        )));
        // Segunda revisión (R7): un filtro que tapara TODA la sesión sobrevivía a los tests.
        // Sin `set_keys` ninguna casa podría registrar sus llaves y ningún alta sería posible.
        use parity_scale_codec::Decode;
        let llaves = crate::opaque::SessionKeys::decode(
            &mut sp_runtime::traits::TrailingZeroInput::zeroes(),
        )
        .expect("unas llaves de ceros decodifican");
        assert!(F::contains(&crate::RuntimeCall::Session(
            pallet_session::Call::set_keys {
                keys: llaves,
                proof: vec![]
            }
        )));
    }

    /// Un bloque del runtime con lo que importa de `Executive` para la sesión y GRANDPA: el
    /// `on_initialize` de la sesión y del conjunto (en el orden de `construct_runtime`) y el
    /// `on_finalize` de GRANDPA, que es el que aplica los cambios programados.
    fn bloques(desde: crate::BlockNumber, hasta: crate::BlockNumber) {
        use frame_support::traits::Hooks;
        type R = crate::Runtime;
        for n in desde..=hasta {
            frame_system::Pallet::<R>::set_block_number(n);
            <pallet_session::Pallet<R> as Hooks<_>>::on_initialize(n);
            <origin_chain_validators::Pallet<R> as Hooks<_>>::on_initialize(n);
            <pallet_grandpa::Pallet<R> as Hooks<_>>::on_finalize(n);
        }
    }

    /// Spec 22 · segunda revisión adversarial: la guarda coincide con GRANDPA en los 40 estados
    /// que la mueven: cambio pendiente, forzado pedido (`Stalled`), `NextForced` alrededor de
    /// ahora, y la cola de la sesión llena o vacía.
    ///
    /// El oráculo hace lo mismo que `on_new_session` de pallet-grandpa 43, en una transacción que
    /// se deshace. Con la cola llena, como si el conjunto cambiara. Con la cola vacía, sin cambio:
    /// nuestro `new_session` nunca entrega a nadie sin llaves. La rotación es MALA si
    /// `schedule_change` falla o si programa un GRANDPA sin autoridades.
    ///
    /// Con la cola llena, la guarda es EXACTA. Con la vacía, nunca deja pasar una mala. Y el
    /// `ShouldEndSession` del runtime obedece a la guarda en el bloque de una periódica.
    /// Los tests de antes no defendían ni `PendingChange` ni el borde `NextForced == ahora + 1`.
    #[test]
    fn la_guarda_de_la_finalidad_coincide_con_grandpa_en_los_cuarenta_estados() {
        use frame_support::storage::{with_transaction, TransactionOutcome};
        use origin_chain_validators::Finalidad;
        use pallet_session::ShouldEndSession;
        type R = crate::Runtime;
        type Fin = crate::configs::FinalidadDeGrandpa;
        type Rotar = <R as pallet_session::Config>::ShouldEndSession;
        let ahora = 5 * crate::configs::SessionPeriod::get();
        let mut casos = 0;
        for pendiente in [false, true] {
            for pedido in [false, true] {
                for nf in [
                    None,
                    Some(ahora - 1),
                    Some(ahora),
                    Some(ahora + 1),
                    Some(ahora + 50),
                ] {
                    for cola_vacia in [false, true] {
                        let caso = format!(
                            "pendiente={pendiente} pedido={pedido} NextForced={nf:?} cola_vacia={cola_vacia}"
                        );
                        estado_de(&sp_genesis_builder::DEV_RUNTIME_PRESET.into()).execute_with(
                            || {
                                frame_system::Pallet::<R>::set_block_number(ahora);
                                if pendiente {
                                    let auth = pallet_grandpa::Authorities::<R>::get();
                                    pallet_grandpa::PendingChange::<R>::put(
                                        pallet_grandpa::StoredPendingChange {
                                            scheduled_at: ahora - 3,
                                            delay: 10,
                                            next_authorities: auth,
                                            forced: Some(ahora - 3),
                                        },
                                    );
                                }
                                if pedido {
                                    pallet_grandpa::Stalled::<R>::put((5, ahora - 20));
                                }
                                if let Some(x) = nf {
                                    pallet_grandpa::NextForced::<R>::put(x);
                                }
                                if cola_vacia {
                                    pallet_session::QueuedKeys::<R>::put(Vec::<(
                                        <R as pallet_session::Config>::ValidatorId,
                                        crate::opaque::SessionKeys,
                                    )>::new(
                                    ));
                                }
                                let cambia = !cola_vacia;
                                let mala = (cambia || pedido)
                                    && with_transaction(|| {
                                        let siguiente: Vec<_> =
                                            pallet_session::QueuedKeys::<R>::get()
                                                .into_iter()
                                                .map(|(_, k)| (k.grandpa, 1))
                                                .collect();
                                        let vacio = siguiente.is_empty();
                                        let r = match pallet_grandpa::Stalled::<R>::take() {
                                            Some((espera, mediana)) => {
                                                pallet_grandpa::Pallet::<R>::schedule_change(
                                                    siguiente,
                                                    espera,
                                                    Some(mediana),
                                                )
                                            }
                                            None => pallet_grandpa::Pallet::<R>::schedule_change(
                                                siguiente, 0, None,
                                            ),
                                        };
                                        TransactionOutcome::Rollback(Ok::<
                                            _,
                                            sp_runtime::DispatchError,
                                        >(
                                            r.is_err() || vacio
                                        ))
                                    })
                                    .expect("el oráculo no falla");
                                let ocupada = Fin::ocupada(ahora);
                                if cola_vacia {
                                    assert!(
                                        ocupada || !mala,
                                        "deja pasar una rotación mala: {caso}"
                                    );
                                } else {
                                    assert_eq!(ocupada, mala, "{caso}");
                                }
                                assert_eq!(Rotar::should_end_session(ahora), !ocupada, "{caso}");
                                casos += 1;
                            },
                        );
                    }
                }
            }
        }
        assert_eq!(casos, 40);
    }

    /// Spec 22 · segunda revisión adversarial (sonda b7): por un camino sólo de Root (`sudo_as` +
    /// `purge_keys` sobre el único validador) la cola de la sesión queda vacía, y con un forzado
    /// pedido la rotación periódica programaba un GRANDPA SIN autoridades. Ahora no rota, y la
    /// salida documentada (borrar `Stalled` con `system.kill_storage`) recupera el conjunto.
    #[test]
    fn con_la_cola_vacia_y_un_forzado_pedido_no_se_rota_y_se_sale_borrando_stalled() {
        use frame_support::traits::UnfilteredDispatchable;
        use frame_support::{assert_noop, assert_ok};
        use sp_core::ByteArray;
        use sp_runtime::traits::Dispatchable;
        type R = crate::Runtime;
        type Sess = pallet_session::Pallet<R>;
        type V = origin_chain_validators::Pallet<R>;
        let periodo = crate::configs::SessionPeriod::get();
        let mut ext = estado_de(&sp_genesis_builder::DEV_RUNTIME_PRESET.into());
        ext.execute_with(|| {
            bloques(1, 1);
            let alice = Sess::validators()[0].clone();
            assert_eq!(
                Sess::validators().len(),
                1,
                "el preset de desarrollo tiene un validador"
            );
            let llaves = pallet_session::NextKeys::<R>::get(&alice).expect("llaves de génesis");
            let purgar = crate::RuntimeCall::Sudo(pallet_sudo::Call::sudo_as {
                who: sp_runtime::MultiAddress::Id(alice.clone()),
                call: alloc::boxed::Box::new(crate::RuntimeCall::Session(
                    pallet_session::Call::purge_keys {},
                )),
            });
            assert_ok!(purgar.dispatch(crate::RuntimeOrigin::signed(alice.clone())));
            bloques(2, periodo);
            assert!(
                pallet_session::QueuedKeys::<R>::get().is_empty(),
                "la cola quedó vacía"
            );
            assert_eq!(Sess::validators(), vec![alice.clone()]);

            frame_system::Pallet::<R>::set_block_number(periodo + 1);
            assert_ok!(pallet_grandpa::Pallet::<R>::note_stalled(
                crate::RuntimeOrigin::root(),
                1,
                0
            ));
            assert_ok!(Sess::set_keys(
                crate::RuntimeOrigin::signed(alice.clone()),
                llaves.clone(),
                vec![]
            ));
            assert_noop!(
                V::forzar_rotacion(crate::RuntimeOrigin::root()),
                origin_chain_validators::Error::<R>::FinalidadOcupada
            );
            let indice = pallet_session::CurrentIndex::<R>::get();
            let grandpa = pallet_grandpa::Authorities::<R>::get();
            bloques(periodo + 1, 2 * periodo);
            assert_eq!(
                pallet_session::CurrentIndex::<R>::get(),
                indice,
                "la periódica no rota"
            );
            assert!(
                !pallet_grandpa::PendingChange::<R>::exists(),
                "ningún GRANDPA vacío"
            );
            assert_eq!(pallet_grandpa::Authorities::<R>::get(), grandpa);
            assert!(pallet_grandpa::Stalled::<R>::exists());

            // La salida: Root borra `Stalled`. La periódica activa la cola vacía sin tocar el
            // consenso (no hay cambio) y encola a Alice, que ya tiene llaves.
            let borrar = crate::RuntimeCall::System(frame_system::Call::kill_storage {
                keys: vec![pallet_grandpa::Stalled::<R>::hashed_key().to_vec()],
            });
            assert_ok!(borrar.dispatch_bypass_filter(crate::RuntimeOrigin::root()));
            bloques(2 * periodo + 1, 3 * periodo);
            assert_eq!(pallet_session::CurrentIndex::<R>::get(), indice + 1);
            assert!(!pallet_grandpa::PendingChange::<R>::exists());
            assert_eq!(pallet_grandpa::Authorities::<R>::get(), grandpa);
            assert_eq!(
                pallet_session::QueuedKeys::<R>::get()
                    .into_iter()
                    .map(|(a, _)| a)
                    .collect::<Vec<_>>(),
                vec![alice.clone()]
            );
            // Y forzar la recupera ya, sin esperar a otra periódica.
            assert_ok!(V::forzar_rotacion(crate::RuntimeOrigin::root()));
            bloques(3 * periodo + 1, 3 * periodo + 1);
            assert_eq!(Sess::validators(), vec![alice.clone()]);
            let aura: Vec<_> = pallet_aura::Authorities::<R>::get()
                .iter()
                .map(|k| k.to_raw_vec())
                .collect();
            assert_eq!(aura, vec![llaves.aura.to_raw_vec()]);
            let gr: Vec<_> = pallet_grandpa::Authorities::<R>::get()
                .iter()
                .map(|(k, _)| k.to_raw_vec())
                .collect();
            assert_eq!(gr, vec![llaves.grandpa.to_raw_vec()]);
        });
    }

    /// Spec 22 · segunda revisión adversarial (M11, R6): `pallet-session` no cobra lo que lee su
    /// `ShouldEndSession`, así que lo cobra el `on_initialize` del conjunto. En el peor caso lee
    /// cinco valores: `RotacionForzadaEn`, y en la guarda `PendingChange`, `Stalled`,
    /// `NextForced` y la longitud de `QueuedKeys`. Quitar el cobro, o declarar `lecturas() = 0`,
    /// sobrevivía a los tests.
    #[test]
    fn el_on_initialize_del_conjunto_cobra_las_cinco_lecturas_de_la_guarda() {
        use frame_support::traits::Hooks;
        type R = crate::Runtime;
        let mut ext = estado_de(&sp_genesis_builder::DEV_RUNTIME_PRESET.into());
        ext.execute_with(|| {
            let w = <origin_chain_validators::Pallet<R> as Hooks<_>>::on_initialize(5);
            let db = <R as frame_system::Config>::DbWeight::get();
            assert!(db.reads(1).ref_time() > 0, "DbWeight no puede ser ()");
            assert_eq!(w, db.reads(5));
        });
    }

    // ─── Spec 23 (D1 de David, 11-nov): contratos sólo con código que aprueba la gobernanza ───

    /// Un programa PolkaVM mínimo y válido para revive: 64 bits, sin imports, y `deploy` y `call`
    /// que vuelven sin más (revive lo toma como éxito sin salida). Se construye aquí con el
    /// `ProgramBlobBuilder` de polkavm-common, la misma versión que usa revive, para no depender
    /// de un compilador de RISC-V ni de binarios de fuera. El E2E sube estos mismos bytes
    /// (`firmar_como_wallet codigo_minimo`).
    pub(crate) fn codigo_minimo() -> alloc::vec::Vec<u8> {
        use polkavm_common::program::asm;
        let mut b = polkavm_common::writer::ProgramBlobBuilder::new_64bit();
        b.add_export_by_basic_block(0, b"deploy");
        b.add_export_by_basic_block(0, b"call");
        b.set_code(&[asm::ret()], &[]);
        b.into_vec().expect("el programa mínimo se serializa")
    }

    /// Cuántos códigos guarda revive. `PristineCode` es privado del pallet: se cuentan sus claves.
    fn codigos_guardados() -> usize {
        let prefijo = frame_support::storage::storage_prefix(b"Revive", b"PristineCode");
        let mut n = 0;
        let mut clave = prefijo.to_vec();
        while let Some(siguiente) = sp_io::storage::next_key(&clave) {
            if !siguiente.starts_with(&prefijo) {
                break;
            }
            n += 1;
            clave = siguiente;
        }
        n
    }

    fn gas() -> frame_support::weights::Weight {
        frame_support::weights::Weight::from_parts(5_000_000_000, 2 * 1024 * 1024)
    }

    /// Spec 23: un firmado no sube código por ningún camino. Ni `upload_code`, ni
    /// `instantiate_with_code` (con la cuenta ya mapeada, para que el error sea el del origen y no
    /// el del mapeo). Antes de la spec 23 los dos pasaban con cualquier firma.
    #[test]
    fn spec23_un_firmado_no_sube_codigo() {
        use frame_support::{assert_noop, assert_ok};
        type R = crate::Runtime;
        type Rv = pallet_revive::Pallet<R>;
        let mut ext = estado_de(&sp_genesis_builder::DEV_RUNTIME_PRESET.into());
        ext.execute_with(|| {
            frame_system::Pallet::<R>::set_block_number(1);
            let alice = account_from_sr25519(ALICE_SR25519);
            let limite = 100 * crate::configs::OGC;
            assert_noop!(
                Rv::upload_code(
                    crate::RuntimeOrigin::signed(alice.clone()),
                    codigo_minimo(),
                    limite
                ),
                sp_runtime::DispatchError::BadOrigin
            );
            assert_ok!(Rv::map_account(crate::RuntimeOrigin::signed(alice.clone())));
            let r = Rv::instantiate_with_code(
                crate::RuntimeOrigin::signed(alice),
                0,
                gas(),
                limite,
                codigo_minimo(),
                vec![],
                None,
            );
            assert_eq!(
                r.map_err(|e| e.error),
                Err(sp_runtime::DispatchError::BadOrigin)
            );
            assert_eq!(codigos_guardados(), 0, "no quedó ningún código");
        });
    }

    /// Spec 23: Root sube el código y lo paga `CuentaDeContratos`; cualquiera lo instancia y lo
    /// llama; y Root no instancia. Es el camino de una plantilla aprobada, de punta a punta. La
    /// subida pasa por un `sudo` firmado por //Alice, como en la red, para que «no lo paga quien
    /// firma el sudo» defienda algo (revisión adversarial de la spec 23).
    #[test]
    fn spec23_root_sube_paga_la_cuenta_de_contratos_y_cualquiera_instancia() {
        use frame_support::traits::fungible::{Inspect, Mutate};
        use frame_support::{assert_noop, assert_ok};
        use sp_runtime::traits::Dispatchable;
        type R = crate::Runtime;
        type Rv = pallet_revive::Pallet<R>;
        type B = crate::Balances;
        let mut ext = estado_de(&sp_genesis_builder::DEV_RUNTIME_PRESET.into());
        ext.execute_with(|| {
            frame_system::Pallet::<R>::set_block_number(1);
            let alice = account_from_sr25519(ALICE_SR25519);
            let ogc = crate::configs::OGC;
            let cuenta = crate::configs::CuentaDeContratos::get();
            assert_eq!(cuenta, de_pallet(b"og/cntrs"));
            assert_ok!(<B as Mutate<ChainAccountId>>::mint_into(&cuenta, 100 * ogc));
            let alice_antes = <B as Inspect<ChainAccountId>>::balance(&alice);

            // El camino real: //Alice, la llave de sudo del preset, firma un sudo(upload_code).
            let sudo = crate::RuntimeCall::Sudo(pallet_sudo::Call::sudo {
                call: alloc::boxed::Box::new(crate::RuntimeCall::Revive(
                    pallet_revive::Call::upload_code {
                        code: codigo_minimo(),
                        storage_deposit_limit: 100 * ogc,
                    },
                )),
            });
            assert_ok!(sudo.dispatch(crate::RuntimeOrigin::signed(alice.clone())));
            assert!(
                frame_system::Pallet::<R>::events().iter().any(|e| matches!(
                    e.event,
                    crate::RuntimeEvent::Sudo(pallet_sudo::Event::Sudid {
                        sudo_result: Ok(())
                    })
                )),
                "el sudo(upload_code) entra"
            );
            let hash = sp_core::H256(sp_io::hashing::keccak_256(&codigo_minimo()));
            assert!(
                sp_io::storage::exists(
                    &[
                        frame_support::storage::storage_prefix(b"Revive", b"PristineCode")
                            .as_slice(),
                        hash.as_bytes()
                    ]
                    .concat()
                ),
                "el código queda guardado bajo su keccak"
            );
            let deposito = 100 * ogc - <B as Inspect<ChainAccountId>>::balance(&cuenta);
            assert!(deposito > 0, "el depósito sale de la cuenta de contratos");
            assert_eq!(
                <B as Inspect<ChainAccountId>>::balance(&alice),
                alice_antes,
                "y no de quien firma el sudo"
            );
            assert_eq!(codigos_guardados(), 1);
            // La dueña del código es la cuenta de contratos: Alice no puede retirarlo.
            assert_noop!(
                Rv::remove_code(crate::RuntimeOrigin::signed(alice.clone()), hash),
                sp_runtime::DispatchError::BadOrigin
            );

            // Root sube, pero no instancia.
            let r = Rv::instantiate(
                crate::RuntimeOrigin::root(),
                0,
                gas(),
                100 * ogc,
                hash,
                vec![],
                None,
            );
            assert_eq!(
                r.map_err(|e| e.error),
                Err(sp_runtime::DispatchError::BadOrigin)
            );

            // Un firmado, mapeado, instancia el código aprobado y lo llama.
            assert_ok!(Rv::map_account(crate::RuntimeOrigin::signed(alice.clone())));
            assert_ok!(Rv::instantiate(
                crate::RuntimeOrigin::signed(alice.clone()),
                0,
                gas(),
                100 * ogc,
                hash,
                vec![],
                None,
            ));
            let contrato = frame_system::Pallet::<R>::events()
                .into_iter()
                .find_map(|e| match e.event {
                    crate::RuntimeEvent::Revive(pallet_revive::Event::Instantiated {
                        contract,
                        ..
                    }) => Some(contract),
                    _ => None,
                })
                .expect("evento Instantiated");
            assert_ok!(Rv::call(
                crate::RuntimeOrigin::signed(alice),
                contrato,
                0,
                gas(),
                100 * ogc,
                vec![]
            ));
            assert_eq!(codigos_guardados(), 1, "instanciar no sube código nuevo");
        });
    }

    /// Spec 23: `eth_instantiate_with_code` (call_index 10) también es un camino de subida, y un
    /// firmado lo puede despachar porque el runtime usa el `UncheckedExtrinsic` genérico. Hoy va
    /// por el mismo `bare_instantiate` que `instantiate_with_code`; un bump de revive puede
    /// separarlos, y este test lo vería (revisión adversarial de la spec 23).
    #[test]
    fn spec23_un_firmado_no_sube_codigo_por_eth_instantiate_with_code() {
        use frame_support::assert_ok;
        type R = crate::Runtime;
        type Rv = pallet_revive::Pallet<R>;
        let mut ext = estado_de(&sp_genesis_builder::DEV_RUNTIME_PRESET.into());
        ext.execute_with(|| {
            frame_system::Pallet::<R>::set_block_number(1);
            let alice = account_from_sr25519(ALICE_SR25519);
            assert_ok!(Rv::map_account(crate::RuntimeOrigin::signed(alice.clone())));
            let r = Rv::eth_instantiate_with_code(
                crate::RuntimeOrigin::signed(alice),
                sp_core::U256::zero(),
                gas(),
                100 * crate::configs::OGC,
                codigo_minimo(),
                vec![],
            );
            assert_eq!(
                r.map_err(|e| e.error),
                Err(sp_runtime::DispatchError::BadOrigin)
            );
            assert_eq!(codigos_guardados(), 0);
        });
    }

    /// Spec 23: sin fondos en la cuenta de contratos, Root no puede subir. Es lo que dice el
    /// comentario de `ContratosPalletId`: hay que fondearla antes.
    #[test]
    fn spec23_sin_fondos_en_la_cuenta_de_contratos_root_no_sube() {
        type R = crate::Runtime;
        type Rv = pallet_revive::Pallet<R>;
        let mut ext = estado_de(&sp_genesis_builder::DEV_RUNTIME_PRESET.into());
        ext.execute_with(|| {
            frame_system::Pallet::<R>::set_block_number(1);
            let r = Rv::bare_upload_code(
                crate::RuntimeOrigin::root(),
                codigo_minimo(),
                100 * crate::configs::OGC,
            );
            assert_eq!(
                r.map(|_| ()),
                Err(pallet_revive::Error::<R>::StorageDepositNotEnoughFunds.into())
            );
            assert_eq!(codigos_guardados(), 0);
        });
    }

    /// Spec 23: el bytecode EVM se rechaza por ser EVM, antes de mirar quién lo envía. Con el
    /// interruptor encendido, el mismo intento de un firmado daría `BadOrigin`, no `CodeRejected`.
    #[test]
    fn spec23_el_bytecode_evm_se_rechaza() {
        use frame_support::assert_ok;
        type R = crate::Runtime;
        type Rv = pallet_revive::Pallet<R>;
        let mut ext = estado_de(&sp_genesis_builder::DEV_RUNTIME_PRESET.into());
        ext.execute_with(|| {
            frame_system::Pallet::<R>::set_block_number(1);
            let alice = account_from_sr25519(ALICE_SR25519);
            assert_ok!(Rv::map_account(crate::RuntimeOrigin::signed(alice.clone())));
            // PUSH1 0x80 PUSH1 0x40 MSTORE: el arranque de cualquier contrato de solc.
            let evm = vec![0x60, 0x80, 0x60, 0x40, 0x52];
            let r = Rv::instantiate_with_code(
                crate::RuntimeOrigin::signed(alice),
                0,
                gas(),
                100 * crate::configs::OGC,
                evm,
                vec![],
                None,
            );
            assert_eq!(
                r.map_err(|e| e.error),
                Err(pallet_revive::Error::<R>::CodeRejected.into())
            );
            assert_eq!(codigos_guardados(), 0);
        });
    }
}
