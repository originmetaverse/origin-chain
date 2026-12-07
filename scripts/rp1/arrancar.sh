#!/usr/bin/env bash
# Arranca el nodo de Origin Chain en la rp1. Dos modos, UNA sola línea de órdenes del nodo:
#
#   arrancar.sh              modo cron: lo llaman @reboot y el vigilante cada 5 min. Idempotente y sin
#                            root: si el nodo ya vive, no hace nada; si no, lo lanza en segundo plano.
#   arrancar.sh --servicio   modo servicio: lo llama origin-chain-node.service (systemd). Sustituye
#                            este proceso por el nodo (exec), así que systemd vigila al nodo mismo.
#   --que-haria              con cualquiera de los dos: dice qué haría y con qué orden, y no toca nada.
#
# Cuando la unidad del sistema está habilitada, el modo cron no hace nada: manda ella. Si alguien la
# deshabilita, el vigilante de cron vuelve a arrancar el nodo en menos de 5 min, sin tocar nada más.
#
# Convivencia con la casa (la rp1 es también el runner de CI y el banco de Laurha):
# - Núcleos 0-2: el nodo NUNCA toca el núcleo 3, que es el santuario de origin-banco. En modo cron lo
#   pone taskset; en modo servicio, CPUAffinity de la unidad.
# - En modo cron va con nice 10 e ionice 7, como la CI. En modo servicio la prioridad la pone la
#   unidad (ver origin-chain-node.service: por qué el validador dejó de ceder ante la CI).
# - RPC sólo en 127.0.0.1: se entra por túnel SSH. P2P en 30333 para la LAN.
#
# Disco y memoria (medido el 2026-10-25, 23 h con los valores por defecto): 430 MB de WAL de
# RocksDB retenidos para 15 MB de datos, y el RSS subiendo de 200 a 340 MB. RocksDB guarda el
# WAL hasta que TODAS las columnas vacían su memtable, y con --db-cache por defecto (1 GiB)
# eso tarda. --db-cache 128 lo acota. El log pasa de 7 líneas por bloque a ~2: se silencian
# txpool, basic-authorship y aura (16 MB/día → unos 3). Va en modo append (>>) para que
# medir.sh pueda rotarlo truncándolo sin dejar huecos.
#
# Cadena: `dev` (Alice, llaves de desarrollo PÚBLICAS). Es la testnet de la casa, no la
# testnet pública: ningún valor real vive aquí.
set -euo pipefail
BASE="$HOME/origin-chain"
BIN="$BASE/bin/origin-chain-node"
PIDF="$BASE/nodo.pid"
UNIDAD=origin-chain-node.service

MODO=cron
ENSAYO=0
for arg in "$@"; do
  case "$arg" in
    --servicio) MODO=servicio ;;
    --que-haria) ENSAYO=1 ;;
    *) echo "uso: arrancar.sh [--servicio] [--que-haria]" >&2; exit 2 ;;
  esac
done
di() { if [ "$ENSAYO" = 1 ]; then echo "que-haria: $*"; fi; }

# Con la unidad habilitada, cron cede: el nodo es de systemd. Sin esto, tras un fallo del nodo podían
# arrancarlo los dos a la vez; el de cron ganaba el lock de RocksDB y el del servicio, el protegido,
# se quedaba reintentando cada 5 s contra un nodo sin proteger.
if [ "$MODO" = cron ] && systemctl is-enabled --quiet "$UNIDAD" 2>/dev/null; then
  di "nada: $UNIDAD está habilitada y es ella quien arranca el nodo"
  exit 0
fi

# ¿Vive YA un nodo? Se mira la línea de comandos del pid, no sólo que exista: tras un reinicio,
# nodo.pid es viejo y su número puede tenerlo otro proceso, y entonces `kill -0` acierta y el nodo
# no arrancaría nunca.
vivo() {
  # 2>/dev/null va ANTES de la redirección de entrada: bash las aplica en orden, y con el pid muerto el
  # «No such file» de abrir /proc/<pid>/cmdline salía al journal en cada arranque del servicio.
  [ -f "$PIDF" ] && tr '\0' ' ' 2>/dev/null <"/proc/$(cat "$PIDF")/cmdline" | grep -q "origin-chain-node run"
}

if [ "$ENSAYO" = 0 ]; then
  mkdir -p "$BASE/data" "$BASE/logs"
  # Una sola instancia a la vez. Desde que se espera a la red (más abajo, hasta 90 s), un tick del
  # vigilante (*/5) puede caer en medio de un @reboot. Sin el cerrojo arrancaban dos nodos: el segundo
  # muere por el lock de RocksDB, pero podía quedarse con nodo.pid, y entonces medir.sh medía un pid
  # muerto y «matar el pid» para volver atrás no paraba el nodo real (revisión de spec 19).
  exec 9>"$BASE/arrancar.lock"
  if [ "$MODO" = cron ]; then
    flock -n 9 || exit 0
  else
    flock -w 120 9 || { echo "arrancar.sh --servicio: otro arranque tiene el cerrojo desde hace 2 min" >&2; exit 1; }
  fi
