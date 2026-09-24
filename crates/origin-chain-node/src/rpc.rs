//! Origin Chain node RPC (Slice 4 Paso 4c).
//!
//! Patrón estándar solochain-template `polkadot-stable2509-3`. Expone System
//! (account nonce) + TransactionPayment (fee queries) sobre el client del node.

use std::sync::Arc;

use jsonrpsee::RpcModule;
use sc_transaction_pool_api::TransactionPool;

use crate::service::FullClient;

// El client es CONCRETO (`FullClient`), no un `C` genérico como en el template.
//
// El template puede ser genérico porque su node trabaja sobre `opaque::Block`, que no
// menciona la cuenta. El nuestro trabaja sobre el `Block` completo del runtime (sobre
// él están los `impl_runtime_apis!`), y ese tipo lleva dentro `ChainAccountId`, que es
// una PROYECCIÓN: `<<MultiSignature as Verify>::Signer as IdentifyAccount>::AccountId`.
// Dentro de un where-clause genérico rustc no la normaliza a `AccountId32`: el bound
// `C: ProvideRuntimeApi<Block>` queda escrito con una forma del tipo y `System` lo
// pide con la otra, y el compilador informa de que un bound declarado en la propia
// firma «no se satisface» (6 errores, medido el 2026-09-23). Con el tipo concreto no
// hay nada que normalizar en el param-env y los bounds se comprueban sobre el client
// real — que es además el único que este node construye.

/// Dependencias completas para construir los RPC del node.
pub struct FullDeps<P> {
    /// El client del node.
    pub client: Arc<FullClient>,
    /// El transaction pool del node.
    pub pool: Arc<P>,
}

/// Instancia los RPC handlers completos (System + TransactionPayment).
pub fn create_full<P>(
    deps: FullDeps<P>,
) -> Result<RpcModule<()>, Box<dyn std::error::Error + Send + Sync>>
where
    P: TransactionPool + 'static,
{
    use pallet_transaction_payment_rpc::{TransactionPayment, TransactionPaymentApiServer};
    use substrate_frame_rpc_system::{System, SystemApiServer};

    let mut module = RpcModule::new(());
    let FullDeps { client, pool } = deps;

    module.merge(System::new(client.clone(), pool).into_rpc())?;
    module.merge(TransactionPayment::new(client).into_rpc())?;

    Ok(module)
}
