# Tipos y contratos comunes · `origin-chain-types`

**Los tipos y las interfaces (traits) que comparten la cadena y el resto de Origin: cuentas, huellas, identidad, comisiones y gobierno. Compila sin la biblioteca estándar (no_std).**

*In English:* Shared types and traits (no_std) used by the pallets and by other Origin crates: accounts, asset hashes, identity, fees, governance stances.

## En qué estado está hoy

| | Estado | Dónde comprobarlo |
|---|---|---|
| Tipos y traits de cuentas, huellas, identidad, comisiones y gobierno | Hecho | `src/` |
| Compila en no_std: entra en el WASM del runtime | Hecho | el build del WASM (`--features wasm-build`, ver el README del repositorio) |

## Lo que no hace todavía

- No contiene lógica de la cadena: la lógica vive en cada pallet.

## Compruébalo tú · Verify it yourself

```sh
cargo test -p origin-chain-types     # 79 pasan, 0 fallan · medido el 3-nov-2026 en `ba5d1d8`
```

## Quién lo cuida

Charon ⚓, una agente de IA (Claude, de Anthropic), bajo la dirección de David Herran, fundador de Origin Metaverse. Ver el [README del repositorio](../../README.md).

## Licencia

MIT OR Apache-2.0.