fi

if vivo; then
  if [ "$ENSAYO" = 1 ]; then
    di "hoy no arrancaría nada: ya vive un nodo (pid $(cat "$PIDF")). Si no viviera:"
  elif [ "$MODO" = cron ]; then
    exit 0
  else
    # El servicio no adopta un nodo que no arrancó él: no estaría en su cgroup ni tendría su
    # protección. Sale con error y systemd reintenta a los 5 s, hasta que ese nodo se pare (lo hace
    # el instalador).
    echo "arrancar.sh --servicio: ya vive un nodo (pid $(cat "$PIDF")) que no arrancó este servicio; no arranco otro" >&2
    exit 1
  fi
fi

# Al encender la Pi, @reboot llega ANTES que la red: litep2p no levanta su transporte («transport
# service closed» miles de veces) y el nodo se cierra solo en un segundo. Pasó en CADA reinicio
# desde el 26-oct (medido en arranques.log y en los logs del nodo) y lo rescataba el vigilante
# hasta 5 min después. Se espera a tener ruta por defecto, como mucho 90 s. Se lee
# /proc/net/route y no `ip`, que con el PATH de cron puede no estar. La unidad pide además
# network-online.target; esta espera se queda por si ese objetivo se da por bueno sin ruta.
espera=0
if [ "$ENSAYO" = 0 ]; then
  while [ $espera -lt 90 ] && ! awk 'NR > 1 && $2 == "00000000" { hay = 1 } END { exit !hay }' /proc/net/route; do
    sleep 1; espera=$((espera + 1))
  done
fi

LOG="$BASE/logs/nodo-$(date +%Y%m%d-%H%M%S).log"
# Un validador fuera de --dev exige una llave de red estable, y este CLI no trae `key`. Se
# genera UNA vez (la vía 4 del propio nodo) y queda en el base-path; en los arranques
# siguientes la bandera no se pasa, así que el peer id del bootnode no cambia nunca.
LLAVE_RED="$BASE/data/chains/origin_chain_dev/network/secret_ed25519"
EXTRA=()
[ -f "$LLAVE_RED" ] || EXTRA=(--unsafe-force-node-key-generation)
# El génesis lo fija casa.json (chain spec raw con el :code dentro), no el binario: el WASM no
# es reproducible entre máquinas, y con `--chain dev` un binario nuevo crearía OTRO génesis
# sobre los mismos datos. Sin casa.json (el primer arranque) se usa el `dev` embebido; después
# se exporta con `bin/origin-chain-node build-spec --chain dev --raw > casa.json`.
CADENA=dev
[ -f "$BASE/casa.json" ] && CADENA="$BASE/casa.json"
# LA orden del nodo, la misma en los dos modos. Lo que cambia es quién la envuelve.
NODO=("$BIN" run
  --chain "$CADENA"
  --validator --alice
  --name rp1-origin-casa
  --base-path "$BASE/data"
  --port 30333
  --rpc-port 9944 --rpc-methods safe
  --no-telemetry --no-prometheus "${EXTRA[@]}"
  --db-cache 128
  --log info,txpool=warn,basic-authorship=warn,sc_basic_authorship=warn,aura=warn)

if [ "$ENSAYO" = 1 ]; then
  di "modo $MODO"
  di "orden: ${NODO[*]}"
  if [ "$MODO" = cron ]; then
    di "envoltura: nohup taskset -c 0-2 nice -n 10 ionice -c2 -n7, en segundo plano"
  else
    di "envoltura: ninguna (exec); la afinidad y la prioridad las pone la unidad"
  fi
  exit 0
fi

if [ "$MODO" = servicio ]; then
  # exec conserva el pid: nodo.pid apunta ya al nodo, y es el MainPID que vigila systemd.
  echo $$ >"$PIDF"
  ln -sfn "$LOG" "$BASE/logs/actual.log"
  echo "$(date -Is) arrancado pid $$ log $LOG (red esperada ${espera}s, servicio)" >>"$BASE/logs/arranques.log"
  exec "${NODO[@]}" >>"$LOG" 2>&1 9>&-
fi

nohup taskset -c 0-2 nice -n 10 ionice -c2 -n7 "${NODO[@]}" >>"$LOG" 2>&1 9>&- &
echo $! >"$PIDF"
ln -sfn "$LOG" "$BASE/logs/actual.log"
echo "$(date -Is) arrancado pid $(cat "$PIDF") log $LOG (red esperada ${espera}s)" >>"$BASE/logs/arranques.log"
