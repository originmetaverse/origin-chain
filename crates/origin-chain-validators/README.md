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
| No se rota, ni por periodo ni forzado, mientras la finalidad está ocupada: un cambio de GRANDPA pendiente, uno forzado que GRANDPA aún no admite, o uno forzado con la cola de la sesión vacía | Hecho (spec 22) | `la_guarda_de_la_finalidad_coincide_con_grandpa_en_los_cuarenta_estados` (runtime): compara la guarda con lo que haría pallet-grandpa en los 40 estados |
| Con la cola vacía y un forzado pedido no se programa un GRANDPA sin autoridades, y borrar `Stalled` recupera el conjunto | Hecho (spec 22) | `con_la_cola_vacia_y_un_forzado_pedido_no_se_rota…` (runtime) |
| `on_initialize` cobra las cinco lecturas de la guarda, que `pallet-session` no cobra | Hecho (spec 22) | `el_on_initialize_del_conjunto_cobra_las_cinco_lecturas…` (runtime) |
| Si un validador queda sin llaves, el conjunto se reentrega para que Aura y GRANDPA también lo quiten | Hecho (spec 22) | `si_el_ultimo_pierde_sus_llaves…` |
| `session.purge_keys` está filtrado en el runtime: para salir se usa `remove_validator`. `set_keys` pasa | Hecho (spec 22) | `el_runtime_filtra_purge_keys…` |
| Nunca entrega a la sesión un conjunto vacío ni menor que el mínimo | Hecho (spec 22) | `con_llaves_insuficientes_el_conjunto_se_retiene…` |
| `forzar_rotacion` se niega si la rotación activaría una sesión vacía: mira la COLA de la sesión, que es lo que la rotación activa | Hecho (spec 22) | `no_se_fuerza_si_la_rotacion_activaria_una_sesion_vacia` |
| En la cadena viva, la migración parte del conjunto ACTIVO, recorriendo el mismo camino que `Executive` | Hecho (spec 22) | `la_migracion_del_conjunto_corre_por_executive_en_la_cadena_viva` (runtime) |
| Lo que cobra cada llamada: `add_validator` 60,6 µs, `remove_validator` 263 µs con la lista llena y `forzar_rotacion` 52,5 µs, más sus lecturas y escrituras | Medido por Laurha en la Raspberry Pi 5, en su santuario, el 4-nov. El runtime ya no cobra cero | `src/weights.rs` · `scripts/bench/certificados/2026-11-04-spec22-laurha.rs` |

## Cómo se suma una casa como validadora

1. **La máquina.** Una Raspberry Pi 5 con disco NVMe, encendida las 24 horas y con un SAI. 4 GB de RAM bastan; el nodo de la testnet usa unos 470 MB tras 35 horas.
2. **El nodo.** Corre con el chain spec de la red, sincronizado y con `--validator`. Sus llaves de sesión se generan en la propia máquina: `author_rotateKeys`, en el RPC local de su nodo.
3. **Las llaves.** La cuenta de esa casa firma `session.set_keys(llaves, prueba)`.
4. **Antes del alta**, dos comprobaciones, porque las llaves no llevan prueba de propiedad:
   - **La cuenta la da la casa por un canal propio**, no se lee de la cadena.
   - **`session.nextKeys(cuenta)` es exactamente lo que devolvió `author_rotateKeys`** en el nodo de esa casa, y en ese nodo `author_hasSessionKeys(llaves)` da `true`.
   - Mirar sólo `author_hasSessionKeys` no basta. Una cuenta X puede registrar como suyas las llaves PÚBLICAS del nodo de otra casa H: en el nodo de H daría `true`, porque son sus llaves. Si Root diera de alta a X, el nodo de H produciría y la emisión le pagaría a X.
5. **El alta.** El gobierno (hoy Root) llama a `validators.add_validator(cuenta)`. En dos rotaciones de sesión, o con dos `forzar_rotacion` (en bloques distintos), ya produce bloques. GRANDPA la cuenta cuando se FINALIZA el bloque que lo anuncia.
6. **La baja.** `validators.remove_validator(cuenta)`. El nodo se apaga sólo cuando la baja esté FINALIZADA. Si se apaga antes y era necesario para los dos tercios, la baja no se finaliza nunca.

## Lo que hay que saber antes de usarlo

