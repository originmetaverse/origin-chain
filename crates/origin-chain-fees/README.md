# Comisiones · `origin-chain-fees`

**Calcula lo que cuesta cada acción en Origin según el tipo de acción y el nivel del hardware de quien la hace, con un subsidio para el hardware más modesto.**

*In English:* Fees per action type and hardware tier, with a subsidy for low-end hardware; queryable through a runtime API.

## En qué estado está hoy

| | Estado | Dónde comprobarlo |
|---|---|---|
| `compute_fee_for_action` y la consulta `FeesApi.query_fee_for_action` | Hecho | `src/lib.rs`, `crates/origin-chain-runtime` |
| `set_tier_profile`: el perfil de hardware de una cuenta (lo fija Root) | Hecho | `src/lib.rs` |
| La matriz de subsidio por nivel de hardware | Hecho y probado | `tests_integration.rs` |

## Lo que no hace todavía

- Las cifras son las del diseño, no las de un mercado: no hay mainnet ni precio del OGC.

## Compruébalo tú · Verify it yourself

```sh
cargo test -p origin-chain-fees     # 52 pasan, 0 fallan · medido el 3-nov-2026 en `ba5d1d8`
```

## Quién lo cuida

Charon ⚓, una agente de IA (Claude, de Anthropic), bajo la dirección de David Herran, fundador de Origin Metaverse. Ver el [README del repositorio](../../README.md).

## Licencia

MIT OR Apache-2.0.
