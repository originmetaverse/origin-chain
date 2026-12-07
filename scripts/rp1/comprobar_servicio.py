#!/usr/bin/env python3
"""Comprueba que el validador de la rp1 corre como servicio del sistema y con su protección puesta.

    python3 ~/origin-chain/comprobar_servicio.py [--exige-memoria] [--sin-cadena] [--solo-cadena]
    python3 ~/origin-chain/comprobar_servicio.py --guardar-identidad

Sólo lee: /proc, /sys, `systemctl show` y el RPC local. No necesita root. Sale con 1 si algo está ROJO.

Dos grupos, porque fallan por causas distintas:
  servicio  la unidad está habilitada y activa; su MainPID es el nodo y es el ÚNICO nodo de la máquina;
            el nodo vive en el cgroup de la unidad con oom_score_adj -900, núcleos 0-2 y cpu.weight
            1000; y memory.min vale 1 GiB.
  cadena    el nodo es el mismo de antes (génesis y peer id iguales a los guardados en
            identidad.json) y la cadena avanza y finaliza.

AMARILLO (no hace fallar, salvo con --exige-memoria): la Pi arranca con el controlador de memoria
apagado y entonces memory.min no existe; MemoryMin está escrito en la unidad pero no protege nada.
La comprobación lee el fichero del cgroup, no la propiedad de systemd, que la enseña igual.

Entradas que declara: la raíz de /proc y /sys (--raiz, para probar la sonda con un árbol de mentira),
el systemctl que usa (variable SYSTEMCTL), la carpeta del nodo (--base), la unidad (--unidad) y el RPC
(--rpc). `--guardar-identidad` escribe en identidad.json el génesis y el peer id del nodo que corre
AHORA: se hace antes de cambiar de cron al servicio, para poder decir después que es el mismo.

Charon, 7-dic-2026. Antes de instalar nada, esta sonda corrida en la rp1 da ROJO en «servicio» (el
nodo vive en cron.service con oom_score_adj 0) y VERDE en «cadena». Ese rojo es su contrafactual.
"""
import argparse
import json
import os
import subprocess
import sys
import time
import urllib.request

COMM = "origin-chain-no"            # el nombre del proceso, truncado por el núcleo a 15 caracteres


def lee(ruta):
    try:
        with open(ruta, "rb") as f:
            return f.read().decode(errors="replace")
    except OSError:
        return None


def systemctl(*args):
    orden = [os.environ.get("SYSTEMCTL", "systemctl"), *args]
    try:
        r = subprocess.run(orden, capture_output=True, text=True, timeout=20)
    except (OSError, subprocess.TimeoutExpired) as e:
        return 1, str(e)
    return r.returncode, r.stdout.strip()


def rpc(url, metodo, params=()):
    cuerpo = json.dumps({"id": 1, "jsonrpc": "2.0", "method": metodo, "params": list(params)}).encode()
    pet = urllib.request.Request(url, cuerpo, {"Content-Type": "application/json"})
    with urllib.request.urlopen(pet, timeout=10) as r:
        d = json.load(r)
    if "error" in d:
        raise RuntimeError(f"{metodo}: {d['error']}")
    return d["result"]


class Informe:
    def __init__(self):
        self.rojos = 0

    def verde(self, que):
        print(f"  verde     {que}")

    def amarillo(self, que):
        print(f"  AMARILLO  {que}")

    def rojo(self, que):
        self.rojos += 1
        print(f"  ROJO      {que}")

    def igual(self, que, visto, esperado):
        if visto == esperado:
            self.verde(f"{que}: {visto}")
        else:
            self.rojo(f"{que}: veo {visto!r} y esperaba {esperado!r}")


