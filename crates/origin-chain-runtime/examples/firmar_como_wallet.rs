//! Firma extrinsics como los firma un wallet, para el E2E por RPC contra un nodo vivo.
//!
//! Existe porque un E2E que solo mira bloques no ve lo que ve un usuario: el 2026-10-07 el
//! nodo producía y finalizaba bloques mientras rechazaba con «bad signature» toda firma de
//! wallet (el runtime se creía `spec 0`, ver `type Version` en `configs.rs`). Esta
//! herramienta firma igual que polkadot.js: la versión que anuncia el runtime, el hash del
//! génesis, era inmortal, sin metadata hash.
//!
//! ```text
//! cargo build -p origin-chain-runtime --example firmar_como_wallet   # con SKIP_WASM_BUILD=1
//! F=target/debug/examples/firmar_como_wallet
//!
//! firmar <llamada> <nonce> <genesis_hex> [spec tx]   extrinsic firmado por //Alice, en hex
//! plantilla_cotizacion <llamada> <cuenta_hex> <nonce> [tip]   V4 sr25519 sin firma real
//!     llamadas: remark · finalize_override (propuesta 0x09…09) · uphold0 (peso 0)
//!               set_code:<ruta.wasm> (sudo de //Alice, ensayo de upgrade sin fork)
//!               tesoro:<monto>[:<etiqueta>] (RV17: propuesta de tesoro de //Alice que paga
//!               <monto> plancks a //Bob; 14 días y el bond mínimo; la etiqueta cambia el título
//!               y con él el id) · pagar:<id_hex>:<monto> (sudo de
//!               treasury_disbursement a //Bob) · votar:<id_hex>:<peso> (Aye de //Alice)
//!               · depositar:<monto> (treasury_deposit de //Alice al vault)
//!               · finalizar:<id_hex> (finalize_proposal)
//!               · transferir:<cuenta>:<monto> (Balances, keep-alive)
//!               · set_keys:<hex de author_rotateKeys> (session.set_keys del firmante)
//!               · alta_validador:<cuenta> · baja_validador:<cuenta> · forzar_rotacion
//!               · purgar_llaves (session.purge_keys del firmante: el runtime la filtra)
//!               · estancada:<retraso>:<finalizado> (sudo de grandpa.note_stalled: la salida
//!                 del README cuando la finalidad se para)
//!                 (spec 22, por sudo de //Alice)
//!               · contratos (spec 23): mapear (revive.map_account del firmante)
//!               · subir_codigo (upload_code del firmante: la spec 23 lo rechaza)
//!               · subir_codigo_sudo (sudo de upload_code: lo paga og/cntrs)
//!               · instanciar_con_codigo (instantiate_with_code del firmante: rechazado)
//!               · subir_evm (instantiate_with_code con bytecode EVM: CodeRejected)
//!               · instanciar:<code_hash_hex> · llamar:<dirección H160 hex>
//!               · retirar_codigo:<code_hash_hex> (remove_code: sólo la dueña del código)
//!               el código es `codigo_minimo`, el mismo programa que los tests
//!     <cuenta>: una derivación («//Bob») o 32 bytes en hex.
//!     ORIGIN_FIRMANTE=//Bob firma como otra cuenta de desarrollo (por defecto //Alice).
//!     ORIGIN_FIRMANTE_FICHERO=<ruta> firma con la semilla de ese fichero (la de `generar_cuenta`),
//!     sin que pase por la línea de comandos ni por el entorno.
//!     spec y tx: los que da `state_getRuntimeVersion`. Por defecto, los de `VERSION`
//!     compilado. Tras un `set_code` hay que pasarlos: el wallet firma con la versión
//!     nueva que anuncia el nodo, no con la que se compiló aquí.
//! eventos <hex de System::Events>          decodifica los eventos de un bloque, con su fase
//! codigo_minimo                          el programa PolkaVM mínimo, su keccak y su tamaño
//! llaves_de_desarrollo                   las llaves públicas cuya semilla es pública (sr25519 y
//!     ed25519 de //Alice … //Two, con y sin //stash, y la frase de desarrollo sin derivar), una
//!     por línea: «<esquema> <uri> 0x<hex>». Las calcula sp_core, como el nodo con --alice: es la
//!     lista que la génesis de la testnet pública tiene prohibida (L-18)
//! llave_ed25519_fuerte <hex>             «fuerte» (código 0) o «debil» (código 1), con el mismo
//!     chequeo que la cadena aplica a las llaves de identidad desde RV14 (is_strong_ed25519_key):
//!     en la curva, codificación canónica y no de orden pequeño. Con una llave grandpa débil,
//!     cualquiera firmaría votos de finalidad en su nombre
//! llave_de_orden_pequeno <hex>           «pequeno» (código 1) o «no» (código 0): si los 32 bytes, leídos
//!     como punto ed25519 en cualquier codificación, son de orden pequeño. Una AccountId32 también se
//!     verifica con MultiSignature::Ed25519 (ed25519-zebra, ZIP-215, que acepta esas llaves): una cuenta
//!     así la firma cualquiera. No exige estar en la curva, porque una cuenta sr25519 no tiene por qué
//!     estarlo, y una llave que no se descomprime no verifica ninguna firma ed25519
//! generar_cuenta <ruta>                  una cuenta sr25519 nueva al azar. La semilla va SÓLO a <ruta>
//!     (0600, carpeta 0700, nunca pisa una que exista); se imprime sólo la llave pública. Es como se
//!     registra una hermana en el reparto del voto de la testnet pública (L-18): la semilla nunca pasa
//!     por el chat, Palace ni git. Límite honesto: cualquier programa del usuario de esta máquina puede
//!     leer el fichero; vale para OGC de prueba, no para dinero
//! cuenta "<frase BIP39>" [//derivación]  llave sr25519 y dirección SS58 (42) que verá un wallet
//!     Substrate (substrate-bip39 → mini-secret → sr25519): vectores para la wallet Origin!
//! verificar <hex_extrinsic> <genesis_hex>  pasa la firma por el check del runtime nativo
//!                                          sobre el preset development (sin nodo)
//! ```
//!
//! Recorrido por RPC (nodo `run --dev --rpc-port 9955`):
//! `chain_getBlockHash 0` → génesis; `system_accountNextIndex` → nonce;
//! `author_submitExtrinsic` con el hex; y en el bloque que lo incluye,
//! `state_getStorage 0x26aa394eea5630e07c48ae0c9558cef780d41e5e16056765bc8461851072c9d7`
//! (System::Events) → `eventos`.

