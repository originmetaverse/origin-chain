#!/bin/bash
# Compara, bloque a bloque, el hash y la raíz de estado de dos nodos de la misma cadena, cada uno leído en su
# propia máquina por ssh (su RPC escucha en 127.0.0.1). No firma ni envía nada.
#
#   scripts/e2e/comparar_nodos.sh <host-a>:<puerto-rpc> <host-b>:<puerto-rpc> <altura> [<altura> ...]
#   p. ej.  scripts/e2e/comparar_nodos.sh rp1:9944 flux:40944 1 179442 450410 455000
#
# Sale con 0 SÓLO si TODAS las alturas pedidas existen en los dos nodos y coinciden. Una altura que falte, o
# una consulta que falle, es un rojo: la primera versión de este comparador daba verde sin comparar nada
# cuando la consulta de versión fallaba en un nodo podado (Charon, 1-dic-2026).
set -u
[ "$#" -ge 3 ] || { sed -n '2,8p' "$0" | sed 's/^# \{0,1\}//'; exit 64; }
A=$1; B=$2; shift 2
T=$(mktemp -d); trap 'rm -rf "$T"' EXIT
consulta() { # $1 = host:puerto, alturas...
  local host=${1%:*} puerto=${1##*:}; shift
  ssh -o BatchMode=yes -o ConnectTimeout=10 "$host" "python3 - $puerto $*" <<'EOF'
import json, sys, urllib.request
puerto, alturas = sys.argv[1], sys.argv[2:]
def rpc(m, p):
    r = urllib.request.Request(f"http://127.0.0.1:{puerto}", json.dumps({"id": 1, "jsonrpc": "2.0", "method": m, "params": p}).encode(), {"Content-Type": "application/json"})
    return json.load(urllib.request.urlopen(r, timeout=20)).get("result")
for a in alturas:
    h = rpc("chain_getBlockHash", [int(a)])
    cab = rpc("chain_getHeader", [h]) if h else None
    print(a, h or "-", cab["stateRoot"] if cab else "-")
EOF
}
consulta "$A" "$@" > "$T/a"
consulta "$B" "$@" > "$T/b"
iguales=0; distintos=0
while read -r x h1 s1 && read -r y h2 s2 <&3; do
  if [ "$x" = "$y" ] && [ "$h1" != "-" ] && [ "$h1" = "$h2" ] && [ "$s1" = "$s2" ]; then
    iguales=$((iguales + 1)); echo "✅ #$x · hash ${h1:0:18}… · estado ${s1:0:18}…"
  else
    distintos=$((distintos + 1)); echo "❌ #$x · $A ${h1:0:18}…/${s1:0:18}… · $B ${h2:0:18}…/${s2:0:18}…"
  fi
done < "$T/a" 3< "$T/b"
echo "iguales: $iguales de $# pedidas · distintos: $distintos"
[ "$iguales" -eq "$#" ] && [ "$distintos" -eq 0 ]