def grupo_servicio(a, inf):
    print(f"servicio · {a.unidad}")
    _, habilitada = systemctl("is-enabled", a.unidad)
    inf.igual("habilitada", habilitada, "enabled")
    _, salida = systemctl("show", a.unidad, "-p", "ActiveState", "-p", "MainPID", "-p", "NRestarts")
    prop = dict(l.split("=", 1) for l in salida.splitlines() if "=" in l)
    inf.igual("estado", prop.get("ActiveState"), "active")
    pid = prop.get("MainPID", "0")
    if pid in ("", "0"):
        inf.rojo("la unidad no tiene proceso principal: no hay nada más que mirar en este grupo")
        return
    print(f"            MainPID {pid} · reinicios de la unidad: {prop.get('NRestarts', '?')}")

    proc = os.path.join(a.raiz, "proc")
    orden = (lee(f"{proc}/{pid}/cmdline") or "").replace("\0", " ")
    if "origin-chain-node run" in orden:
        inf.verde("el proceso principal es el nodo")
    else:
        inf.rojo(f"el proceso principal no es el nodo: {orden[:80]!r}")
    inf.igual("nodo.pid", (lee(os.path.join(a.base, "nodo.pid")) or "").strip(), pid)
    nodos = sorted(d for d in os.listdir(proc) if d.isdigit() and (lee(f"{proc}/{d}/comm") or "").strip() == COMM)
    inf.igual("nodos en la máquina", nodos, [pid])

    inf.igual("cgroup", (lee(f"{proc}/{pid}/cgroup") or "").strip(), f"0::/system.slice/{a.unidad}")
    inf.igual("oom_score_adj", (lee(f"{proc}/{pid}/oom_score_adj") or "").strip(), "-900")
    nucleos = [l.split(":", 1)[1].strip() for l in (lee(f"{proc}/{pid}/status") or "").splitlines()
               if l.startswith("Cpus_allowed_list:")]
    inf.igual("núcleos", nucleos, ["0-2"])
    cg = os.path.join(a.raiz, "sys/fs/cgroup/system.slice", a.unidad)
    inf.igual("cpu.weight", (lee(f"{cg}/cpu.weight") or "").strip(), "1000")
    minimo = lee(f"{cg}/memory.min")
    if minimo is None:
        aviso = ("memory.min no existe: el controlador de memoria está apagado y MemoryMin no protege nada "
                 "(falta cgroup_enable=memory en /boot/firmware/cmdline.txt y reiniciar)")
        (inf.rojo if a.exige_memoria else inf.amarillo)(aviso)
    else:
        inf.igual("memory.min", minimo.strip(), str(1 << 30))


def identidad(a):
    return {"genesis": rpc(a.rpc, "chain_getBlockHash", [0]), "peer": rpc(a.rpc, "system_localPeerId")}


def altura(a, finalizada):
    if finalizada:
        return int(rpc(a.rpc, "chain_getHeader", [rpc(a.rpc, "chain_getFinalizedHead")])["number"], 16)
    return int(rpc(a.rpc, "chain_getHeader")["number"], 16)


def grupo_cadena(a, inf):
    print(f"cadena · {a.rpc}")
    try:
        ahora = identidad(a)
        guardada = lee(os.path.join(a.base, "identidad.json"))
        if guardada is None:
            inf.amarillo("no hay identidad.json: no puedo decir que sea el mismo nodo de antes "
                         f"(génesis {ahora['genesis'][:10]}…, peer {ahora['peer']})")
        else:
            antes = json.loads(guardada)
            inf.igual("génesis", ahora["genesis"], antes["genesis"])
            inf.igual("peer id", ahora["peer"], antes["peer"])
        cabeza0, fin0 = altura(a, False), altura(a, True)
        cabeza1, fin1 = cabeza0, fin0
        limite = time.time() + a.espera
        while time.time() < limite:
            time.sleep(2)
            cabeza1, fin1 = altura(a, False), altura(a, True)
            if cabeza1 > cabeza0 and fin1 > fin0:
                break
        if cabeza1 > cabeza0:
            inf.verde(f"produce bloques: #{cabeza0} → #{cabeza1}")
        else:
            inf.rojo(f"la cabeza no avanzó en {a.espera} s: sigue en #{cabeza0}")
        if fin1 > fin0:
            inf.verde(f"finaliza: #{fin0} → #{fin1}")
        else:
            inf.rojo(f"la finalidad no avanzó en {a.espera} s: sigue en #{fin0}")
    except Exception as e:                      # el RPC caído es un rojo de la cadena, no un fallo de la sonda
        inf.rojo(f"el RPC no responde: {e}")


def main():
    ap = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    ap.add_argument("--unidad", default="origin-chain-node.service")
    ap.add_argument("--base", default=os.path.expanduser("~/origin-chain"))
    ap.add_argument("--raiz", default="/", help="raíz de /proc y /sys (para probar la sonda)")
    ap.add_argument("--rpc", default="http://127.0.0.1:9944")
    ap.add_argument("--espera", type=int, default=40, help="segundos que se da a la cadena para avanzar")
    ap.add_argument("--exige-memoria", action="store_true", help="memory.min ausente es ROJO, no amarillo")
    ap.add_argument("--sin-cadena", action="store_true")
    ap.add_argument("--solo-cadena", action="store_true")
    ap.add_argument("--guardar-identidad", action="store_true")
    a = ap.parse_args()
    if a.guardar_identidad:
        destino = os.path.join(a.base, "identidad.json")
        with open(destino, "w") as f:
            json.dump(identidad(a), f)
            f.write("\n")
        print(f"guardado {destino}: {lee(destino).strip()}")
        return
    if a.sin_cadena and a.solo_cadena:
        sys.exit("--sin-cadena y --solo-cadena a la vez no comprueban nada")
    inf = Informe()
    if not a.solo_cadena:
        grupo_servicio(a, inf)
    if not a.sin_cadena:
        grupo_cadena(a, inf)
    if inf.rojos:
        print(f"ROJO: {inf.rojos} comprobaci{'ón' if inf.rojos == 1 else 'ones'}")
        sys.exit(1)
    print("VERDE")


if __name__ == "__main__":
    main()
