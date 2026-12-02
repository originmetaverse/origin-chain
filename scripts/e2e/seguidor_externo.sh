#!/bin/bash
# Un nodo SEGUIDOR de la cadena en una máquina que no es nuestra: sin llaves, sin ser validador, con topes.
# Se ejecuta EN la máquina remota, mandándolo por ssh:
#
#   ssh flux 'bash -s -- preparar'                         < scripts/e2e/seguidor_externo.sh
#   ssh flux 'bash -s -- arrancar <carpeta> <multiaddr>'   < scripts/e2e/seguidor_externo.sh
#   ssh flux 'bash -s -- estado   <carpeta> [altura]'      < scripts/e2e/seguidor_externo.sh
#   ssh flux 'bash -s -- parar    <carpeta>'               < scripts/e2e/seguidor_externo.sh
#   ssh flux 'bash -s -- retirar  <carpeta>'               < scripts/e2e/seguidor_externo.sh
#
# <carpeta> la crea «preparar» con mktemp en el $HOME del usuario y tiene que contener el binario
# origin-chain-node y el chain spec raw casa.json. <multiaddr> es el par al que se conecta, p. ej. el
# extremo local de un túnel SSH inverso hacia la rp1: /ip4/127.0.0.1/tcp/40333/p2p/<peer id de la rp1>.
#
# Charon, 1-dic-2026. David autorizó la VPS de Flux para pruebas de la casa («lo único que pido es no
# alterar la configuración de la web y su funcionamiento»), y Phylax fijó las reglas (diario b29e8a6b):
#   - usuario normal y una carpeta de mktemp por prueba; se retira sólo lo creado;
#   - tiempo y recursos limitados: servicio de usuario con MemoryMax, CPUQuota, TasksMax, nice 19 y E/S idle;
#   - nada de Docker, puertos, proxy, redes ni configuración: el p2p y el RPC escuchan sólo en 127.0.0.1;
#   - nada con secreto: el nodo no lleva llaves ni es validador (genera su llave de red, que no es secreta).
#
# Qué prueba: que otra máquina, de otra arquitectura, re-ejecuta cada bloque de la cadena de la casa y llega
# a las MISMAS raíces de estado (un nodo no importa un bloque cuya raíz no cuadra), y que sigue a la cabeza y a
# la finalidad a través de internet.
set -euo pipefail
MEM=${SEGUIDOR_MEM:-3G}; CPU=${SEGUIDOR_CPU:-200%}; RPC=${SEGUIDOR_RPC:-40944}; P2P=${SEGUIDOR_P2P:-40334}

carpeta_valida() {
  case "${1:-}" in
    "$HOME"/charon-seguidor.??????) [ -d "$1" ] ;;
    *) echo "carpeta no válida: ${1:-} (tiene que ser una que creó «preparar»)" >&2; exit 64 ;;
  esac
}
rpc() {
  curl -s -m 10 -H 'Content-Type: application/json' \
    -d "{\"id\":1,\"jsonrpc\":\"2.0\",\"method\":\"$1\",\"params\":${2:-[]}}" "http://127.0.0.1:$RPC"
}
unidad() { cat "$1/UNIDAD"; }

