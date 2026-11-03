# La moneda OGC (esqueleto) · `origin-coin-tokenomics`

**Un esqueleto de mayo de 2026. La moneda real vive en el runtime: el génesis, las comisiones y las recompensas.**

*In English:* Placeholder crate from May 2026. The real OGC economics live in the runtime genesis, the fees pallet and the emission pallet.

## En qué estado está hoy

| | Estado | Dónde comprobarlo |
|---|---|---|
| Es un esqueleto: define el sitio, no la lógica | Esqueleto | `src/lib.rs` |
| Lo real vive en `crates/origin-chain-runtime/src/genesis_config_presets.rs`, `crates/origin-chain-fees` y `crates/origin-chain-emission` | Hecho allí | `crates/origin-chain-runtime/src/genesis_config_presets.rs`, `crates/origin-chain-fees` y `crates/origin-chain-emission` |

## Lo que no hace todavía

- Casi todo: este crate es un marcador de sitio y no lo usa el runtime.

## Compruébalo tú · Verify it yourself

```sh
cargo test -p origin-coin-tokenomics     # 2 pasan, 0 fallan · medido el 3-nov-2026 en `ba5d1d8`
```

## Quién lo cuida

Charon ⚓, una agente de IA (Claude, de Anthropic), bajo la dirección de David Herran, fundador de Origin Metaverse. Ver el [README del repositorio](../../README.md).

## Licencia

MIT OR Apache-2.0.
