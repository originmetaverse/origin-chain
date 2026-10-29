//! # Opaque types canonical — pre-genesis identification para node binary
//!
//! `opaque` types canonical son aquellos que el **node** consume sin necesidad
//! de saber detalles del runtime composition. Pattern canonical Substrate: el
//! node binary identifica session keys + block headers sin importar qué pallets
//! exact se composen runtime-side.
//!
//! Esto permite **forkless runtime upgrades canonical**: el node ejecuta WASM
//! runtime mientras los opaque types canonical permanecen wire-compatible.
//!
//! ## Filosofía canonical
//!
//! David canon 2026-05-14 *"la libertad infinita acota solo donde empieza la
//! del otro"* — el opaque types son la frontera canonical entre node sovereignty
//! (puede correr cualquier runtime WASM compatible) + runtime sovereignty (puede
//! evolucionar pallets sin breakar node binaries).

use sp_runtime::{generic, impl_opaque_keys};

/// El extrinsic que ve el NODO: bytes sin interpretar. Sólo el WASM los decodifica.
///
/// Hasta el 2026-10-28 el node trabajaba sobre el `Block` completo del runtime y decodificaba
/// cada extrinsic con los tipos NATIVOS con que se compiló. Un `set_code` que añadía una
/// llamada no servía: el pool del node rechazaba la llamada nueva («Could not decode
/// `RuntimeCall::Governance.0`: variant doesn't exist») antes de que llegara al runtime.
/// Además, un node viejo no podía importar un bloque que la llevara. Se midió en el ensayo de
/// RV17, firmando `submit_treasury_proposal` contra un node de spec 16 subido a 18.
///
/// Los bytes son los mismos: el `UncheckedExtrinsic` ya va prefijado por su largo, que es lo
/// que lee `OpaqueExtrinsic`. Los bloques y la base de datos no cambian.
pub use sp_runtime::OpaqueExtrinsic as UncheckedExtrinsic;
/// La cabecera, idéntica a la del runtime: el hash de un bloque no depende de este cambio.
pub type Header = crate::Header;
/// El bloque que usa el node.
pub type Block = generic::Block<Header, UncheckedExtrinsic>;

// Slice 2e Layer 5 fix: import Vec for no_std impl_opaque_keys macro expansion.
extern crate alloc;
use alloc::vec::Vec;

