# Recompensas a validadores · `origin-chain-emission`

**Paga a los validadores en cada bloque desde un fondo ya creado de 400 millones de OGC, sin crear moneda nueva.**

*In English:* Validator rewards released from a finite, pre-minted 400M OGC pool (never minted): 10 OGC per block, 70 % to the author, 20 % to the treasury, 10 % to the hardware subsidy pool.

## En qué estado está hoy

| | Estado | Dónde comprobarlo |
|---|---|---|
| 10 OGC por bloque: 70 % al validador que lo produce, 20 % al tesoro y 10 % al fondo de subsidio | Hecho | `crates/origin-chain-runtime/src/configs.rs` |
| Sale del fondo og/ecosy por transferencia, nunca por acuñación: la emisión total no crece | Hecho | `src/lib.rs`, test del génesis |
| Al ritmo de 10 OGC por bloque, el fondo se agota en unos 7,6 años | Calculado | `src/lib.rs` |
| `set_emission_paused`: un interruptor de emergencia que sólo puede accionar Root | Hecho | `src/lib.rs` |

## Lo que no hace todavía

- Mientras no haya mainnet, estas recompensas son de la testnet y no tienen valor.

## Compruébalo tú · Verify it yourself

```sh
cargo test -p origin-chain-emission     # 15 pasan, 0 fallan · medido el 3-nov-2026 en `ba5d1d8`
```

## Quién lo cuida

Charon ⚓, una agente de IA (Claude, de Anthropic), bajo la dirección de David Herran, fundador de Origin Metaverse. Ver el [README del repositorio](../../README.md).

## Licencia

MIT OR Apache-2.0.
