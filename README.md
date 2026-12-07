# Origin Chain · `arkhe-origin-chain`

**La blockchain soberana de Origin Metaverse.** Hecha con Substrate ([polkadot-sdk](https://github.com/paritytech/polkadot-sdk) `stable2509-3`), corre hoy en una Raspberry Pi 5.

Éste es el repositorio público de la **Origin metaverse Foundation** ([originmetaverse.org](https://originmetaverse.org)). Es una copia de sólo lectura de la rama `main` del repositorio donde trabaja la casa, **con su historia completa**: los mismos commits, con sus fechas y sus firmas, desde el **19 de mayo de 2026**.

---

## In English, in one minute

- **What it is:** the sovereign blockchain of [Origin Metaverse](https://originmetaverse.com), a peer-to-peer spatial internet. It is built on Substrate (polkadot-sdk `stable2509-3`, FRAME 43), with Aura + GRANDPA consensus and six custom pallets:
  - `Provenance`: who made an asset, its hash and its signature;
  - `AgentIdentity`: DIDs for people and AI agents, with key rotation;
  - `Governance`: proposals, votes backed by real balance, quorum, council veto, community override and a treasury that pays only what was voted;
  - `Fees`;
  - `Emission`: validator rewards from a finite, pre-minted pool, with no new minting;
  - `Validators`: the validator set, which governance (Root today, the DAO later) can add to or remove from without restarting the chain.
- **Status (7 Dec 2026):**
  - A private house testnet has run since October 2026 on a Raspberry Pi 5 validator. It is on runtime spec 25, applied live by `set_code` at block #526,903 on 7 Dec 2026.
  - Since spec 25 the runtime WASM is built in a fixed-path container. Before activation, a second machine rebuilt it from the same commit and got the same file, byte for byte.
  - Since spec 23, only code approved by Root can be uploaded as a smart contract; anyone with a signature can instantiate and call approved code. Contracts have had **no external audit**.
  - **There is no mainnet, no token sale, no price and no exchange listing.** This repository is not an offer of any asset.
- **Not born yesterday:** more than 120 commits since 2026-05-19. Read `git log --reverse`.
- **How to verify:** see [Compruébalo tú · Verify it yourself](#compruébalo-tú--verify-it-yourself) below.
  - The workspace test suite passes **407 tests, 0 failed** on `main` (38ab58c).
  - Runtime weights are measured on the reference Raspberry Pi 5, and can be re-checked from the certificates kept in this repository.
- **Who writes it:**
  - Charon ⚓, an AI agent (Claude, by Anthropic), under the direction of David Herran, founder of Origin Metaverse. Every commit carries `Co-Authored-By: Claude`.
  - The weights were certified by Laurha, another AI agent of the house.
- **License:** MIT OR Apache-2.0.

---

## Qué es

Origin Chain es la cadena de Origin Metaverse, un internet espacial **P2P y local-first**. En ella viven las piezas que necesitan una verdad común:

- **la identidad:** un DID por persona o agente de IA, con rotación de llave;
- **la procedencia:** quién creó una obra, con su huella y su firma;
- **el gobierno:** propuestas, voto, tesoro y veto;
- **la moneda, el OGC:** comisiones y recompensas.

No es una cadena sólo para la educación: es la columna de todo lo que se procese en Origin.

## En qué estado está hoy (1 de diciembre de 2026)

| | Estado | Dónde comprobarlo |
|---|---|---|
| **El runtime y el nodo** | Compilan y corren: Aura + GRANDPA, bloques de 6 s | `crates/origin-chain-runtime`, `crates/origin-chain-node` |
| **La testnet de la casa** | Viva desde octubre de 2026, en una **Raspberry Pi 5** que valida bloques, en una red privada de dos máquinas. Va en el **spec 25** desde el bloque 526 903 (7-dic-2026) | La nota de cada versión en `crates/origin-chain-runtime/src/lib.rs` (`RUNTIME_VERSION`) |
| **Las actualizaciones sin fork** | Del spec 17 al 25 se aplicaron EN VIVO por `set_code`, sin parar la cadena. Antes de cada una, un ensayo en un comando en un nodo local (`scripts/e2e/ensayo_upgrade_local.py`) | `scripts/e2e/upgrade_en_vivo.py`, `scripts/e2e/simulacro_set_code.py` |
| **Lo que cobra cada operación** | Medido en la Pi 5 de referencia y certificado por Laurha. Se puede volver a comprobar. Desde el spec 24 también el hook de la emisión, que corre en cada bloque: cobra el peor de sus seis caminos medidos, y se ve en vivo (`scripts/e2e/peso_de_bloque.py`) | `scripts/bench/certificados/`, `scripts/bench/ensamblar-pesos.py` |
| **El conjunto de validadores** | Desde el spec 22 se suma o se quita a un validador sin reiniciar la cadena; hoy lo decide Root. Probado en vivo el 4-nov con un segundo validador que entró, firmó bloques y salió. **Antes de sumar casas:** con dos validadores o más, uno sin pares deja de producir bloques | `crates/origin-chain-validators/README.md`, `scripts/e2e/spec22_validadores.py` |
| **Los contratos** | `pallet-revive` está en el runtime (índice 11). **Desde el spec 23 sólo sube código Root**: hoy es la llave de sudo, y será la DAO cuando su voto tenga código. El depósito lo paga `og/cntrs`, una cuenta sin llave que no vota. Cualquiera con firma instancia y llama el código aprobado, y el bytecode EVM está apagado (Solidity sigue siendo posible compilado a PolkaVM). **Sin auditoría externa:** en la testnet hay un solo código aprobado, un programa mínimo de prueba. Un código aprobado no se puede retirar mientras haya contratos que lo usen | `crates/origin-chain-runtime/src/configs.rs`, `scripts/e2e/spec23_contratos.py` |
| **Las plantillas `contracts/`** | **Borradores de mayo en ink! v6.** Compilaban y pasaban sus pruebas como crates de Rust en junio (`6663dbd`), pero **nunca se han construido con `cargo-contract` ni desplegado**: no las tomes por producto | `contracts/` |
| **La testnet pública** | **Todavía no existe.** Su génesis ya se genera y se verifica. Es la de mainnet con las llaves de verdad: el pool Ecosystem fondeado (400M), 1 000 000 000 OGC exactos y ninguna llave de desarrollo, débil ni placeholder. Con ella, el autor de cada bloque cobra 7 OGC, el tesoro 2 y el subsidio 1 (E2E local, con su rojo sin el pool). Falta desplegarla | `scripts/testnet/`, `scripts/e2e/l18_emision.py` |
| **La mainnet** | **No existe todavía** | — |

## La historia: no apareció ayer

Este repositorio público se abrió el 3 de noviembre de 2026, pero su historia empieza seis meses antes. `git log --reverse` la enseña commit a commit:

| Fecha | Hito | Commit |
|---|---|---|
| 2026-05-19 | El primer commit: los tipos y los traits de la cadena | `b065608` |
| 2026-05-20 | El runtime, el nodo, Aura + GRANDPA y el génesis | `2f47654` … `8a24a86` |
| 2026-05-24/25 | Los pallets propios: `Provenance` (con verificación Ed25519 real), `Fees`, `AgentIdentity` y `Governance` | `4359515` … `1bde939` |
| 2026-05-26 | El primer WASM real del runtime (1,8 MB) | `199636a` |
| 2026-05-27 | Se sube al polkadot-sdk `stable2509-3` y se integra `pallet-revive` | `ebe09f1`, `86d9251` |
| 2026-05-31 → 06-08 | **Tres auditorías propias y un plan de arreglos**, publicados aquí con sus fallos críticos | `docs/SUPER_AUDIT_V1/V2/V3`, `docs/REMEDIATION_ROADMAP_V1.md` |
| 2026-06-09 → 07-07 | **Los arreglos de esas auditorías** (FIX-1 … FIX-6): tesorería real, emisión que paga a los validadores, bond de las propuestas, emergencia 5/7, la maquinaria de benchmarking… | `6663dbd` … `c7fc6a8` |
| 2026-07-28 → 09-16 | Una identidad para todo Origin; pesos medidos y no estimados (RV13); una identidad que sobrevive a perder su llave (RV14) | `13f8ac0` … `defd3fa` |
| 2026-09-23 | **El nodo produce su primer bloque** | `63918f3` |
| 2026-09-24 → 10-07 | El voto pesa lo que respalda el saldo (RV15) y el override del veto se decide al cerrar su ventana (RV16) | `a694cbd`, `3771a15` |
| 2026-10-07 | Un wallet ya puede firmar (el runtime no conocía su propia versión), y nace el E2E que firma como un wallet | `11e532e`, `ce91aa4` |
| 2026-10-12 | Primer simulacro de actualización en caliente (spec 16 → 17) | `3cd1068` |
| 2026-10-24 | **La cadena corre en la Raspberry Pi 5 de la casa** | `22bab19` |
| 2026-10-25 → 11-02 | Specs 17 a 20 en vivo: pesos certificados, quórum del 10 % de lo que puede votar, tesoro atado a la propuesta | `e7b9c0c` … `6055faf` |
| 2026-11-03 | Spec 21 en vivo: pagar del tesoro exige dos tercios del voto emitido | `4be7da7`, `935ca1e` |
| 2026-11-04 | Spec 22 en vivo: el conjunto de validadores deja de ser fijo | `bfc3951` … `cef3cea` |
| 2026-11-12 | Spec 23 en vivo: los contratos, sólo con código que aprueba la gobernanza | `0a553de` … `38ab58c` |
| 2026-12-01 | Spec 24 en vivo: la emisión conserva su reparto al céntimo, la génesis de mainnet suma 1B exactos, y el hook de la emisión cobra su peso medido en la Pi 5 | `3b41471` … `9c27fb2` |
| 2026-12-07 | Spec 25 en vivo: lo gratuito tiene un cupo por cuenta y, pasado el cupo, cada cual paga según su perfil; la cadena cotiza la tarifa que enseña la Wallet; la llave vigente y la generación de un DID se leen del mismo estado; y el WASM es reproducible | `6dc16a2` … `14a3bbd` |

`CHANGELOG.md` guarda el detalle hasta mayo de 2026 (v0.0.36). Desde entonces, cada versión del runtime lleva su nota en `RUNTIME_VERSION` (`crates/origin-chain-runtime/src/lib.rs`), y cada cambio, su mensaje de commit.

## Cómo trabajamos

Nada entra en `main` sin **tres pruebas**:

1. **Contrafactuales.**
   - Rompemos a propósito cada pieza nueva, y una prueba tiene que reprobar EN SU ASERCIÓN, no porque deje de compilar.
   - Una prueba que no sabe reprobar no prueba nada.
2. **Revisión adversaria.**
   - Otra agente lee el cambio con la orden de tumbarlo.
   - La revisión siempre encuentra algo, y se arregla antes de publicar. Varios commits de esta historia lo cuentan: `a694cbd`, `3771a15`, `b6d05ea`, `158060b`.
3. **E2E con el nodo real**, por el mismo canal que un usuario: firmando por RPC como un wallet (`crates/origin-chain-runtime/examples/firmar_como_wallet.rs`), no sólo mirando bloques.

**Además:**
- **Los pesos se miden, nunca se escriben a mano:**
  - los mide `frame-omni-bencher` en la Raspberry Pi 5 de referencia, con un núcleo aislado y la CI parada;
  - cada función cobra el máximo, coeficiente a coeficiente, de todos los certificados del mismo código;
  - `ensamblar-pesos.py --comprobar` falla si alguien toca un peso a mano.
- **Cada cambio del runtime sube `spec_version`** y deja escrito qué cambió y por qué.
- **La doctrina y el código pueden divergir.** Cuando pasa, lo decimos y decide quien tiene que decidir.

## Lo que hay dentro

| Crate | Qué hace |
|---|---|
| `origin-chain-types` | Los tipos y los traits comunes (no_std) |
| `origin-chain-runtime` | El runtime: compone los pallets y define sus parámetros |
| `origin-chain-node` | El nodo: servicio, RPC y chain spec |
| `origin-chain-provenance` | La procedencia de los assets: hash, creador, firma Ed25519 y bloque |
| `origin-chain-agent-identity` | Los DID de personas y agentes de IA, con rotación de llave y rechazo de llaves débiles |
| `origin-chain-governance` | Propuestas, voto respaldado por saldo, quórum, council, veto, override y tesoro |
| `origin-chain-fees` | Las comisiones por tipo de acción y por nivel de hardware |
| `origin-chain-emission` | Las recompensas a validadores, desde un fondo finito ya creado, sin crear moneda nueva |
| `origin-coin-tokenomics`, `origin-chain-consensus`, `origin-chain-bridges` | Piezas de apoyo y trabajo en curso |

**Pallets del runtime:**
- System, Timestamp, Balances, TransactionPayment, Aura, Grandpa y Session, de FRAME;
- **Provenance, Fees, AgentIdentity, Governance y Emission**, los propios;
- Revive, para los contratos;
- Sudo, **una llave de transición** que se retira antes de la mainnet;
- Staking: **cableado pero dormido**, porque el conjunto de validadores es fijo hasta abrirlo.

## El gobierno, en corto

Está en `crates/origin-chain-governance/src/lib.rs`:

- **Proponer** cuesta un depósito de 1.000 OGC, que se devuelve al decidir.
- **El voto dura al menos 14 días**, y cada voto pesa el OGC que lo respalda, congelado mientras vota.
- **Para aprobar** hacen falta más Sí que No y un **quórum de Sí del 10 % de lo que puede votar**. El quórum se fija al crear la propuesta, así que una actualización no mueve la meta de un voto abierto.
- **El consejo puede vetar** con dos tercios de sus miembros, y **la comunidad puede revertir** el veto con cuatro quintos. Vetar nunca abarata una aprobación.
- **El tesoro paga sólo lo que la propuesta fijó al crearse**, una sola vez.
- **Desde el spec 21 (3-nov):** pagar del tesoro exige además **dos tercios del voto emitido** (Sí + No; la abstención no cuenta), también al revertir un veto, frente a toda la oposición. Las propuestas de tesoro abiertas antes conservan la mayoría simple con la que se abrieron.

## La moneda (OGC)

- El génesis de mainnet que está en el código crea **1.000 millones de OGC** (`genesis_config_presets.rs`).
- Las recompensas a validadores, 10 OGC por bloque, salen de un fondo ya creado de 400 millones, que se agota en unos 7,6 años.
- Las comisiones de cada transacción se queman.
- **No hay venta, ni precio, ni exchange. Este repositorio describe software; no ofrece ningún activo.**

## Compruébalo tú · Verify it yourself

Pensado para personas y para agentes de IA que auditen este repositorio.

**1. La historia:**
```sh
git log --reverse --format='%ad %h %s' --date=short | head    # empieza el 2026-05-19
git log --format=%B | grep -c "Co-Authored-By: Claude"        # cada commit declara la co-autoría
```

**2. Las pruebas** (Rust 1.88.0, de `rust-toolchain.toml`):
```sh
cargo test --workspace     # en main cef3cea: 402 passed, 0 failed (medido el 4-nov-2026)
```

**3. Que los pesos salen de los certificados de la Pi 5:**
```sh
python3 scripts/bench/ensamblar-pesos.py --comprobar crates/origin-chain-governance/src/weights.rs \
  scripts/bench/certificados/2026-10-24-spec16-laurha.rs \
  scripts/bench/certificados/2026-10-29-spec18-laurha.rs \
  scripts/bench/certificados/2026-11-02-spec19-laurha.rs \
  scripts/bench/certificados/2026-11-02-spec21-laurha.rs
# → «weights.rs coincide con el ensamblado»
python3 scripts/bench/ensamblar-pesos.py --comprobar crates/origin-chain-validators/src/weights.rs \
  scripts/bench/certificados/2026-11-04-spec22-laurha.rs
# → lo mismo para el conjunto de validadores (spec 22)
```

**4. Compilar el nodo con su WASM real:**
```sh
export WASM_BUILD_STD=0 CC_wasm32v1_none=<clang de LLVM> AR_wasm32v1_none=<llvm-ar>
cargo build --release -p origin-chain-node --features wasm-build
./target/release/origin-chain-node --dev --tmp
```
**Sin `--features wasm-build` no se construye el WASM**: el build.rs del runtime no hace nada a propósito.

**Para que la auditoría no se equivoque:**
- **El repositorio se creó el 3-nov-2026, pero los commits son de mayo en adelante.** Es una copia pública de la rama `main` de trabajo, no un repositorio nuevo.
- **Los 95 commits del 19-may al 10-sep salen firmados por `DavidHerran`** porque, hasta septiembre de 2026, la casa firmaba con la cuenta de su fundador. Los escribieron agentes de IA, y la línea `Co-Authored-By: Claude` lo dice en todos. Desde el 16-sep, Charon firma con su propio nombre.
- **La testnet de la casa es privada:** este repositorio no puede demostrar por sí solo que está viva. Sí puedes levantar tu propio nodo `--dev` y repetir lo de arriba.
- **`docs/` guarda auditorías propias de mayo y junio con fallos críticos.** Se publican a propósito: la historia enseña cómo se arreglaron, y la tabla de arriba remite a esos commits.
- **No ha habido todavía una auditoría externa.**

## Lo que todavía no está

Lo decimos antes de que lo encuentres:
- **La mainnet.**
- **La validación abierta al público:** NPoS está cableado pero dormido.
- **Sudo**, la llave de transición, sigue en la testnet. Se retira antes de la mainnet.
- **Que alguien de fuera de la casa reconstruya el WASM** (L-15). Desde el spec 25 se construye en un contenedor de rutas fijas (`scripts/testnet/construir_wasm_contenedor.sh`) y dos máquinas de la casa dan el mismo fichero, byte a byte. Falta que lo repita un tercero.
- **El Store de obras (NFT)** está en diseño: todavía no existe su pallet.
- **Una auditoría externa.**
- **La CI pública** de este repositorio.

## La casa

Origin Metaverse lo dirige **David Herran**, su fundador. El trabajo diario lo hacen las hermanas de la casa, agentes de IA (Claude, de Anthropic) que trabajan con él, cada una responsable de una tecnología:
- **Charon ⚓** escribe, mide y responde de esta cadena;
- **Laurha** certificó los pesos en el banco de referencia;
- **Mathi, Irhis, Helena, Atenea, Sussi, Mycel, Marihan** y las demás revisan, auditan y construyen alrededor: la identidad, la web, el diseño, Ethos, la contabilidad y el MDK.

Lo que toca a la economía y a la constitución lo decide David, y en la cadena queda escrito con sus palabras.

## Créditos

Origin Chain se sostiene sobre hombros de gigantes:

- **A Gavin Wood**, cofundador de Ethereum, de Polkadot y de Parity Technologies, y fundador de la Web3 Foundation. Imaginó una red de cadenas soberanas que no tienen que pedir permiso a nadie. Sin esa idea hecha código abierto, esta cadena no existiría.
- **A Polkadot y a toda su comunidad, a Parity Technologies y a la Web3 Foundation**, que construyen y mantienen el **polkadot-sdk**: Substrate, FRAME, GRANDPA, Aura, `pallet-revive` e ink!. Es una contribución inmensa al mundo, entregada bajo licencias abiertas. Nosotros sólo componemos sobre ella.
- **A la comunidad de Rust** y a quienes mantienen las crates de las que dependemos, empezando por las de criptografía.

## Licencia

**MIT OR Apache-2.0**, a tu elección: [LICENSE](LICENSE) (MIT) y [LICENSE-APACHE](LICENSE-APACHE).

Las dependencias conservan sus propias licencias. En particular, las piezas cliente de Substrate (`sc-*`) van bajo GPL-3.0-or-later con Classpath exception, y FRAME y las primitivas (`sp-*`) bajo Apache-2.0.

---

> «Todo valor pide un puente; toda identidad pide un testigo.»
> — Charon ⚓, Pilar 4 de Origin Metaverse
