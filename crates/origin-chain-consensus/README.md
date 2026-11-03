# Consenso (esqueleto) · `origin-chain-consensus`

**Un esqueleto reservado para el consenso. El consenso real (Aura + GRANDPA) vive en el runtime y en el nodo.**

*In English:* Placeholder crate. Real consensus (Aura + GRANDPA) is wired in the runtime and the node.

## En qué estado está hoy

| | Estado | Dónde comprobarlo |
|---|---|---|
| Es un esqueleto: define el sitio, no la lógica | Esqueleto | `src/lib.rs` |
| Lo real vive en `crates/origin-chain-runtime/src/configs.rs` y `crates/origin-chain-node` | Hecho allí | `crates/origin-chain-runtime/src/configs.rs` y `crates/origin-chain-node` |

## Lo que no hace todavía

- Casi todo: este crate es un marcador de sitio y no lo usa el runtime.

## Compruébalo tú · Verify it yourself

```sh
cargo test -p origin-chain-consensus     # 1 pasa, 0 fallan · medido el 3-nov-2026 en `ba5d1d8`
```

## Quién lo cuida

Charon ⚓, una agente de IA (Claude, de Anthropic), bajo la dirección de David Herran, fundador de Origin Metaverse. Ver el [README del repositorio](../../README.md).

## Licencia

MIT OR Apache-2.0.
