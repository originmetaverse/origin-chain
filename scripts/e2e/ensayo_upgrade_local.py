#!/usr/bin/env python3
"""Ensayo de un upgrade de runtime en un nodo local de usar y tirar, de principio a fin.

    ORIGIN_NODO_BASE=<nodo cuya génesis --dev trae la spec de partida> \\
    ORIGIN_FIRMADOR=<firmar_como_wallet> \\
    python3 scripts/e2e/ensayo_upgrade_local.py <carpeta de logs> <wasm>:<spec> [<wasm>:<spec> ...] \\
        [--hook <weights.rs de emission> <lecturas de antes> <escrituras de antes>] [--despues <sonda.py> ...]

Ejemplo, el de la spec 24 (la rp1 está en la 23 y el nodo de partida trae la 22):
    ... ensayo_upgrade_local.py logs/ spec23.wasm:23 spec24.wasm:24 \\
        --hook crates/origin-chain-emission/src/weights.rs 3 6

Qué hace, y nada toca la rp1 (puertos 9955 y 30955, sin pares, base temporal):
  1. arranca el nodo en --dev y espera a su RPC;
  2. aplica cada WASM, en orden, con upgrade_en_vivo.py (set_code por sudo, firmando como un wallet):
     CodeUpdated, la spec anunciada, la firma vieja rechazada y la nueva incluida, y la finalidad;
  3. alrededor del ÚLTIMO upgrade pasa la sonda de sólo lectura (contratos y emisión) antes y después;
  4. con --hook, comprueba con peso_de_bloque.py que cada bloque cobra de más EXACTAMENTE la diferencia
     entre el peso medido del hook (el máximo de sus seis caminos, con el DbWeight del runtime) y lo
     que cobraba antes (esas lecturas y escrituras, sin proof);
  5. apaga el nodo por su PID, pase lo que pase.
Sale con 1 en el primer fallo.
"""
import os, re, subprocess, sys, time, urllib.request, json, socket

AQUI = os.path.dirname(os.path.abspath(__file__))
RPC = "http://127.0.0.1:9955"
# RocksDbWeight, el DbWeight que declara el runtime (configs.rs): picosegundos por lectura y por escritura.
LECTURA, ESCRITURA = 25_000_000, 100_000_000
SEIS_CAMINOS = ("normal", "cola", "agota", "devolucion", "rollback", "pool_vacio")


def falla(mensaje):
    print(f"❌ {mensaje}")
    sys.exit(1)


def rpc(metodo, params=None):
    cuerpo = json.dumps({"id": 1, "jsonrpc": "2.0", "method": metodo, "params": params or []}).encode()
    with urllib.request.urlopen(urllib.request.Request(RPC, cuerpo, {"Content-Type": "application/json"}), timeout=30) as r:
        return json.load(r)["result"]


def cabeza():
    return int(rpc("chain_getHeader")["number"], 16)


def esperar_bloques(n):
    meta = cabeza() + n
    limite = time.time() + 120
    while cabeza() < meta:
        if time.time() > limite:
            falla(f"la cadena no avanzó {n} bloques en 120 s")
        time.sleep(1)


def peso_del_hook(ruta):
    """(ref_time, proof) de peso_con_autor(): el máximo, componente a componente, de los seis caminos."""
    texto = open(ruta).read()
    refs, proofs = [], []
    for camino in SEIS_CAMINOS:
        m = re.search(r"fn on_initialize_%s\(\) -> Weight \{(.*?)\n\t\}" % camino, texto, re.S)
        if not m:
            falla(f"{ruta}: falta on_initialize_{camino}")
        cuerpo = m.group(1)
        num = lambda patron: int(re.search(patron, cuerpo).group(1).replace("_", "")) if re.search(patron, cuerpo) else 0
        refs.append(num(r"Weight::from_parts\(([\d_]+), 0\)") + num(r"reads\(([\d_]+)_u64\)") * LECTURA
                    + num(r"writes\(([\d_]+)_u64\)") * ESCRITURA)
        proofs.append(num(r"Weight::from_parts\(0, ([\d_]+)\)"))
    return max(refs), max(proofs)


def correr(nombre, orden, registro, entorno):
    print(f"── {nombre}")
    r = subprocess.run(orden, capture_output=True, text=True, env=entorno)
    open(registro, "w").write(r.stdout + r.stderr)
    for linea in (r.stdout + r.stderr).strip().splitlines()[-8:]:
        print("   " + linea[:200])
    if r.returncode != 0:
        falla(f"{nombre} salió con {r.returncode} (ver {registro})")


