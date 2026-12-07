#!/usr/bin/env bash
# Pasa el validador de la rp1 de cron a un servicio del sistema (origin-chain-node.service), o lo
# devuelve a cron. Se corre EN la rp1, con sudo, desde el usuario dueño del nodo:
#
#   sudo ~/origin-chain/instalar-servicio.sh                 instala y cambia AHORA (unos 40 s sin bloques)
#   sudo ~/origin-chain/instalar-servicio.sh --al-reiniciar  instala y habilita; el cambio lo hace el
#                                                            próximo reinicio de la Pi (no para el nodo)
#   sudo ~/origin-chain/instalar-servicio.sh --quitar        para el servicio, lo borra y vuelve a cron
#   ~/origin-chain/instalar-servicio.sh --que-haria          sin sudo: enseña la unidad ya rellenada y la
#                                                            valida con systemd-analyze. No toca nada.
#
# Lo que toca: /etc/systemd/system/origin-chain-node.service y nada más del sistema. No toca el
# runner de CI, ni el crontab, ni /boot. Los ficheros llegan a ~/origin-chain con
# `scripts/rp1/desplegar.sh --guiones` desde el Mac.
#
# Vuelta atrás automática: si tras el cambio el nodo no queda protegido Y produciendo bloques
# (comprobar_servicio.py en verde antes de 3 minutos), deshabilita la unidad y arranca el nodo como
# antes, por cron. La cadena no se queda parada por culpa de este guion.
#
# El crontab no se toca a propósito: con la unidad habilitada, arrancar.sh en modo cron no hace nada;
# si un día se deshabilita, el vigilante vuelve a levantar el nodo en menos de 5 minutos.
set -euo pipefail
UNIDAD=origin-chain-node.service
DESTINO=/etc/systemd/system/$UNIDAD
BASE="$(cd "$(dirname "$0")" && pwd)"
PLANTILLA="$BASE/$UNIDAD"
PIDF="$BASE/nodo.pid"

MODO=ahora
case "${1:-}" in
  "") ;;
  --al-reiniciar) MODO=reinicio ;;
  --quitar) MODO=quitar ;;
  --que-haria) MODO=ensayo ;;
  *) sed -n '2,12p' "$0" | sed 's/^# \{0,1\}//'; exit 2 ;;
esac

if [ "$MODO" = ensayo ]; then
  USUARIO="$(id -un)"
else
  [ "$(id -u)" = 0 ] || { echo "hace falta sudo: sudo $0 ${1:-}" >&2; exit 1; }
  USUARIO="${SUDO_USER:-}"
  if [ -z "$USUARIO" ] || [ "$USUARIO" = root ]; then
    echo "córrelo con sudo desde el usuario dueño del nodo, no como root directamente" >&2; exit 1
  fi
fi
CASA="$(getent passwd "$USUARIO" | cut -d: -f6)"
# arrancar.sh trabaja en $HOME/origin-chain: si esta copia vive en otro sitio, la unidad arrancaría otra cosa.
[ "$BASE" = "$CASA/origin-chain" ] || { echo "este guion tiene que estar en $CASA/origin-chain, y está en $BASE" >&2; exit 1; }
como() { runuser -u "$USUARIO" -- env HOME="$CASA" "$@"; }
[ "$MODO" = ensayo ] && como() { "$@"; }

for f in "$PLANTILLA" "$BASE/arrancar.sh" "$BASE/comprobar_servicio.py" "$BASE/bin/origin-chain-node"; do
  [ -f "$f" ] || { echo "falta $f (¿se corrió scripts/rp1/desplegar.sh --guiones?)" >&2; exit 1; }
done
grep -q -- '--servicio' "$BASE/arrancar.sh" || { echo "el arrancar.sh de $BASE es el viejo: no tiene modo --servicio" >&2; exit 1; }

nodo_vivo() { [ -f "$PIDF" ] && tr '\0' ' ' <"/proc/$(cat "$PIDF")/cmdline" 2>/dev/null | grep -q "origin-chain-node run"; }

parar_nodo_de_cron() {
  nodo_vivo || return 0
  local pid; pid="$(cat "$PIDF")"
  echo "paro el nodo que arrancó cron (pid $pid) y espero a que cierre su base de datos"
  kill -TERM "$pid"
  for _ in $(seq 90); do
    kill -0 "$pid" 2>/dev/null || return 0
    sleep 1
  done
  echo "el nodo no ha salido en 90 s" >&2
  return 1
}

