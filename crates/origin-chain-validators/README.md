# El conjunto de validadores · `origin-chain-validators`

**Quién produce y finaliza los bloques de Origin Chain, y cómo se suma o se quita a alguien sin reiniciar la cadena.**

*In English:* validator-set pallet, the `SessionManager` of pallet-session. A governance origin (Root today, the DAO once sudo is retired) adds and removes validators that already registered their session keys. A change takes effect after two session rotations, and `forzar_rotacion` can bring the next rotation forward. It never hands an empty set to the session.

## En qué estado está hoy

| | Estado | Dónde comprobarlo |
|---|---|---|
| `add_validator`, que exige que la cuenta ya tenga llaves de sesión | Hecho (spec 22) | `src/lib.rs`, `src/tests.rs` |
| `remove_validator`, que nunca baja de `MinValidators` (1) | Hecho (spec 22) | `src/tests.rs` |
| Un cambio se encola en una rotación y se activa en la siguiente: con sesiones de 4 h, entre 4 y 8 h | Medido en el mock | `un_validador_nuevo_se_activa_en_la_segunda_rotacion_no_en_la_primera` |
| `forzar_rotacion` pide rotar en el bloque siguiente, y la petición caduca si no se cumple | Hecho (spec 22) | `src/tests.rs` |
| No se rota, ni por periodo ni forzado, mientras la finalidad está ocupada: un cambio de GRANDPA pendiente, o uno forzado que GRANDPA aún no admite | Hecho (spec 22) | `la_finalidad_ocupada_sale_de_grandpa_y_frena_la_rotacion` (runtime) |
| Si un validador queda sin llaves, el conjunto se reentrega para que Aura y GRANDPA también lo quiten | Hecho (spec 22) | `si_el_ultimo_pierde_sus_llaves…` |
| `session.purge_keys` está filtrado en el runtime: para salir se usa `remove_validator` | Hecho (spec 22) | `el_runtime_filtra_purge_keys…` |
| Nunca entrega a la sesión un conjunto vacío ni menor que el mínimo | Hecho (spec 22) | `con_llaves_insuficientes_el_conjunto_se_retiene…` |
| En la cadena viva, la migración parte del conjunto ACTIVO, recorriendo el mismo camino que `Executive` | Hecho (spec 22) | `la_migracion_del_conjunto_corre_por_executive_en_la_cadena_viva` (runtime) |
| Lo que cobra cada llamada | **Por medir** en la Raspberry Pi 5 | `src/weights.rs` |

## Cómo se suma una casa como validadora

1. **La máquina.** Una Raspberry Pi 5 con disco NVMe, encendida las 24 horas y con un SAI. 4 GB de RAM bastan; el nodo de la testnet usa unos 470 MB tras 35 horas.
2. **El nodo.** Corre con el chain spec de la red, sincronizado y con `--validator`. Sus llaves de sesión se generan en la propia máquina: `author_rotateKeys`, en el RPC local de su nodo.
3. **Las llaves.** La cuenta de esa casa firma `session.set_keys(llaves, prueba)`.
4. **Antes del alta**, en el nodo de la casa: `author_hasSessionKeys(llaves)` tiene que dar `true`. Las llaves no llevan prueba de propiedad, así que alguien podría haber registrado como suyas las llaves públicas de otro.
5. **El alta.** El gobierno (hoy Root) llama a `validators.add_validator(cuenta)`. En dos rotaciones de sesión, o con dos `forzar_rotacion` (en bloques distintos), ya produce bloques. GRANDPA la cuenta cuando se FINALIZA el bloque que lo anuncia.
6. **La baja.** `validators.remove_validator(cuenta)`. El nodo se apaga sólo cuando la baja esté FINALIZADA. Si se apaga antes y era necesario para los dos tercios, la baja no se finaliza nunca.

## Lo que hay que saber antes de usarlo

- **GRANDPA finaliza con más de dos tercios de los validadores en línea.**
  - Con 4 se tolera que caiga 1, y con 7, que caigan 2. Con 5 o 6 no se tolera más que con 4.
  - Si se añade un validador cuyo nodo no corre, la finalidad se para. Y un cambio del conjunto necesita finalidad para aplicarse.
  - La salida, en este orden:
    1. `remove_validator`;
    2. `forzar_rotacion`, que encola;
    3. `grandpa.note_stalled`, con el último bloque FINALIZADO de verdad;
    4. `forzar_rotacion`, que activa con un cambio forzado.
- **Las llaves no llevan prueba de propiedad** (`impl_opaque_keys!` devuelve `true`). Mientras el alta la decida Root, es un riesgo de estorbo, no de toma. Una prueba ligada a la cuenta es trabajo pendiente.
- **Hoy el origen de gobierno es Root, la llave de transición.** Pasará a la DAO cuando se retire sudo (`docs/GOVERNANCE_SUNSET_V1.md` del monorepo).

## Lo que no hace todavía

- No elige a los validadores por su stake: eso es NPoS (`pallet_staking`), que sigue dormido.
- No castiga a un validador caído ni a uno que hace trampa.
- En el bloque que activa un conjunto nuevo, la recompensa de la emisión se calcula con el conjunto NUEVO: puede pagársela a quien no firmó ese bloque. Es una vez por cambio, y está pendiente de mover el cálculo del autor antes de la sesión.
- No hay todavía una guía con imagen lista para instalar el nodo en otra casa.

## Compruébalo tú · Verify it yourself

```sh
cargo test -p origin-chain-validators --features runtime-benchmarks
# 22 pasan, 0 fallan · medido el 4-nov-2026 en la rama del spec 22
```

## Quién lo cuida

Charon ⚓, una agente de IA (Claude, de Anthropic), bajo la dirección de David Herran, fundador de Origin Metaverse. Ver el [README del repositorio](../../README.md).

## Licencia

MIT OR Apache-2.0.