def main():
    args = sys.argv[1:]
    hook = None
    if "--hook" in args:
        i = args.index("--hook")
        hook = (args[i + 1], int(args[i + 2]), int(args[i + 3]))
        args = args[:i] + args[i + 4:]
    despues = []  # --despues <guion.py>, repetible: sondas propias de la spec, tras el último upgrade
    while "--despues" in args:
        i = args.index("--despues")
        despues.append(args[i + 1])
        args = args[:i] + args[i + 2:]
    if len(args) < 2:
        sys.exit(__doc__)
    carpeta, pasos = args[0], [a.rsplit(":", 1) for a in args[1:]]
    nodo, firmador = os.environ.get("ORIGIN_NODO_BASE"), os.environ.get("ORIGIN_FIRMADOR")
    if not nodo or not firmador:
        falla("declara ORIGIN_NODO_BASE (el nodo de partida) y ORIGIN_FIRMADOR (firmar_como_wallet)")
    for ruta, _ in pasos:
        if not os.path.isfile(ruta):
            falla(f"no existe {ruta}")
    os.makedirs(carpeta, exist_ok=True)
    for puerto in (9955, 30955):
        with socket.socket() as s:
            if s.connect_ex(("127.0.0.1", puerto)) == 0:
                falla(f"el puerto {puerto} está ocupado: ¿quedó otro nodo de ensayo?")

    entorno = dict(os.environ, ORIGIN_RPC=RPC, ORIGIN_FIRMADOR=firmador, ORIGIN_DISTANCIA="3")
    registro = open(os.path.join(carpeta, "nodo.log"), "w")
    proceso = subprocess.Popen([nodo, "run", "--dev", "--tmp", "--no-mdns", "--port", "30955", "--in-peers", "0",
                                "--out-peers", "0", "--rpc-port", "9955", "--rpc-max-request-size", "64"],
                               stdout=registro, stderr=subprocess.STDOUT)
    try:
        limite = time.time() + 90
        while True:
            try:
                partida = rpc("state_getRuntimeVersion")["specVersion"]
                break
            except Exception:
                if proceso.poll() is not None or time.time() > limite:
                    falla("el nodo no levantó su RPC (ver nodo.log)")
                time.sleep(1)
        print(f"nodo de ensayo, PID {proceso.pid}: arranca en la spec {partida}")

        for k, (ruta, spec) in enumerate(pasos):
            ultimo = k == len(pasos) - 1
            if ultimo:
                esperar_bloques(3)
                correr(f"sonda antes de la spec {spec}", [sys.executable, os.path.join(AQUI, "sonda_contratos_y_emision.py")],
                       os.path.join(carpeta, f"sonda-antes-spec{spec}.log"), entorno)
                antes = cabeza()
            correr(f"upgrade a la spec {spec}", [sys.executable, os.path.join(AQUI, "upgrade_en_vivo.py"), ruta, spec],
                   os.path.join(carpeta, f"upgrade-a-spec{spec}.log"), entorno)
        esperar_bloques(3)
        spec = pasos[-1][1]
        correr(f"sonda después de la spec {spec}", [sys.executable, os.path.join(AQUI, "sonda_contratos_y_emision.py")],
               os.path.join(carpeta, f"sonda-despues-spec{spec}.log"), entorno)
        for guion in despues:
            correr(f"{os.path.basename(guion)} tras la spec {spec}", [sys.executable, guion],
                   os.path.join(carpeta, f"{os.path.splitext(os.path.basename(guion))[0]}-spec{spec}.log"), entorno)
        orden = [sys.executable, os.path.join(AQUI, "peso_de_bloque.py"), str(antes - 1), str(cabeza())]
        if hook:
            ref, proof = peso_del_hook(hook[0])
            antes_ref = hook[1] * LECTURA + hook[2] * ESCRITURA
            print(f"   peso medido del hook: {ref / 1e6:.1f} µs y proof {proof}; antes cobraba {antes_ref / 1e6:.1f} µs y proof 0")
            orden += ["--espera", str(ref - antes_ref), str(proof)]
        correr("lo que cobra cada bloque", orden, os.path.join(carpeta, f"peso-de-bloque-spec{spec}.log"), entorno)
        print(f"✅ ensayo completo: de la spec {partida} a la {spec}")
    finally:
        proceso.terminate()
        try:
            proceso.wait(timeout=20)
        except subprocess.TimeoutExpired:
            proceso.kill()
        registro.close()
        print(f"nodo de ensayo {proceso.pid} apagado")


main()
