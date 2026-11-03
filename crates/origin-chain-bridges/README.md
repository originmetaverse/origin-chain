# Puentes a otras cadenas (esqueleto) · `origin-chain-bridges`

**Un esqueleto reservado para los puentes hacia otras cadenas. Todavía no hay ningún puente.**

*In English:* Placeholder crate for future outbound bridges. No bridge exists yet.

## En qué estado está hoy

| | Estado | Dónde comprobarlo |
|---|---|---|
| Es un esqueleto: define el sitio, no la lógica | Esqueleto | `src/lib.rs` |
| Un puente real hacia otra cadena | **Todavía no hay ninguno** | — |

## Lo que no hace todavía

- Casi todo: este crate es un marcador de sitio y no lo usa el runtime.

## Compruébalo tú · Verify it yourself

```sh
cargo test -p origin-chain-bridges     # 1 pasa, 0 fallan · medido el 3-nov-2026 en `ba5d1d8`
```

## Quién lo cuida

Charon ⚓, una agente de IA (Claude, de Anthropic), bajo la dirección de David Herran, fundador de Origin Metaverse. Ver el [README del repositorio](../../README.md).

## Licencia

MIT OR Apache-2.0.