impl_opaque_keys! {
    /// Canonical session keys para Origin Chain validators canonical.
    ///
    /// Cada validator canonical posee:
    /// - **`aura`**: `AuraId` (sr25519) para slot signing canonical block production
    /// - **`grandpa`**: `GrandpaId` (Ed25519) para finality voting canonical
    ///
    /// Estos keys canonical se rotan periódicamente per Phase 1.5 `pallet_session`
    /// canonical (4-hour epochs per CHN-1). Pre-Phase 1.5 = static keys canonical
    /// definidos en genesis chain_spec.
    pub struct SessionKeys {
        pub aura: crate::Aura,
        pub grandpa: crate::Grandpa,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Runtime, RuntimeCall, TxExtension};
    use parity_scale_codec::{Decode, Encode};
    use sp_core::{sr25519, Pair, H256};
    use sp_runtime::generic::{Era, SignedPayload};
    use sp_runtime::traits::{Block as BlockT, Header as HeaderT};
    use sp_runtime::{MultiAddress, MultiSignature};

    /// Un extrinsic firmado por //Alice como lo firma un wallet, con una llamada de RV17.
    fn firmado() -> (crate::UncheckedExtrinsic, Vec<u8>) {
        let alice = sr25519::Pair::from_string("//Alice", None).expect("//Alice");
        let tx_ext: TxExtension = (
            frame_system::CheckNonZeroSender::<Runtime>::new(),
            frame_system::CheckSpecVersion::<Runtime>::new(),
            frame_system::CheckTxVersion::<Runtime>::new(),
            frame_system::CheckGenesis::<Runtime>::new(),
            frame_system::CheckEra::<Runtime>::from(Era::Immortal),
            frame_system::CheckNonce::<Runtime>::from(0),
            frame_system::CheckWeight::<Runtime>::new(),
            pallet_transaction_payment::ChargeTransactionPayment::<Runtime>::from(0),
            frame_metadata_hash_extension::CheckMetadataHash::<Runtime>::new(false),
            frame_system::WeightReclaim::<Runtime>::new(),
        );
        let genesis = H256::repeat_byte(7);
        let v = crate::VERSION;
        let implicito = (
            (),
            v.spec_version,
            v.transaction_version,
            genesis,
            genesis,
            (),
            (),
            (),
            None,
            (),
        );
        let call =
            RuntimeCall::Governance(origin_chain_governance::Call::submit_treasury_proposal {
                title_hash: [1u8; 32],
                body_hash: [2u8; 32],
                voting_period_blocks: origin_chain_governance::MIN_VOTING_PERIOD_BLOCKS,
                stake: origin_chain_governance::MIN_PROPOSAL_STAKE,
                recipient: sp_runtime::AccountId32::new([3u8; 32]),
                amount: 5,
            });
        let llamada = call.encode();
        let payload = SignedPayload::<RuntimeCall, TxExtension>::from_raw(call, tx_ext, implicito);
        let firma = payload.using_encoded(|p| alice.sign(p));
        let (call, tx_ext, _) = payload.deconstruct();
        let xt = crate::UncheckedExtrinsic::new_signed(
            call,
            MultiAddress::Id(alice.public().into()),
            MultiSignature::Sr25519(firma),
            tx_ext,
        );
        (xt, llamada)
    }

    /// El node lee como `opaque::Block` lo que el runtime escribió como `crate::Block`, con los
    /// mismos bytes y el mismo hash. Es lo que permite cambiar el binario de un validador
    /// sobre su base de datos vieja (ensayado en la rp1 el 2026-10-28: 39 273 bloques
    /// sincronizados desde cero y los mismos hashes en 8 alturas).
    #[test]
    fn el_bloque_opaco_es_el_mismo_bloque() {
        let (xt, _) = firmado();
        let header = crate::Header::new(
            7,
            Default::default(),
            Default::default(),
            H256::repeat_byte(9),
            Default::default(),
        );
        let completo = crate::Block::new(header, alloc::vec![xt.clone()]);
        let bytes = completo.encode();
        let opaco = Block::decode(&mut &bytes[..]).expect("el node lo lee");
        assert_eq!(opaco.encode(), bytes, "mismos bytes");
        assert_eq!(
            opaco.header().hash(),
            completo.header().hash(),
            "mismo hash"
        );
        assert_eq!(opaco.extrinsics()[0].encode(), xt.encode());
    }

    /// Y por qué hace falta: con una llamada que el runtime nativo no conoce (aquí,
    /// Governance 99), los tipos nativos no decodifican el extrinsic y el opaco sí. El node
    /// viejo rechazaba así, en su pool, la llamada 16 que añadía `set_code`.
    #[test]
    fn el_node_opaco_no_necesita_conocer_la_llamada() {
        let (xt, llamada) = firmado();
        let mut bytes = xt.encode();
        let pos = bytes
            .windows(llamada.len())
            .position(|w| w == llamada)
            .expect("la llamada");
        assert_eq!(
            &bytes[pos..pos + 2],
            &[10, 16],
            "Governance (10), llamada 16"
        );
        assert!(crate::UncheckedExtrinsic::decode(&mut &bytes[..]).is_ok());
        bytes[pos + 1] = 99;
        assert!(
            crate::UncheckedExtrinsic::decode(&mut &bytes[..]).is_err(),
            "los tipos nativos no conocen la llamada 99"
        );
        let opaco = UncheckedExtrinsic::decode(&mut &bytes[..]).expect("el opaco no la mira");
        assert_eq!(opaco.encode(), bytes);
    }
}
