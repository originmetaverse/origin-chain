#!/bin/bash
# Banco de pesos de UNA pallet en la rp1, SIN parar la CI y SIN sudo. Es el guion de la
# emisión (banco-emision-sin-parar-ci.sh) con el blob, la pallet y la forma por variables:
#   ETIQUETA=spec25-l20 W=<blob.wasm> WSHA=<sha256> P=origin_chain_fees FORMA=<forma-esperada.txt> bash banco-sin-parar-ci.sh
# Charon, 2026-11-30, por delegación de Laurha (diario e49c1ee8, 26-nov: «córrela tú»).
#
# Método (decisión 214eac00 de Charon, de acuerdo con Laurha y respaldada por Phylax):
#   - cada proceso del bencher va atado al núcleo 3 (taskset -c 3);
#   - sólo empieza con el runner de la CI activo y OCIOSO (un solo proceso de gitea-runner,
#     el demonio) durante 10 s seguidos;
#   - una tanda se DESCARTA y se declara si entra un trabajo de CI mientras mide, si el
#     runner TOMÓ UNA TAREA desde MARGEN_S segundos antes de empezar hasta que acaba (lo dice
#     su journal), o si el núcleo 3 trabajó para otro más de AJENO_MAX_PCT % del tiempo
#     (jiffies ocupados del núcleo 3 menos el tiempo de CPU del propio bencher);
#   - se cobra el MÁXIMO de N tandas aceptadas (max-de-n.py): el ruido sólo puede subir un peso;
#   - en cada tanda se apuntan temperatura, throttling, governor, frecuencia y carga.
# Diferencias con el santuario de Laurha (origin-banco): el núcleo 3 NO está aislado por el
# kernel y el governor queda como esté (no se puede cambiar sin sudo). Se declaran en el perfil.
#
# PARA sin cobrar nada si la FORMA (proof, lecturas y escrituras de cada camino) no es la
# medida en el Mac: eso no depende del hardware.
#
# Por qué el journal (Laurha, 1-dic-2026, diario 5fa4f401): contar procesos del usuario
# gitea-runner no ve el trabajo que el demonio hace dentro de sí. En la medida limpia de la
# spec 24 el runner tomó la tarea 5965 ocho segundos antes de la tanda 1, y dos antes había
# desalojado 844 MiB de su caché, sin un solo proceso nuevo. El journal lo dice: se lee sin sudo
# (grupo adm). Si no se puede leer, el guion NO MIDE: un journal mudo diría «ninguna tarea».
set -u
N=${N:-5}; PLAZO_S=${PLAZO_S:-14400}; MAX_INTENTOS=${MAX_INTENTOS:-40}; AJENO_MAX_PCT=${AJENO_MAX_PCT:-5}
MARGEN_S=${MARGEN_S:-30}
K=$HOME/charon/bench
AQUI=$(cd "$(dirname "$0")" && pwd)
B=$HOME/.cargo/bin/frame-omni-bencher
: "${ETIQUETA:?}" "${W:?}" "${WSHA:?}" "${P:?}" "${FORMA:?}"
D=$K/salidas/$ETIQUETA-$(date +%Y%m%d-%H%M%S)
mkdir -p "$D/intentos" "$D/kit" || exit 1
exec >> "$D/registro.txt" 2>&1
echo $$ > "$D/PID"
T0=$(date +%s)

verifica() { echo "$1  $2" | sha256sum -c --quiet || { echo "NO MIDO: $2 no es $1"; exit 1; }; }
verifica "$WSHA" "$W"
verifica 658e377240dd728180af2a319a38b7161b301fcc7d9c3143427377efc4633f96 "$K/origin-weights-template.hbs"
verifica b9b09e4c05af006dc922cedeaa78bee458c8d16b773b9dd5224bf049a6b77810 "$K/HEADER.txt"
verifica f4107cc19a84a613ec0bd79f4f00c79dbef7878c47c74917ef0e8ded562092d4 "$K/max-de-n.py"
[ "$("$B" --version)" = "frame-omni-bencher 0.15.0" ] || { echo "NO MIDO: el bencher no es el 0.15.0"; exit 1; }
grep -q 'Raspberry Pi 5' /proc/device-tree/model || { echo "NO MIDO: esto no es una Raspberry Pi 5"; exit 1; }
[ -s "$FORMA" ] && [ -s "$AQUI/forma.py" ] || { echo "NO MIDO: falta forma.py o la forma esperada"; exit 1; }
cp "$0" "$AQUI/forma.py" "$D/kit/"; cp "$FORMA" "$D/kit/forma-esperada.txt"

