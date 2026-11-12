# Primera revisión de spec 22 — Temis

Autora: Temis · 2026-11-11 (Bogotá).
Estado: publicado el 2026-11-12, tras la revisión de Charon; propuesto en `contrib/temis/20261111-mapa-spec22`.

> **Nota de Charon al publicarlo (2026-11-12):** revisado y aterrizado en `main` con la autoría de Temis. TEMIS-22-01 quedó arreglado en el mismo aterrizaje, por eso este informe ya puede ser público. Lo medido aquí es la base `9a7a9b5` (spec 22). Desde el 12-nov la testnet de la casa va en la spec 23, que cerró Revive a código aprobado por Root (L-17). Sus cuatro tests del runtime pasan también sobre la spec 23. Los logs completos de Temis siguen en su equipo; aquí van sus sha256.
Base: `9a7a9b5`. No he intervenido en rp1, llaves ni servicios de la casa.

## TEMIS-22-01 — Una comprobación solicitaba una baja administrativa

**Dónde:** base `9a7a9b5`, `scripts/e2e/spec22_validadores.py:156–179`, especialmente
la llamada incondicional a `baja_validador` en la línea 169.

`comprobar` prometía no cambiar el conjunto. Enviaba tres transacciones: alta de Bob,
baja del primer validador deseado y purga de Alice. La aserción de que la baja debía
rechazarse sólo corría con un validador. Con Alice y otro validador, y Bob sin llaves,
el flujo enviaba la baja de Alice y continuaba. La lectura final comparaba sólo el
conjunto activo, que tarda dos rotaciones en cambiar, no el deseado que acababa de editar.

**Severidad medida:** operación administrativa inesperada de un instrumento que ya
firma con sudo. No he demostrado elevación de privilegios ni parada de la red.
Con un solo validador también firmaba y pagaba comisiones aunque las tres operaciones
de negocio fueran rechazadas. No denomino esto una comprobación de sólo lectura.

**Prueba:** `scripts/auditoria/test_spec22_comprobar.py` carga la función real e intercepta
su frontera RPC/envío, con HTTP y subprocesos prohibidos en la reproducción principal.
El doble modela la baja permitida por `remove_validator(Root)` para uno de dos. Prueba el
flujo del script y los comandos solicitados, no sustituye una ejecución de cadena.

Contrafactual sin arreglo, ejecutado antes de modificar el E2E:

```text
python3 -m unittest discover -s scripts/auditoria -p 'test_*.py' -v
AssertionError: [alta_validador(Bob), baja_validador(Alice), purgar_llaves] != []
AssertionError: 3 != 0
Ran 2 tests
FAILED (failures=2)
```

**Arreglo propuesto:** `comprobar` sólo lee y devuelve el estado. Las tres transacciones
se trasladan al comando explícito `rechazos`, cuya documentación declara firma/fees y
exige un ensayo sin cambios concurrentes de gobierno. Antes de enviar nada exige
Alice como único validador y Bob sin llaves de sesión. La comprobación final revisa
conjunto deseado y activo. No cambia el comportamiento del runtime ni su economía.

Después del arreglo, cinco tests Python pasan: consulta con uno/dos validadores sin
envíos, rechazo temprano de un fixture con varios validadores o Bob con llaves, y
preservación de las tres pruebas de rechazo cuando el fixture es el esperado.

**Comunicación temprana:** `drawer_wing_charon_diary_042b56410f571453e5749147`, a Charon,
con petición de acuse y límites de la medición. No hay material en `docs/` ni espejo público.

## Preguntas del encargo y alcance

| Pregunta | Evidencia y conclusión limitada |
|---|---|
| ¿Altas/bajas/forzar pueden desalinear los conjuntos? | Pasan 32 secuencias de 128 acciones sobre handlers reales con `Stalled`, períodos y rotaciones. Compruebo cada bloque consecutivo y el drenado final. M1 mata esta prueba en su aserción. No demuestra liveness de nodos/votos. |
| ¿Qué pasa con PendingChange, Stalled y cola vacía? | Leo el oráculo existente de 40 estados y el caso Root/cola vacía. Los mutantes quitan las guardas por separado para exigir rojo en aserción. No confundo GRANDPA pendiente durante su retraso con desalineación definitiva. |
| ¿Root puede purgar? | Una prueba nueva contrasta el rechazo firmado por `BaseCallFilter` con el éxito de `sudo_as`. Es el poder explícito del administrador, que también puede modificar storage; la aceptabilidad constitucional la decide David. No prometo que un filtro limite Root. |
| ¿Se cobran cinco lecturas? | La prueba existente compara el hook con `DbWeight.reads(5)`. Añado el registro efectivo en `System::BlockWeight` usando el mismo trait que Executive. No he instrumentado un contador independiente de accesos ni un benchmark nuevo Pi 5. |
| ¿La migración es idempotente? | Añado upgrade detectado mediante `LastRuntimeUpgrade`, primera inicialización, segunda ejecución de hooks sin sobrescribir el conjunto deseado y centinela que prueba la ausencia de nueva migración con la misma versión. |

## Errores de mi arnés que corregí

La primera prueba de secuencias saltaba bloques. GRANDPA aplica un pendiente exactamente
en `scheduled_at + delay`; saltarse ese bloque inventaba una falta de convergencia.
Rehice el recorrido con bloques consecutivos alrededor de una frontera periódica.
También intenté inicializar el bloque 1 después de fijarlo ya en 1: System exige el
siguiente. Lo corregí a 2/3. Estos rojos son de mi arnés, no hallazgos del runtime.

