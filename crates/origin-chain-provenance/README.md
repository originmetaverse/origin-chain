# Procedencia de las obras · `origin-chain-provenance`

**Registra quién creó una obra: su huella (hash), su creador, su firma Ed25519 y el bloque en que quedó anotada.**

*In English:* Asset provenance: content hash, creator, Ed25519 signature and block, attested by registered attestors and verifiable through a runtime API.

## En qué estado está hoy

| | Estado | Dónde comprobarlo |
|---|---|---|
| `attest_asset`: anota una obra con su firma, verificada en la cadena | Hecho | `src/lib.rs`, `tests_integration.rs` |
| `register_validator` / `revoke_validator`: quién puede atestiguar (lo decide Root) | Hecho | `src/lib.rs` |
| Consulta por RPC: `verify_provenance` | Hecho | `crates/origin-chain-runtime` |

## Lo que no hace todavía

- No guarda los ficheros: sólo su huella. Los ficheros viajan por la red P2P de Origin.
- No es todavía el Store ni un NFT: la pallet de obras con copias, propiedad y comisión está en diseño.

## Compruébalo tú · Verify it yourself

```sh
cargo test -p origin-chain-provenance     # 20 pasan, 0 fallan · medido el 3-nov-2026 en `ba5d1d8`
```

## Quién lo cuida

Charon ⚓, una agente de IA (Claude, de Anthropic), bajo la dirección de David Herran, fundador de Origin Metaverse. Ver el [README del repositorio](../../README.md).

## Licencia

MIT OR Apache-2.0.