use frame_system::EventRecord;
use origin_chain_runtime::{
    Runtime, RuntimeCall, RuntimeEvent, TxExtension, UncheckedExtrinsic, VERSION,
};
use parity_scale_codec::{Decode, Encode};
use sp_core::{sr25519, Pair, H256};
use sp_runtime::{
    generic::{Era, SignedPayload},
    MultiAddress, MultiSignature,
};

fn hex(arg: &str) -> Vec<u8> {
    sp_core::bytes::from_hex(arg).unwrap_or_else(|e| panic!("hex inválido {arg}: {e:?}"))
}

fn bob() -> sp_runtime::AccountId32 {
    sr25519::Pair::from_string("//Bob", None)
        .expect("//Bob")
        .public()
        .into()
}

/// Una cuenta: una derivación de desarrollo («//Bob») o 32 bytes en hex.
fn cuenta(arg: &str) -> sp_runtime::AccountId32 {
    if arg.starts_with("//") {
        sr25519::Pair::from_string(arg, None)
            .expect("derivación")
            .public()
            .into()
    } else {
        let b: [u8; 32] = hex(arg).try_into().expect("una cuenta son 32 bytes");
        b.into()
    }
}

fn sudo(call: RuntimeCall) -> RuntimeCall {
    RuntimeCall::Sudo(pallet_sudo::Call::sudo {
        call: Box::new(call),
    })
}

/// El programa PolkaVM mínimo de la spec 23: 64 bits, sin imports, `deploy` y `call` que vuelven
/// sin más. Es el mismo que `codigo_minimo` de los tests del runtime.
fn codigo_minimo() -> Vec<u8> {
    use polkavm_common::program::asm;
    let mut b = polkavm_common::writer::ProgramBlobBuilder::new_64bit();
    b.add_export_by_basic_block(0, b"deploy");
    b.add_export_by_basic_block(0, b"call");
    b.set_code(&[asm::ret()], &[]);
    b.into_vec().expect("el programa mínimo se serializa")
}