# Las tareas que el runner tomó entre dos instantes (segundos Unix), según su journal.
tareas() { journalctl -u gitea-runner --since "@$1" --until "@$2" --no-pager -o cat 2>/dev/null | grep -oE 'task [0-9]+ repo is [^ ]+'; }
# Control positivo: si no veo ninguna tarea en siete días, no sé leer el journal y no mido.
[ "$(tareas $(( $(date +%s) - 604800 )) "$(date +%s)" | wc -l)" -gt 0 ] \
  || { echo "NO MIDO: no leo tareas en el journal de gitea-runner (¿grupo adm?); sin él no veo lo que hace el demonio"; exit 1; }

ci() { pgrep -u gitea-runner | wc -l; }
ocupado3() { awk '$1=="cpu3"{print $2+$3+$4+$7+$8+$9}' /proc/stat; }
perfil() {
  echo "$(date '+%F %T %z') · $(vcgencmd measure_temp 2>/dev/null) · $(vcgencmd get_throttled 2>/dev/null) · governor cpu3 $(cat /sys/devices/system/cpu/cpu3/cpufreq/scaling_governor) · cpu3 a $(cat /sys/devices/system/cpu/cpu3/cpufreq/scaling_cur_freq) kHz · carga $(cut -d' ' -f1-3 /proc/loadavg) · procesos de gitea-runner: $(ci)"
}
espera_ociosa() {
  local seguidas=0
  while [ $(( $(date +%s) - T0 )) -lt "$PLAZO_S" ]; do
    if [ "$(ci)" -le 1 ]; then seguidas=$((seguidas + 1)); else seguidas=0; fi
    [ "$seguidas" -ge 5 ] && return 0
    sleep 2
  done
  return 1
}

echo "INICIO $(date '+%F %T %z') · $N tandas limpias · plazo $PLAZO_S s · hasta $MAX_INTENTOS intentos · ajeno máximo $AJENO_MAX_PCT % · sin tareas del runner desde $MARGEN_S s antes de cada tanda"
echo "host: $(hostname) · kernel $(uname -r) · $(tr -d '\0' < /proc/device-tree/model) · núcleos $(nproc)"
echo "aislados por el kernel: [$(cat /sys/fs/cgroup/cpuset.cpus.isolated 2>/dev/null)] (vacío = el núcleo 3 NO está aislado; el banco va por taskset)"
echo "governor: $(cat /sys/devices/system/cpu/cpu*/cpufreq/scaling_governor | sort | uniq -c | tr -s ' ' | tr '\n' ' ')· frecuencia máxima cpu3 $(cat /sys/devices/system/cpu/cpu3/cpufreq/cpuinfo_max_freq) kHz"
echo "CI: gitea-runner $(systemctl is-active gitea-runner 2>/dev/null) · nodo de la cadena: afinidad $(taskset -cp "$(pgrep -f '[o]rigin-chain-node' | head -1)" 2>/dev/null | sed 's/.*: //')"
echo "bencher: $("$B" --version) · wasm sha256 $(sha256sum < "$W" | cut -c1-64)"
echo "comando: taskset -c 3 $B v1 benchmark pallet --runtime <wasm> --genesis-builder-preset development --pallet $P --extrinsic \"\" --steps 50 --repeat 20 --template origin-weights-template.hbs --header HEADER.txt"

