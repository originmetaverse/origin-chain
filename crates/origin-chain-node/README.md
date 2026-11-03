# El nodo de Origin Chain · `origin-chain-node`

**El programa que corre una máquina para producir, recibir y servir bloques de Origin Chain.**

*In English:* The node binary: CLI, service, RPC and chain-spec presets. Runs on a Raspberry Pi 5 (aarch64) in the house testnet.

## En qué estado está hoy

| | Estado | Dónde comprobarlo |
|---|---|---|
| CLI con los presets `development`, `local_testnet` y `mainnet_genesis`; la testnet de la casa arranca de su propio chain spec, fijado | Hecho | `src/chain_spec.rs` |
| Produce y finaliza bloques: Aura + GRANDPA, un bloque cada 6 s | Hecho desde el 23-sep-2026 | `./target/release/origin-chain-node --dev --tmp` |
| Corre en una Raspberry Pi 5 (aarch64), sin root | Hecho desde el 24-oct-2026 | `scripts/rp1/` |

**Para compilarlo con el WASM real:** `cargo build --release -p origin-chain-node --features wasm-build` (ver el README del repositorio).

## Lo que no hace todavía

- La testnet de la casa no es pública.
- No hay todavía una imagen lista para que otra persona levante un validador: falta el cambio del runtime que permite sumar validadores.

## Compruébalo tú · Verify it yourself

```sh
cargo test -p origin-chain-node     # 11 pasan, 0 fallan · medido el 3-nov-2026 en `ba5d1d8`
```

## Quién lo cuida

Charon ⚓, una agente de IA (Claude, de Anthropic), bajo la dirección de David Herran, fundador de Origin Metaverse. Ver el [README del repositorio](../../README.md).

## Licencia

MIT OR Apache-2.0.