volver_a_cron() {
  echo "vuelvo a cron: deshabilito la unidad y arranco el nodo como antes"
  systemctl disable --now "$UNIDAD" 2>/dev/null || true
  como "$BASE/arrancar.sh"
  if como python3 "$BASE/comprobar_servicio.py" --solo-cadena; then
    echo "la cadena avanza otra vez, con el nodo arrancado por cron"
  else
    echo "ATENCIÓN: tampoco avanza por cron. Mirar $BASE/logs/actual.log" >&2
  fi
}

if [ "$MODO" = quitar ]; then
  systemctl disable --now "$UNIDAD" 2>/dev/null || true
  rm -f "$DESTINO"
  systemctl daemon-reload
  volver_a_cron
  exit 0
fi

# La unidad, rellenada y validada ANTES de tocar nada.
TMP="$(mktemp -d)"; trap 'rm -rf "$TMP"' EXIT
sed -e "s|@USUARIO@|$USUARIO|g" -e "s|@BASE@|$BASE|g" "$PLANTILLA" >"$TMP/$UNIDAD"
if grep -n '@[A-Z]*@' "$TMP/$UNIDAD"; then echo "quedan marcas sin rellenar en la unidad" >&2; exit 1; fi
# systemd-analyze verify sale con 0 aunque una línea tenga un valor imposible o una clave mal escrita:
# sólo avisa («ignoring») y la protección se quedaría sin poner (medido el 7-dic con systemd 257). Por
# eso se rechaza también cualquier aviso que nombre a la unidad.
valida_unidad() {
  local salida
  salida="$(systemd-analyze verify "$1" 2>&1)" || { echo "$salida" >&2; return 1; }
  if echo "$salida" | grep -F "$UNIDAD" >&2; then return 1; fi
}
if ! valida_unidad "$TMP/$UNIDAD"; then echo "systemd-analyze no da la unidad por buena: no instalo nada" >&2; exit 1; fi

if [ "$MODO" = ensayo ]; then
  # El contrafactual de la validación, cada vez que se ensaya: una unidad con un valor imposible
  # tiene que ser rechazada. Si no, el «bien» de arriba no dice nada.
  mkdir "$TMP/mala"
  sed 's/^OOMScoreAdjust=.*/OOMScoreAdjust=platano/' "$TMP/$UNIDAD" >"$TMP/mala/$UNIDAD"
  if valida_unidad "$TMP/mala/$UNIDAD" 2>/dev/null; then
    echo "la validación NO rechaza una unidad con OOMScoreAdjust=platano: no es de fiar" >&2; exit 1
  fi
  echo "== la unidad que se instalaría en $DESTINO (validada; y una con un valor imposible, rechazada)"
  grep -v '^#' "$TMP/$UNIDAD" | grep -v '^$'
  echo "== y arrancar.sh haría:"
  "$BASE/arrancar.sh" --servicio --que-haria
  exit 0
fi

# Quién es el nodo de ahora, para poder decir después que el del servicio es el mismo.
if nodo_vivo; then como python3 "$BASE/comprobar_servicio.py" --guardar-identidad; fi

[ -f "$DESTINO" ] && cp -p "$DESTINO" "$DESTINO.anterior"
install -m 0644 -o root -g root "$TMP/$UNIDAD" "$DESTINO"
systemctl daemon-reload
systemctl enable "$UNIDAD"

if [ "$MODO" = reinicio ]; then
  echo "instalada y habilitada. El nodo de ahora sigue corriendo; el próximo reinicio lo arrancará la unidad."
  echo "OJO: desde ya, el vigilante de cron no levanta el nodo si se cae. Reinicia pronto, o corre sin --al-reiniciar."
  echo "Tras reiniciar: python3 $BASE/comprobar_servicio.py"
  exit 0
fi

if ! parar_nodo_de_cron; then volver_a_cron; exit 1; fi
if ! systemctl start "$UNIDAD"; then
  echo "systemctl start falló" >&2; journalctl -u "$UNIDAD" -n 30 --no-pager >&2 || true
  volver_a_cron; exit 1
fi
echo "unidad arrancada; espero a que el nodo quede protegido y produciendo (hasta 3 min)"
for intento in $(seq 9); do
  sleep 10
  if como python3 "$BASE/comprobar_servicio.py" --espera 10 >"$TMP/sonda.txt" 2>&1; then
    cat "$TMP/sonda.txt"
    echo "HECHO: el validador corre como $UNIDAD. Volver atrás: sudo $0 --quitar"
    exit 0
  fi
  echo "  intento $intento: todavía no ($(grep -c '^  ROJO' "$TMP/sonda.txt") en rojo)"
done
cat "$TMP/sonda.txt" >&2
journalctl -u "$UNIDAD" -n 30 --no-pager >&2 || true
volver_a_cron
exit 1