/// Gas y depósito de los E2E de contratos: holgados para un programa que no hace nada.
const GAS_CONTRATO: frame_support::weights::Weight =
    frame_support::weights::Weight::from_parts(5_000_000_000, 2 * 1024 * 1024);
const DEPOSITO_CONTRATO: u128 = 100 * origin_chain_runtime::configs::OGC;

fn llamada(nombre: &str) -> RuntimeCall {
    let id = origin_chain_governance::ProposalId([9u8; 32]);
    match nombre {
        "mapear" => RuntimeCall::Revive(pallet_revive::Call::map_account {}),
        "cupo_sin_tope_ensayo" => sudo(RuntimeCall::Fees(
            origin_chain_fees::Call::set_subsidy_policy {
                quota: u32::MAX,
                window_blocks: 14_400,
            },
        )),
        "subir_codigo" => RuntimeCall::Revive(pallet_revive::Call::upload_code {
            code: codigo_minimo(),
            storage_deposit_limit: DEPOSITO_CONTRATO,
        }),
        "subir_codigo_sudo" => sudo(RuntimeCall::Revive(pallet_revive::Call::upload_code {
            code: codigo_minimo(),
            storage_deposit_limit: DEPOSITO_CONTRATO,
        })),
        "instanciar_con_codigo" => {
            RuntimeCall::Revive(pallet_revive::Call::instantiate_with_code {
                value: 0,
                gas_limit: GAS_CONTRATO,
                storage_deposit_limit: DEPOSITO_CONTRATO,
                code: codigo_minimo(),
                data: vec![],
                salt: None,
            })
        }
        // PUSH1 0x80 PUSH1 0x40 MSTORE: el arranque de cualquier contrato de solc.
        "subir_evm" => RuntimeCall::Revive(pallet_revive::Call::instantiate_with_code {
            value: 0,
            gas_limit: GAS_CONTRATO,
            storage_deposit_limit: DEPOSITO_CONTRATO,
            code: vec![0x60, 0x80, 0x60, 0x40, 0x52],
            data: vec![],
            salt: None,
        }),
        otra if otra.starts_with("instanciar:") => {
            RuntimeCall::Revive(pallet_revive::Call::instantiate {
                value: 0,
                gas_limit: GAS_CONTRATO,
                storage_deposit_limit: DEPOSITO_CONTRATO,
                code_hash: H256::from_slice(&hex(&otra["instanciar:".len()..])),
                data: vec![],
                salt: None,
            })
        }
        otra if otra.starts_with("retirar_codigo:") => {
            RuntimeCall::Revive(pallet_revive::Call::remove_code {
                code_hash: H256::from_slice(&hex(&otra["retirar_codigo:".len()..])),
            })
        }
        otra if otra.starts_with("llamar_l20:") => RuntimeCall::Revive(pallet_revive::Call::call {
            dest: sp_core::H160::from_slice(&hex(&otra["llamar_l20:".len()..])),
            value: 0,
            gas_limit: frame_support::weights::Weight::from_parts(5_000_000_000, 128 * 1024),
            storage_deposit_limit: 0,
            data: vec![],
        }),
        otra if otra.starts_with("llamar:") => RuntimeCall::Revive(pallet_revive::Call::call {
            dest: sp_core::H160::from_slice(&hex(&otra["llamar:".len()..])),
            value: 0,
            gas_limit: GAS_CONTRATO,
            storage_deposit_limit: DEPOSITO_CONTRATO,
            data: vec![],
        }),
        "remark" => RuntimeCall::System(frame_system::Call::remark {
            remark: b"origin".to_vec(),
        }),
        "finalize_override" => {
            RuntimeCall::Governance(origin_chain_governance::Call::finalize_override {
                proposal_id: id,
            })
        }
        "uphold0" => RuntimeCall::Governance(origin_chain_governance::Call::uphold_council_veto {
            proposal_id: id,
            stake_weight: 0,
        }),
        otra if otra.starts_with("tesoro:") => {
            let (monto, etiqueta) = match otra["tesoro:".len()..].split_once(':') {
                Some((m, e)) => (m, format!("/{e}")),
                None => (&otra["tesoro:".len()..], String::new()),
            };
            let amount: u128 = monto
                .parse()
                .expect("tesoro:<monto en plancks>[:<etiqueta>]");
            let titulo = [b"e2e-rv17/titulo".as_slice(), etiqueta.as_bytes()].concat();
            RuntimeCall::Governance(origin_chain_governance::Call::submit_treasury_proposal {
                title_hash: sp_core::blake2_256(&titulo),
                body_hash: sp_core::blake2_256(b"e2e-rv17/cuerpo"),
                voting_period_blocks: origin_chain_governance::MIN_VOTING_PERIOD_BLOCKS,
                stake: origin_chain_governance::MIN_PROPOSAL_STAKE,
                recipient: bob(),
                amount,
            })
        }
        otra if otra.starts_with("votar:") => {
            let (id, peso) = otra["votar:".len()..]
                .split_once(':')
                .expect("votar:<id_hex>:<peso>");
            let id: [u8; 32] = hex(id).try_into().expect("el id son 32 bytes");
            RuntimeCall::Governance(origin_chain_governance::Call::cast_vote {
                proposal_id: origin_chain_governance::ProposalId(id),
                stance: origin_chain_types::VoteStance::Aye,
                stake_weight: peso.parse().expect("peso en plancks"),
            })
        }
        otra if otra.starts_with("finalizar:") => {
            let id: [u8; 32] = hex(&otra["finalizar:".len()..])
                .try_into()
                .expect("el id son 32 bytes");
            RuntimeCall::Governance(origin_chain_governance::Call::finalize_proposal {
                proposal_id: origin_chain_governance::ProposalId(id),
            })
        }
        "purgar_llaves" => RuntimeCall::Session(pallet_session::Call::purge_keys {}),
        "forzar_rotacion" => sudo(RuntimeCall::Validators(
            origin_chain_validators::Call::forzar_rotacion {},
        )),
        otra if otra.starts_with("alta_validador:") => sudo(RuntimeCall::Validators(
            origin_chain_validators::Call::add_validator {
                who: cuenta(&otra["alta_validador:".len()..]),
            },
        )),
        otra if otra.starts_with("estancada:") => {
            let (retraso, finalizado) = otra["estancada:".len()..]
                .split_once(':')
                .expect("estancada:<retraso>:<último bloque finalizado>");
            sudo(RuntimeCall::Grandpa(pallet_grandpa::Call::note_stalled {
                delay: retraso.parse().expect("retraso en bloques"),
                best_finalized_block_number: finalizado.parse().expect("número de bloque"),
            }))
        }
        otra if otra.starts_with("baja_validador:") => sudo(RuntimeCall::Validators(
            origin_chain_validators::Call::remove_validator {
                who: cuenta(&otra["baja_validador:".len()..]),
            },
        )),
        otra if otra.starts_with("set_keys:") => {
            let keys = origin_chain_runtime::opaque::SessionKeys::decode(
                &mut &hex(&otra["set_keys:".len()..])[..],
            )
            .expect("las llaves de author_rotateKeys");
            RuntimeCall::Session(pallet_session::Call::set_keys {
                keys,
                proof: vec![],
            })
        }
        // Registro de un DID de agente: la llave Ed25519 de nacimiento firma
        // AGENT_DID_REGISTER_DOMAIN || cuenta que envía (FIX-3). La semilla es de ENSAYO.
        otra if otra.starts_with("registrar_agente:") => {
            let par = par_ed25519(&otra["registrar_agente:".len()..]);
            let quien = cuenta_firmante().encode();
            let firma = par.sign(&origin_chain_agent_identity::agent_did_register_message(&quien));
            RuntimeCall::AgentIdentity(origin_chain_agent_identity::Call::register_agent_did {
                public_key: par.public().0,
                kind: origin_chain_types::AgentKind::AGI,
                co_authors_raw: vec![],
                signature: firma.0,
            })
        }
        // Rotación: la llave vigente y la nueva firman el mismo mensaje
        // (dominio || génesis || did || vigente || nueva || generación || cuenta que envía).
        otra if otra.starts_with("rotar_agente:") => {
            let partes: Vec<&str> = otra["rotar_agente:".len()..].split(':').collect();
            let [vigente, nueva, did, generacion, genesis] = partes[..] else {
                panic!("rotar_agente:<semilla vigente>:<semilla nueva>:<did>:<generación>:<génesis>")
            };
            let (vigente, nueva) = (par_ed25519(vigente), par_ed25519(nueva));
            let did: [u8; 32] = hex(did).try_into().expect("el DID son 32 bytes");
            let genesis: [u8; 32] = hex(genesis).try_into().expect("la génesis son 32 bytes");
            let mensaje = origin_chain_agent_identity::agent_key_rotate_message(
                &genesis,
                &did,
                &vigente.public().0,
                &nueva.public().0,
                generacion.parse().expect("generación"),
                &cuenta_firmante().encode(),
            );
            RuntimeCall::AgentIdentity(origin_chain_agent_identity::Call::rotate_agent_key {
                new_public_key: nueva.public().0,
                current_key_signature: vigente.sign(&mensaje).0,
                new_key_signature: nueva.sign(&mensaje).0,
            })
        }
        otra if otra.starts_with("transferir:") => {
            let (dest, monto) = otra["transferir:".len()..]
                .split_once(':')
                .expect("transferir:<cuenta>:<monto>");
            RuntimeCall::Balances(pallet_balances::Call::transfer_keep_alive {
                dest: MultiAddress::Id(cuenta(dest)),
                value: monto.parse().expect("monto en plancks"),
            })
        }
        otra if otra.starts_with("depositar:") => {
            RuntimeCall::Governance(origin_chain_governance::Call::treasury_deposit {
                amount: otra["depositar:".len()..]
                    .parse()
                    .expect("depositar:<monto en plancks>"),
            })
        }
        otra if otra.starts_with("pagar:") => {
            let (id, amount) = otra["pagar:".len()..]
                .split_once(':')
                .expect("pagar:<id_hex>:<monto>");
            let id: [u8; 32] = hex(id).try_into().expect("el id son 32 bytes");
            RuntimeCall::Sudo(pallet_sudo::Call::sudo {
                call: Box::new(RuntimeCall::Governance(
                    origin_chain_governance::Call::treasury_disbursement {
                        proposal_id: origin_chain_governance::ProposalId(id),
                        recipient: bob(),
                        amount: amount.parse().expect("monto en plancks"),
                    },
                )),
            })
        }
        otra => match otra.strip_prefix("set_code:") {
            Some(ruta) => {
                let code = std::fs::read(ruta).unwrap_or_else(|e| panic!("{ruta}: {e}"));
                RuntimeCall::Sudo(pallet_sudo::Call::sudo {
                    call: Box::new(RuntimeCall::System(frame_system::Call::set_code { code })),
                })
            }
            None => panic!(
                "llamada desconocida: {otra} (remark · finalize_override · uphold0 · \
                 set_code:<ruta> · tesoro:<monto> · pagar:<id_hex>:<monto> · \
                 votar:<id_hex>:<peso> · depositar:<monto> · finalizar:<id_hex>)"
            ),
        },
    }
}