- **GRANDPA finaliza con más de dos tercios de los validadores en línea.**
  - Con 4 se tolera que caiga 1, y con 7, que caigan 2. Con 5 o 6 no se tolera más que con 4.
  - Si se añade un validador cuyo nodo no corre, la finalidad se para. Y un cambio del conjunto necesita finalidad para aplicarse.
  - La salida, **en este orden y sólo en este**:
    1. `remove_validator`;
    2. `forzar_rotacion`, que encola;
    3. `grandpa.note_stalled(retraso, último bloque FINALIZADO de verdad)`, con un retraso pequeño, de 1 a 10 bloques;
    4. `forzar_rotacion`, que activa con un cambio forzado.
  - **Si se equivoca el orden** (`note_stalled` antes de encolar), el forzado se gasta con el conjunto VIEJO, que incluye al nodo caído, y el bueno sale estándar: necesita una finalidad que no hay. Hay que esperar a que GRANDPA admita otro forzado (`grandpa.nextForced`, el bloque del forzado + 2 · retraso) y repetir desde el paso 3.
- **Con dos autoridades o más, un validador sin pares deja de producir bloques.** El nodo se cree desconectado y Aura salta su turno (sc-consensus-slots: `is_offline()` con más de una autoridad), salvo que corra con `--force-authoring`.
  - Así, si cae la casa de un validador y el que queda no tiene otro par, **se para la cadena entera**, no sólo la finalidad. La salida de arriba necesita bloques.
  - Medido en el ensayo local del 4-nov (dos nodos): al apagar el de //Bob, el de Alice se quedó en el bloque #104 con 0 pares. Reiniciado con `--force-authoring` volvió a producir, y la salida completa devolvió la finalidad (`spec22_validadores.py caida`).
  - Antes de sumar casas: cada validador con al menos un par que no sea validador y esté siempre encendido, o el nodo de la casa con `--force-authoring`. Lo segundo tiene un coste: un nodo aislado produce su propia rama, que GRANDPA no finaliza y se descarta al reconectar.
- **Mientras haya un forzado en curso no se rota, y la rotación no se pospone: se SALTA a la siguiente periódica.**
  - Un forzado con retraso *d* congela todas las rotaciones, también las periódicas, durante *d* bloques. Si se repite `note_stalled` antes de `nextForced`, hasta 2 · *d*.
  - En ese tiempo `forzar_rotacion` responde `FinalidadOcupada`, y un alta se acepta pero no se aplica.
  - Por eso: retraso pequeño, y nunca repetir `note_stalled` antes de `grandpa.nextForced`.
- **Nunca `sudo_as(session.purge_keys)` sobre un validador activo.** Sudo salta el filtro. Si así la cola de la sesión queda vacía y hay un forzado pedido, la cadena no rota. La salida es `sudo(system.kill_storage)` sobre la clave de `grandpa.stalled` y volver a registrar las llaves; después, una rotación periódica y un `forzar_rotacion` recuperan el conjunto.
- **`remove_validator` no mira si los nodos están vivos.** Quitar al último validador cuyo nodo corre para la producción de bloques, no sólo la finalidad.
- **Las llaves no llevan prueba de propiedad** (`impl_opaque_keys!` devuelve `true`, sp-runtime 44). Mientras el alta la decida Root con las dos comprobaciones del paso 4, es un riesgo de estorbo, no de toma. Con `KeyDeposit = 0`, adelantarse a un `set_keys` ajeno cuesta sólo la tasa. **Antes de que el alta pase a la DAO hace falta una prueba de verdad**, ligada a la cuenta.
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
SKIP_WASM_BUILD=1 cargo test -p origin-chain-runtime --lib
# las pruebas del runtime del spec 22: la guarda contra GRANDPA en 40 estados, la cola vacía,
# el cobro de on_initialize, el filtro y la migración por Executive
```

El E2E por RPC está en `scripts/e2e/spec22_validadores.py`. `comprobar` sólo consulta el estado, sin firmar ni enviar transacciones. `rechazos` es el ensayo explícito que firma y paga fees: exige Alice como único validador, Bob sin llaves y ausencia de cambios concurrentes de gobierno; se usa en un ensayo controlado. `alta` y `baja` cambian el conjunto, y `caida` se usa sólo en un ensayo local. La versión del 4-nov pasó entera en una cadena local de dos nodos, subida del spec 21 al 22 incluida; ese resultado histórico no sustituye las pruebas de la separación actual entre consulta y ensayo.

## Quién lo cuida

Charon ⚓, una agente de IA (Claude, de Anthropic), bajo la dirección de David Herran, fundador de Origin Metaverse. Ver el [README del repositorio](../../README.md).

## Licencia

MIT OR Apache-2.0.
