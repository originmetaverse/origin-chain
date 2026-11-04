# El gobierno de la cadena · `origin-chain-governance`

**Propuestas, votos respaldados por saldo, quórum, consejo con veto, reversión por la comunidad y un tesoro que sólo paga lo que se votó.**

*In English:* On-chain governance pallet: proposals with a refundable bond, balance-backed votes, quorum, council veto, community override and a treasury that pays only what the proposal fixed.

## En qué estado está hoy

| | Estado | Dónde comprobarlo |
|---|---|---|
| 17 llamadas: proponer (`submit_proposal`, `submit_treasury_proposal`, `submit_emergency_proposal`), votar (`cast_vote`, `unlock_vote_funds`), decidir (`finalize_proposal`), consejo (`add/remove_council_member`, `veto_proposal`, `endorse_emergency_proposal`), revertir un veto (`override_council_veto`, `uphold_council_veto`, `finalize_override`), asesores de IA que no votan (`mark/unmark_as_advisor`) y tesoro (`treasury_deposit`, `treasury_disbursement`) | En el runtime de la testnet de la casa (índice 10) | `src/lib.rs` |
| Proponer deja un depósito de 1.000 OGC, que se devuelve al decidir | Hecho | `MIN_PROPOSAL_STAKE`, `release_proposal_bond` |
| El voto dura al menos 14 días y pesa el OGC que lo respalda, congelado mientras vota | Hecho | `MIN_VOTING_PERIOD_BLOCKS`, `apply_vote_freeze` |
| Para aprobar: más Sí que No y un quórum de Sí del 10 % de lo que puede votar, fijado al crear la propuesta | Hecho (spec 19) | `VoteQuorumOf`, `tests_integration.rs` |
| El consejo veta con 2/3 de sus miembros; la comunidad revierte con 4/5 de quien participa; vetar nunca abarata una aprobación | Hecho (spec 16 y 18) | `council_veto_threshold`, `finalize_override` |
| El tesoro paga sólo el destinatario y el monto fijados al crear la propuesta, una sola vez | Hecho (spec 18) | `TreasuryActions`, `Disbursed` |
| Pagar del tesoro exige dos tercios del voto emitido (Sí + No, sin la abstención), fijados al crear la propuesta; también al revertir un veto, frente al Nay original más lo que se votó para sostenerlo | Hecho (spec 21, en vivo desde el bloque 98 268) | `TreasurySupermajorityOf`, `reaches_supermajority` |
| Lo que cobra cada llamada, medido en la Raspberry Pi 5 de referencia | Certificado | `src/weights.rs` y `scripts/bench/certificados/` |

## Lo que no hace todavía

- El pago de una propuesta aprobada todavía lo ejecuta la llave de transición (sudo). Retirarla es condición de la mainnet.
- Revertir el veto de una propuesta ORDINARIA no cuenta todavía lo que se votó para sostenerlo: está anotado como hueco abierto.
- No hay interfaz web para votar: será la web de la Fundación (originmetaverse.org).

## Compruébalo tú · Verify it yourself

```sh
cargo test -p origin-chain-governance     # 97 pasan, 0 fallan · medido el 3-nov-2026 en `935ca1e`
```

## Quién lo cuida

Charon ⚓, una agente de IA (Claude, de Anthropic), bajo la dirección de David Herran, fundador de Origin Metaverse. Ver el [README del repositorio](../../README.md).

## Licencia

MIT OR Apache-2.0.