fn extensiones(nonce: u32, tip: u128) -> TxExtension {
    (
        frame_system::CheckNonZeroSender::<Runtime>::new(),
        frame_system::CheckSpecVersion::<Runtime>::new(),
        frame_system::CheckTxVersion::<Runtime>::new(),
        frame_system::CheckGenesis::<Runtime>::new(),
        frame_system::CheckEra::<Runtime>::from(Era::Immortal),
        frame_system::CheckNonce::<Runtime>::from(nonce),
        frame_system::CheckWeight::<Runtime>::new(),
        pallet_transaction_payment::ChargeTransactionPayment::<Runtime>::from(tip),
        frame_metadata_hash_extension::CheckMetadataHash::<Runtime>::new(false),
        frame_system::WeightReclaim::<Runtime>::new(),
    )
}

/// La llave del firmante: //Alice salvo que ORIGIN_FIRMANTE diga otra derivación de desarrollo, u
/// ORIGIN_FIRMANTE_FICHERO una semilla de `generar_cuenta`.
fn par_firmante() -> sr25519::Pair {
    let uri = match std::env::var("ORIGIN_FIRMANTE_FICHERO") {
        Ok(ruta) => std::fs::read_to_string(&ruta)
            .expect("ORIGIN_FIRMANTE_FICHERO ilegible")
            .trim()
            .to_string(),
        Err(_) => std::env::var("ORIGIN_FIRMANTE").unwrap_or_else(|_| "//Alice".into()),
    };
    sr25519::Pair::from_string(&uri, None).expect("ORIGIN_FIRMANTE inválido")
}