orden=${1:-}; shift || true
case "$orden" in
  preparar)
    D=$(mktemp -d "$HOME/charon-seguidor.XXXXXX"); chmod 700 "$D"; echo "$D" ;;
  arrancar)
    D=$1; reservado=$2; carpeta_valida "$D"
    [ -x "$D/origin-chain-node" ] && [ -s "$D/casa.json" ] || { echo "faltan el binario o casa.json en $D" >&2; exit 66; }
    U="charon-seguidor-$(basename "$D" | cut -d. -f2)"; echo "$U" > "$D/UNIDAD"
    # Si el binario se compiló contra una glibc más nueva que la de esta máquina, viaja con su cargador y sus
    # librerías en $D/lib, y se arranca con ellas: no se instala nada en el sistema.
    nodo=("$D/origin-chain-node")
    [ -x "$D/lib/ld-linux-x86-64.so.2" ] && nodo=("$D/lib/ld-linux-x86-64.so.2" --library-path "$D/lib" "$D/origin-chain-node")
    # Restart=on-failure: si el nodo se cae, systemd lo levanta (con --collect, una unidad caída se recogería y
    # el vigía ya no podría reiniciarla). Un atasco con el proceso vivo es cosa del vigía.
    systemd-run --user --unit "$U" --collect -p Restart=on-failure -p RestartSec=30 \
      -p MemoryMax="$MEM" -p MemorySwapMax=0 -p CPUQuota="$CPU" -p TasksMax=512 -p Nice=19 -p IOSchedulingClass=idle \
      "${nodo[@]}" run --chain "$D/casa.json" --base-path "$D/db" --name "charon-seguidor-flux" \
      --listen-addr "/ip4/127.0.0.1/tcp/$P2P" --reserved-only --reserved-nodes "$reservado" \
      --in-peers 0 --out-peers 1 --no-mdns --no-telemetry --no-prometheus \
      --rpc-port "$RPC" --rpc-methods safe --sync full
    echo "arrancado $U en $D" ;;
  estado)
    D=$1; carpeta_valida "$D"; U=$(unidad "$D")
    echo "unidad: $(systemctl --user is-active "$U" 2>/dev/null || true) · $(systemctl --user show "$U" -p MemoryCurrent -p CPUUsageNSec -p NRestarts 2>/dev/null | tr '\n' ' ')"
    echo "salud: $(rpc system_health)"
    echo "cabeza: $(rpc chain_getHeader | python3 -c 'import json,sys; print(int(json.load(sys.stdin)["result"]["number"],16))')"
    f=$(rpc chain_getFinalizedHead | python3 -c 'import json,sys; print(json.load(sys.stdin)["result"])')
    echo "finalizado: $(rpc chain_getHeader "[\"$f\"]" | python3 -c 'import json,sys; print(int(json.load(sys.stdin)["result"]["number"],16))')"
    echo "sync: $(rpc system_syncState)"
    echo "génesis: $(rpc chain_getBlockHash '[0]' | python3 -c 'import json,sys; print(json.load(sys.stdin)["result"])')"
    if [ -n "${2:-}" ]; then
      h=$(rpc chain_getBlockHash "[$2]" | python3 -c 'import json,sys; print(json.load(sys.stdin)["result"])')
      echo "bloque $2: $h · estado $(rpc chain_getHeader "[\"$h\"]" | python3 -c 'import json,sys; print(json.load(sys.stdin)["result"]["stateRoot"])' 2>/dev/null)"
    fi
    echo "disco: $(du -sh "$D" | cut -f1)" ;;
  vigilar)
    # Un vigía: un temporizador de usuario que cada MIN minutos (5 por defecto) mira si el seguidor avanza y, si
    # dice que sincroniza pero su cabeza no se movió desde la última mirada, lo reinicia y lo apunta en
    # $D/vigia.log. Medido el 2-dic-2026: por el túnel, el flujo de peticiones de bloques se atascó cinco horas
    # con la conexión viva (llegaban los anuncios y no los bloques), y un reinicio lo resolvió en segundos.
    D=$1; carpeta_valida "$D"; U=$(unidad "$D"); MIN=${2:-5}
    cat > "$D/vigia.sh" <<VIGIA
#!/bin/bash
set -u
r=\$(curl -s -m 10 -H 'Content-Type: application/json' -d '{"id":1,"jsonrpc":"2.0","method":"system_syncState","params":[]}' http://127.0.0.1:$RPC)
cabeza=\$(echo "\$r" | python3 -c 'import json,sys; print(json.load(sys.stdin)["result"]["currentBlock"])' 2>/dev/null || echo -)
objetivo=\$(echo "\$r" | python3 -c 'import json,sys; print(json.load(sys.stdin)["result"]["highestBlock"] or 0)' 2>/dev/null || echo 0)
antes=\$(cat "$D/vigia.ultima" 2>/dev/null || echo -)
echo "\$cabeza" > "$D/vigia.ultima"
if [ "\$cabeza" = "-" ]; then
  echo "\$(date -Is) sin respuesta del RPC: reinicio" >> "$D/vigia.log"; systemctl --user restart "$U"
elif [ "\$cabeza" = "\$antes" ] && [ "\$objetivo" -gt \$((cabeza + 2)) ]; then
  echo "\$(date -Is) atascado en #\$cabeza con el objetivo en #\$objetivo: reinicio" >> "$D/vigia.log"; systemctl --user restart "$U"
fi
VIGIA
    chmod 700 "$D/vigia.sh"
    systemd-run --user --unit "$U-vigia" --collect --on-active="${MIN}min" --on-unit-active="${MIN}min" \
      -p Nice=19 /bin/bash "$D/vigia.sh"
    echo "vigía de $U cada $MIN min (registro en $D/vigia.log)" ;;
  parar)
    D=$1; carpeta_valida "$D"; systemctl --user stop "$(unidad "$D")-vigia.timer" 2>/dev/null || true
    systemctl --user stop "$(unidad "$D")" 2>/dev/null || true; echo "parado" ;;
  retirar)
    D=$1; carpeta_valida "$D"; systemctl --user stop "$(unidad "$D" 2>/dev/null)-vigia.timer" 2>/dev/null || true
    systemctl --user stop "$(unidad "$D" 2>/dev/null)" 2>/dev/null || true
    rm -rf -- "$D"; echo "retirada $D" ;;
  *) sed -n '2,12p' "$0" 2>/dev/null || true; echo "órdenes: preparar · arrancar · vigilar · estado · parar · retirar" >&2; exit 64 ;;
esac
