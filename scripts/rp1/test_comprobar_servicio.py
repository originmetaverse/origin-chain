#!/usr/bin/env python3
"""Prueba de comprobar_servicio.py con un /proc y un /sys de mentira: tiene que dar VERDE con el
servicio bien puesto y ROJO con cada cosa mal, una a una. Sin esto, el verde de la sonda tras instalar
no diría nada: nadie la habría visto reprobar por ese motivo.

    python3 scripts/rp1/test_comprobar_servicio.py

No toca la máquina: monta el árbol en un directorio temporal y pone un systemctl de mentira en SYSTEMCTL.
El grupo «cadena» no entra aquí (va con --sin-cadena): ese se prueba contra el nodo real.
"""
import os
import shutil
import subprocess
import sys
import tempfile

AQUI = os.path.dirname(os.path.abspath(__file__))
SONDA = os.path.join(AQUI, "comprobar_servicio.py")
UNIDAD = "origin-chain-node.service"
PID = "4242"
NODO = "/home/x/origin-chain/bin/origin-chain-node\0run\0--chain\0casa.json\0"


def escribe(ruta, texto):
    os.makedirs(os.path.dirname(ruta), exist_ok=True)
    with open(ruta, "w") as f:
        f.write(texto)


def monta(d, cambio=None):
    """El árbol bueno; `cambio` lo estropea en un punto."""
    f = {
        f"raiz/proc/{PID}/cmdline": NODO,
        f"raiz/proc/{PID}/comm": "origin-chain-no\n",
        f"raiz/proc/{PID}/cgroup": f"0::/system.slice/{UNIDAD}\n",
        f"raiz/proc/{PID}/oom_score_adj": "-900\n",
        f"raiz/proc/{PID}/status": "Name:\torigin-chain-no\nCpus_allowed_list:\t0-2\n",
        "raiz/proc/1/comm": "systemd\n",
        f"raiz/sys/fs/cgroup/system.slice/{UNIDAD}/cpu.weight": "1000\n",
        f"raiz/sys/fs/cgroup/system.slice/{UNIDAD}/memory.min": f"{1 << 30}\n",
        "base/nodo.pid": f"{PID}\n",
        "habilitada": "enabled",
        "show": f"MainPID={PID}\nNRestarts=0\nActiveState=active",
    }
    if cambio:
        cambio(f)
    for ruta, texto in f.items():
        if texto is not None:
            escribe(os.path.join(d, ruta), texto)
    escribe(os.path.join(d, "systemctl"),
            '#!/bin/sh\ncase "$1" in is-enabled) cat "$(dirname "$0")/habilitada" ;; '
            'show) cat "$(dirname "$0")/show" ;; *) exit 1 ;; esac\n')
    os.chmod(os.path.join(d, "systemctl"), 0o755)


def corre(d, *extra):
    r = subprocess.run([sys.executable, SONDA, "--sin-cadena", "--raiz", os.path.join(d, "raiz"),
                        "--base", os.path.join(d, "base"), *extra],
                       capture_output=True, text=True, env={**os.environ, "SYSTEMCTL": os.path.join(d, "systemctl")})
    return r.returncode, r.stdout + r.stderr


def pon(ruta, texto):
    return lambda f: f.__setitem__(ruta, texto)


def otro_nodo(f):
    f["raiz/proc/777/comm"] = "origin-chain-no\n"


# (nombre, cómo se estropea, banderas, rc esperado, texto que tiene que salir)
CASOS = [
    ("todo bien", None, [], 0, "VERDE"),
    ("todo bien y se exige memoria", None, ["--exige-memoria"], 0, "VERDE"),
    ("unidad deshabilitada", pon("habilitada", "disabled"), [], 1, "habilitada"),
    ("unidad parada", pon("show", f"MainPID={PID}\nNRestarts=3\nActiveState=activating"), [], 1, "estado"),
    ("sin proceso principal", pon("show", "MainPID=0\nNRestarts=0\nActiveState=active"), [], 1, "no tiene proceso principal"),
    ("el proceso principal es otra cosa", pon(f"raiz/proc/{PID}/cmdline", "/bin/sleep\x00600\x00"), [], 1, "no es el nodo"),
    ("nodo.pid apunta a otro", pon("base/nodo.pid", "999\n"), [], 1, "nodo.pid"),
    ("hay un segundo nodo (el de cron)", otro_nodo, [], 1, "nodos en la máquina"),
    ("sigue en el cgroup de cron", pon(f"raiz/proc/{PID}/cgroup", "0::/system.slice/cron.service\n"), [], 1, "cgroup"),
    ("oom_score_adj a cero", pon(f"raiz/proc/{PID}/oom_score_adj", "0\n"), [], 1, "oom_score_adj"),
    ("toca el núcleo 3", pon(f"raiz/proc/{PID}/status", "Cpus_allowed_list:\t0-3\n"), [], 1, "núcleos"),
    ("cpu.weight por defecto", pon(f"raiz/sys/fs/cgroup/system.slice/{UNIDAD}/cpu.weight", "100\n"), [], 1, "cpu.weight"),
    ("memory.min a cero", pon(f"raiz/sys/fs/cgroup/system.slice/{UNIDAD}/memory.min", "0\n"), [], 1, "memory.min"),
    ("sin controlador de memoria", pon(f"raiz/sys/fs/cgroup/system.slice/{UNIDAD}/memory.min", None), [], 0, "AMARILLO"),
    ("sin controlador de memoria y se exige", pon(f"raiz/sys/fs/cgroup/system.slice/{UNIDAD}/memory.min", None),
     ["--exige-memoria"], 1, "memory.min no existe"),
]


def main():
    fallos = 0
    for nombre, cambio, banderas, rc_esperado, texto in CASOS:
        d = tempfile.mkdtemp(prefix="comprobar-servicio.")
        try:
            monta(d, cambio)
            rc, salida = corre(d, *banderas)
        finally:
            shutil.rmtree(d)
        rojos = [l for l in salida.splitlines() if l.startswith("  ROJO")]
        bien = rc == rc_esperado and texto in salida
        if rc_esperado == 1 and nombre != "sin proceso principal":
            bien = bien and len(rojos) == 1          # se estropeó UNA cosa: reprueba por esa y sólo por esa
        print(f"{'bien' if bien else 'MAL '}  {nombre}: rc {rc}" + ("" if bien else f" (esperaba {rc_esperado} y «{texto}»)\n{salida}"))
        fallos += not bien
    if fallos:
        sys.exit(f"{fallos} caso(s) mal")
    print(f"{len(CASOS)} casos bien")


if __name__ == "__main__":
    main()