fn cuenta_firmante() -> sp_runtime::AccountId32 {
    par_firmante().public().into()
}

/// Una llave Ed25519 de ENSAYO desde 32 bytes de semilla en hex. Nunca una llave de verdad.
fn par_ed25519(semilla: &str) -> sp_core::ed25519::Pair {
    let semilla: [u8; 32] = hex(semilla).try_into().expect("la semilla son 32 bytes");
    sp_core::ed25519::Pair::from_seed(&semilla)
}

fn firmar(call: RuntimeCall, nonce: u32, genesis: H256, spec: u32, tx: u32) -> UncheckedExtrinsic {
    let alice = par_firmante();
    let tx_ext = extensiones(nonce, 0);
    // Lo que pone el wallet: la versión que anuncia el RPC, no la que crea el storage.
    let implicito = ((), spec, tx, genesis, genesis, (), (), (), None, ());
    let payload = SignedPayload::<RuntimeCall, TxExtension>::from_raw(call, tx_ext, implicito);
    let firma = payload.using_encoded(|p| alice.sign(p));
    let (call, tx_ext, _) = payload.deconstruct();
    UncheckedExtrinsic::new_signed(
        call,
        MultiAddress::Id(alice.public().into()),
        MultiSignature::Sr25519(firma),
        tx_ext,
    )
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let modo = args.get(1).map(String::as_str).unwrap_or("");
    match modo {
        "plantilla_cotizacion" => {
            let cuenta = <[u8; 32]>::try_from(hex(&args[3])).expect("cuenta de 32 bytes");
            let nonce = args[4].parse().expect("nonce");
            let tip = args.get(5).map_or(0, |arg| arg.parse().expect("tip"));
            let xt = UncheckedExtrinsic::new_signed(
                llamada(&args[2]),
                MultiAddress::Id(cuenta.into()),
                MultiSignature::Sr25519(sr25519::Signature::from_raw([0; 64])),
                extensiones(nonce, tip),
            );
            println!("{}", sp_core::bytes::to_hex(&xt.encode(), false));
        }
        "firmar" => {
            let nonce: u32 = args[3].parse().expect("nonce");
            let genesis = H256::from_slice(&hex(&args[4]));
            let spec = args
                .get(5)
                .map_or(VERSION.spec_version, |v| v.parse().expect("spec"));
            let tx = args
                .get(6)
                .map_or(VERSION.transaction_version, |v| v.parse().expect("tx"));
            let xt = firmar(llamada(&args[2]), nonce, genesis, spec, tx);
            // Hex completo: `HexDisplay` recorta con «...» pasados 1024 bytes, y un
            // `set_code` lleva el runtime entero (MB).
            println!("{}", sp_core::bytes::to_hex(&xt.encode(), false));
        }
        "eventos" => {
            let bytes = hex(&args[2]);
            let eventos = Vec::<EventRecord<RuntimeEvent, H256>>::decode(&mut &bytes[..])
                .expect("System::Events");
            // La fase va delante: dice a qué extrinsic pertenece cada evento.
            for e in eventos {
                println!("{:?} · {:?}", e.phase, e.event);
            }
        }
        "llaves_de_desarrollo" => {
            use sp_core::{crypto::DEV_PHRASE, ed25519};
            let mut uris = vec![DEV_PHRASE.to_string()];
            for n in ["Alice", "Bob", "Charlie", "Dave", "Eve", "Ferdie", "One", "Two"] {
                uris.push(format!("//{n}"));
                uris.push(format!("//{n}//stash"));
            }
            for uri in &uris {
                let sr = sr25519::Pair::from_string(uri, None).expect("uri de desarrollo");
                let ed = ed25519::Pair::from_string(uri, None).expect("uri de desarrollo");
                let corta = if uri == DEV_PHRASE { "<frase de desarrollo>" } else { uri.as_str() };
                println!("sr25519 {corta} 0x{}", sp_core::hexdisplay::HexDisplay::from(&sr.public().0));
                println!("ed25519 {corta} 0x{}", sp_core::hexdisplay::HexDisplay::from(&ed.public().0));
            }
        }
        "llave_ed25519_fuerte" => {
            let b = hex(&args[2]);
            let llave: [u8; 32] = b.as_slice().try_into().expect("32 bytes");
            if origin_chain_agent_identity::is_strong_ed25519_key(&llave) {
                println!("fuerte");
            } else {
                println!("debil");
                std::process::exit(1);
            }
        }
        "llave_de_orden_pequeno" => {
            use curve25519_dalek::edwards::CompressedEdwardsY;
            let b = hex(&args[2]);
            let llave: [u8; 32] = b.as_slice().try_into().expect("32 bytes");
            match CompressedEdwardsY(llave).decompress() {
                Some(punto) if punto.is_small_order() => {
                    println!("pequeno");
                    std::process::exit(1);
                }
                _ => println!("no"),
            }
        }
        "generar_cuenta" => {
            use sp_core::crypto::Ss58Codec;
            use std::io::Write;
            use std::os::unix::fs::{DirBuilderExt, OpenOptionsExt};
            let ruta = std::path::Path::new(args.get(2).expect("generar_cuenta <ruta de la semilla>"));
            if let Some(dir) = ruta.parent() {
                std::fs::DirBuilder::new()
                    .recursive(true)
                    .mode(0o700)
                    .create(dir)
                    .expect("no se puede crear la carpeta de la semilla");
            }
            let mut f = std::fs::OpenOptions::new()
                .write(true)
                .create_new(true)
                .mode(0o600)
                .open(ruta)
                .expect("la semilla ya existe o no se puede crear: no se pisa una semilla");
            let (par, semilla) = sr25519::Pair::generate();
            writeln!(f, "0x{}", sp_core::hexdisplay::HexDisplay::from(&semilla))
                .expect("no se pudo escribir la semilla");
            println!(
                "sr25519 publica 0x{}",
                sp_core::hexdisplay::HexDisplay::from(&par.public().0)
            );
            println!("ss58 (42)       {}", par.public().to_ss58check());
        }
        "codigo_minimo" => {
            let c = codigo_minimo();
            println!("bytes  {}", c.len());
            println!("keccak 0x{}", sp_core::hexdisplay::HexDisplay::from(&sp_core::keccak_256(&c)));
            println!("hex    {}", sp_core::bytes::to_hex(&c, false));
        }
        // La llave pública Ed25519 y el DID de nacimiento de una semilla de ENSAYO (32 bytes en hex).
        "agente" => {
            let par = par_ed25519(&args[2]);
            let llave = par.public().0;
            println!("ed25519 publica 0x{}", sp_core::hexdisplay::HexDisplay::from(&llave));
            println!(
                "did 0x{}",
                sp_core::hexdisplay::HexDisplay::from(&origin_chain_agent_identity::derive_did(&llave).0)
            );
        }
        "cuenta" => {
            use sp_core::crypto::Ss58Codec;
            let uri = format!(
                "{}{}",
                args[2],
                args.get(3).map(String::as_str).unwrap_or("")
            );
            let par = sr25519::Pair::from_string(&uri, None).expect("frase o derivación inválida");
            let publica = par.public();
            println!(
                "sr25519 publica 0x{}",
                sp_core::hexdisplay::HexDisplay::from(&publica.0)
            );
            println!("ss58 (42)       {}", publica.to_ss58check());
        }
        "verificar" => {
            use sp_runtime::traits::Checkable;
            let bytes = hex(&args[2]);
            let genesis = H256::from_slice(&hex(&args[3]));
            let xt = UncheckedExtrinsic::decode(&mut &bytes[..]).expect("extrinsic");
            let json = origin_chain_runtime::genesis_config_presets::get_preset(
                &sp_genesis_builder::PresetId::from(sp_genesis_builder::DEV_RUNTIME_PRESET),
            )
            .expect("preset development");
            let mut ext = sp_io::TestExternalities::new_empty();
            ext.execute_with(|| {
                frame_support::genesis_builder_helper::build_state::<
                    origin_chain_runtime::RuntimeGenesisConfig,
                >(json)
                .expect("estado del génesis");
                frame_system::Pallet::<Runtime>::set_block_number(5);
                frame_system::BlockHash::<Runtime>::insert(0, genesis);
                let r = xt.check(&frame_system::ChainContext::<Runtime>::default());
                println!("check del runtime: {:?}", r.map(|_| "firma aceptada"));
            });
        }
        _ => panic!("modo: firmar · eventos · verificar · cuenta · codigo_minimo (ver la cabecera del fichero)"),
    }
}