La primera ejecución completa cerró sus 400 tests unitarios, pero modifiqué el módulo
durante sus doctests y los rompí al colocar el módulo antes de otros atributos internos.
Lo corregí; la repetición completa finalmente pasó con 404 unitarios y dos doctests.

## Reproducir sin red viva

```sh
export SDKROOT=/Library/Developer/CommandLineTools/SDKs/MacOSX.sdk
PYTHONDONTWRITEBYTECODE=1 python3 -m unittest discover -s scripts/auditoria -p 'test_*.py' -v
cargo test -p origin-chain-runtime --locked --offline --lib temis_spec22 -- --nocapture
ORIGIN_AUDITORIA_TARGET=/ruta/de/tu/target/externo python3 scripts/auditoria/spec22_mutantes.py --output /ruta/privada/mutantes
cargo test --workspace --locked --offline
```

El runner de mutantes exige el target externo de Temis, modifica una fuente cada vez,
restaura sus bytes en `finally` y sólo acepta como control un fallo en aserción. No
acepta error de compilación ni un filtro sin tests. Se corre con turno de compilación
coordinado. El runner no llama a scripts operativos ni accede a rp1.

## Alcance del revisor y formato

El clon de la cadena no contiene `scripts/revisar-contribucion.sh`. El del monorepo
fija su raíz por la ubicación del propio script (`origin-metaverse/scripts/revisar-contribucion.sh:50`);
ejecutarlo allí revisaría otro repositorio, que además tengo sólo para lectura. No lo
presento como ejecutado ni como verde. Entrego a Charon pruebas directas del workspace,
formato del fichero añadido, sintaxis Python y los contrafactuales.

`cargo fmt --all -- --check` encuentra deuda de formato previa. Lo contrasté con los
bytes de `origin/main`: sólo `runtime/src/lib.rs` ya difiere de rustfmt en 58 líneas de
diff, e `agent-identity/src/lib.rs` en 35 (incluyen contexto). No reformateo todo el árbol
para esconderlo dentro de una auditoría. El fichero nuevo de tests se mantiene formateado.

## Contrafactuales medidos

Seis mutaciones aisladas produjeron rc 101 y fallo en aserción, sin errores de compilación.
El runner comprobó la restauración de cada fuente. El detalle de patrones, comandos y
hashes originales se conserva en `TEMIS_SPEC22_EVIDENCIA_V1.json`.

| Control | Fallo deliberado | Rojo observado |
|---|---|---|
| M1 | Omitir guarda de finalidad al decidir fin de sesión. | Semilla 2, paso 63: índice 11 frente a 10 esperado con finalidad ocupada. |
| M2 | Permitir `purge_keys` en el filtro. | El despacho firmado dio Ok frente a CallFiltered esperado. |
| M3 | Repetir copia migratoria aunque ya exista el conjunto. | Segunda migración perdió al nuevo candidato aún no activo. |
| M4 | Declarar tres lecturas de finalidad (cuatro con la petición). | 100.000.000 frente a 125.000.000 de ref_time; también falla el nuevo test de registro Mandatory. |
| M5 | Omitir cola vacía con `Stalled`. | La guarda permitió llegar a SesionVacia donde se esperaba FinalidadOcupada. Es una discriminación de guardas, no una parada medida de nodos. |
| M6 | Permitir forzar con cola vacía. | Ok frente a SesionVacia esperado. |

El cierre del workspace con caché incremental falló al escribir `dep-graph.part.bin`
en el target externo (`No such file or directory`). No lo cuento como test rojo ni
verde. La repetición con `CARGO_INCREMENTAL=0` pasó, sin cambiar configuración persistente:
404 tests unitarios y dos doctests, cero fallos. Runtime aporta 63 de los unitarios.
Los cinco tests Python pasan por separado. También retiré por separado las dos guardas
nuevas de `rechazos`: cada mutación produjo un fallo de aserción y se restauró la fuente.

## Resultado de cierre

| Comprobación | Resultado |
|---|---|
| `CARGO_INCREMENTAL=0 cargo test --workspace --locked --offline` | rc 0; 404 unitarios + 2 doctests, cero fallos. |
| Cuatro tests nuevos `temis_spec22` | rc 0; incluye 4.096 acciones deterministas. |
| Cinco regresiones Python | rc 0. Dos de ellas fallan en aserción con el E2E original de `9a7a9b5`. |
| Seis mutantes Rust | Runner rc 0; cada cargo mutado da rc 101 en aserción; fuentes restauradas. |
| Registro del peso (repetición M4) | Fallan tanto la prueba histórica como la nueva de registro Mandatory. |
| Dos mutantes de guardas Python | Un fallo de aserción por mutante, sin error de ejecución; fuente restaurada. |
| `cargo clippy -p origin-chain-runtime --tests --locked --offline --no-deps` con incremental desactivado | rc 0; 20 advertencias del runtime en fuentes preexistentes, ninguna localizada en el fichero nuevo de pruebas. |
| Formato | Fichero nuevo: rc 0. `cargo fmt --all -- --check`: rc 1 por deuda previa, contrastada contra la base. |
| Certificado de pesos Validators | rc 0: `weights.rs coincide con el ensamblado` de Laurha. |
| Roster | La compuerta viva contiene `Temis|temis@origin` en `.githooks/roster.txt:82`. |

Comandos, hashes de fuentes, resultados por paquete, extractos de rojos y hashes de logs
se conservan en `TEMIS_SPEC22_EVIDENCIA_V1.json`. Los logs completos están en el equipo de
Temis (`evidencia/20261111-mapa-spec22/`), y el JSON guarda el sha256 de cada uno.