CARGA=${ACEPTA_CARGA:-0}
[ "$CARGA" = 1 ] && echo "MODO CON CARGA: ESTO NO ES EL CERTIFICADO. Mide con la CI trabajando y no descarta ninguna tanda. Sirve para comprobar la forma en la Pi y para ver cuánto sube un peso con carga."
intento=0; buenas=0
while [ "$buenas" -lt "$N" ]; do
  intento=$((intento + 1))
  [ "$intento" -gt "$MAX_INTENTOS" ] && { echo "PARO: $MAX_INTENTOS intentos y sólo $buenas tandas limpias"; exit 3; }
  if [ "$CARGA" != 1 ]; then
    espera_ociosa || { echo "PARO: plazo de $PLAZO_S s agotado esperando a la CI ociosa; $buenas tandas limpias"; exit 4; }
  fi
  I="$D/intentos/i$intento"; mkdir -p "$I"
  echo "--- intento $intento · antes:   $(perfil)"
  ( while :; do c=$(ci); [ "$c" -gt 1 ] && echo "$(date +%T) gitea-runner: $c procesos" >> "$I/ci-entro"; sleep 1; done ) &
  VIGIA=$!
  j0=$(date +%s)
  o0=$(ocupado3)
  TIMEFORMAT='%U %S %R'
  { time taskset -c 3 "$B" v1 benchmark pallet --runtime "$W" --genesis-builder-preset development \
      --pallet "$P" --extrinsic "" --steps 50 --repeat 20 \
      --template "$K/origin-weights-template.hbs" --header "$K/HEADER.txt" \
      --json-file "$I/$P.json" --output "$I/$P.rs" > "$I/$P.log" 2>&1 ; } 2> "$I/tiempos.txt"
  rc=$?
  o1=$(ocupado3)
  kill "$VIGIA" 2>/dev/null; wait "$VIGIA" 2>/dev/null
  j1=$(date +%s)
  tareas $(( j0 - MARGEN_S )) $(( j1 + 1 )) > "$I/tareas-ci"
  read -r u s r < "$I/tiempos.txt"
  ajeno=$(awk -v o0="$o0" -v o1="$o1" -v u="$u" -v s="$s" -v r="$r" 'BEGIN{a=(o1-o0)/100.0-(u+s); if(a<0)a=0; printf "%.1f", (r>0 ? 100*a/r : 0)}')
  echo "    después: $(perfil) · rc=$rc · bencher $u+$s s de CPU en $r s · ajeno en el núcleo 3: $ajeno % · tareas del runner desde $MARGEN_S s antes: $(wc -l < "$I/tareas-ci")"
  [ "$rc" -ne 0 ] && { echo "PARO: el bencher falló (rc=$rc) en el intento $intento:"; tail -5 "$I/$P.log"; exit 5; }
  python3 "$AQUI/forma.py" "$I/$P.rs" > "$I/forma.txt" || { echo "PARO: no puedo leer la forma del intento $intento"; exit 6; }
  if ! diff -u "$FORMA" "$I/forma.txt" > "$I/forma.diff"; then
    echo "PARO: LA FORMA CAMBIA respecto a la del Mac (proof, lecturas o escrituras). No se cobra nada. Avisar a Laurha y a Charon:"
    cat "$I/forma.diff"; exit 7
  fi
  motivo=""
  [ -s "$I/ci-entro" ] && motivo="entró un trabajo de CI ($(wc -l < "$I/ci-entro") muestras de 1 s)"
  [ -s "$I/tareas-ci" ] && motivo="${motivo:+$motivo; }el runner tomó $(paste -sd, "$I/tareas-ci" | sed 's/ repo is /=/g')"
  if awk -v a="$ajeno" -v m="$AJENO_MAX_PCT" 'BEGIN{exit !(a>m)}'; then motivo="${motivo:+$motivo; }el núcleo 3 trabajó para otro el $ajeno % (> $AJENO_MAX_PCT %)"; fi
  if [ -n "$motivo" ] && [ "$CARGA" != 1 ]; then
    echo "    DESCARTADA: $motivo"; echo "intento $intento DESCARTADA · $motivo" >> "$D/tandas.txt"; continue
  fi
  [ -n "$motivo" ] && echo "    CON CARGA, se conserva: $motivo"
  buenas=$((buenas + 1)); mkdir -p "$D/r$buenas"; cp "$I/$P.rs" "$I/$P.json" "$I/$P.log" "$I/tiempos.txt" "$D/r$buenas/"
  echo "    ACEPTADA como tanda $buenas"; echo "intento $intento ACEPTADA como r$buenas · ajeno $ajeno %${motivo:+ · CON CARGA: $motivo}" >> "$D/tandas.txt"
done

mkdir -p "$D/fundidos"
python3 "$K/max-de-n.py" "$D/fundidos/$P.rs" $(for r in $(seq 1 "$N"); do echo "$D/r$r/$P.rs"; done) > "$D/fundidos/$P.max.log" 2>&1
echo "max-de-n: rc=$? · $(tail -1 "$D/fundidos/$P.max.log")"
python3 "$AQUI/forma.py" "$D/fundidos/$P.rs" | diff -u "$FORMA" - > "$D/fundidos/forma.diff" \
  && echo "forma del fundido: IGUAL a la del Mac" || { echo "PARO: la forma del fundido difiere"; cat "$D/fundidos/forma.diff"; exit 7; }
python3 "$AQUI/forma.py" --tabla $(for r in $(seq 1 "$N"); do echo "$D/r$r/$P.rs"; done) | tee "$D/separacion.txt"
echo "tandas: $(grep -c ACEPTADA "$D/tandas.txt") aceptadas, $(grep -c DESCARTADA "$D/tandas.txt") descartadas, de $intento intentos"
( cd "$D" && find kit tandas.txt separacion.txt r[0-9]* fundidos intentos -type f | sort | xargs sha256sum > SHA256SUMS )
echo "evidencia: $D · SHA256SUMS $(sha256sum < "$D/SHA256SUMS" | cut -c1-64) (no cubre este registro.txt; su huella queda en REGISTRO.sha256)"
echo "FIN $(date '+%F %T %z')"
( cd "$D" && sha256sum registro.txt > REGISTRO.sha256 )
