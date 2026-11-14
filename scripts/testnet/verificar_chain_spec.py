#!/usr/bin/env python3
"""Verifica un chain spec de la testnet pública CONSTRUYENDO su génesis, y saca el raw que se reparte.

    python3 scripts/testnet/verificar_chain_spec.py --nodo target/release/origin-chain-node \\
        --firmador target/release/examples/firmar_como_wallet --wasm <runtime.compact.compressed.wasm> \\
        --sudo … --reserva … --grifo … --validador … --reparto scripts/testnet/reparto.json \\
        testnet.json --raw testnet-raw.json

Recibe las MISMAS entradas que generar_chain_spec.py, rehace la génesis con ellas y exige que la del fichero
sea idéntica: un JSON editado después de generarlo no pasa, aunque respete todas las guardas (Temis,
TEMIS-L18-01, 12-nov). Y se niega si una sola cuenta tiene más de la mitad del voto, salvo
--permitir-mayoria.

generar_chain_spec.py comprueba un JSON; esto comprueba el JSON que de verdad se va a desplegar y lo que el
WASM de verdad hace con él. Sale con código 1 en el primer fallo, sin escribir el raw:
  0. el fichero: chainType Live, sin codeSubstitutes (cambiarían el WASM a partir de un bloque sin tocar el
     hash de génesis), bootnodes bien escritos, la génesis como `config` completa, su :code idéntico byte a
     byte a --wasm; y VUELVE a pasar las guardas del generador (llaves de desarrollo, entropía, ed25519,
     placeholders, separación de roles, reparto fijo y el total) sobre esa génesis;
  1-2. arranca un nodo efímero que no valida y lee el bloque 0 por RPC: la emisión total es 1 000 000 000 OGC
     exactos, System.Account tiene EXACTAMENTE las cuentas y los saldos libres pedidos, y nadie nace con saldo
     reservado o congelado. La única cuenta de más que se admite es la de un validador con todo a cero:
     pallet_session le da un «provider» en la génesis para que pueda fijar sus llaves (medido el 12-nov);
  3-4. Sudo.Key, Session.Validators, Session.NextKeys, Aura.Authorities y las autoridades de GRANDPA (por su
     runtime API) son los pedidos;
  5. compara TODO el storage del bloque 0 con el de una génesis de referencia: la de mainnet, construida con
     el mismo WASM. Sólo puede diferir donde cambian las llaves (las cuentas, sudo, session, aura, grandpa y
     el conjunto de validadores) y la emisión total (la de mainnet nace con 0,001 OGC acuñados por
     pallet-revive; la de la testnet, con 1 000 000 000 exactos). Lo demás (fees, staking, revive, el
     multiplicador, lo que sea) tiene que ser idéntico;
  6. saca el raw (todo el storage del bloque 0), arranca otro nodo con él y exige el MISMO hash de génesis.
     El raw es el que se reparte: fija la génesis sin volver a ejecutar el GenesisBuilder en cada máquina (L-15).
Cada nodo usa puertos que se comprueban libres antes de arrancar, y su identidad de red (system_localPeerId)
tiene que ser la que su propio log anuncia: sc-cli salta a otro puerto si el suyo está ocupado, y sin esto
podría responder otro nodo. Se apagan siempre, por su PID.
"""
import argparse, json, os, re, shutil, signal, socket, subprocess, sys, tempfile, time, urllib.request

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import generar_chain_spec as gen  # noqa: E402

sys.path.insert(0, os.path.join(os.path.dirname(os.path.dirname(os.path.abspath(__file__))), "e2e"))
from rv17_tesoro import twox128, xxh64  # noqa: E402

# Dónde puede diferir la testnet de la génesis de mainnet construida con el mismo WASM, y por qué.
PUEDEN_DIFERIR = {
    ("System", "Account"): "las cuentas con llave de verdad, el grifo y la cuenta de revive",
    ("Balances", "TotalIssuance"): "mainnet nace con 0,001 OGC acuñados por pallet-revive",
    ("Sudo", "Key"): "la llave de sudo",
    ("Session", "Validators"): "los validadores",
    ("Session", "QueuedKeys"): "los validadores",
    ("Session", "NextKeys"): "las llaves de sesión",
    ("Session", "KeyOwner"): "las llaves de sesión",
    ("Aura", "Authorities"): "las llaves aura",
    ("Grandpa", "Authorities"): "las llaves grandpa",
    ("Validators", "Validators"): "el conjunto que copia la génesis de spec 22",
}
PREFIJOS = {"0x" + twox128(p) + twox128(i): (p, i) for p, i in PUEDEN_DIFERIR}


class Falla(Exception):
    pass


def rpc(url, m, p=None):
    req = urllib.request.Request(url, json.dumps({"id": 1, "jsonrpc": "2.0", "method": m, "params": p or []}).encode(),
                                 {"Content-Type": "application/json"})
    with urllib.request.urlopen(req, timeout=60) as r:
        out = json.load(r)
    if "error" in out:
        raise RuntimeError(f"{m}: {out['error']}")
    return out["result"]


def puerto_libre(puerto):
    for anfitrion in ("127.0.0.1", "0.0.0.0"):
        s = socket.socket()
        # SO_REUSEADDR: un socket en TIME_WAIT (el nodo anterior acaba de cerrarse) no cuenta como ocupado;
        # uno que ESCUCHA sí, también con esta opción. Sin ella, el nodo previo daba un rojo falso.
        s.setsockopt(socket.SOL_SOCKET, socket.SO_REUSEADDR, 1)
        try:
            s.bind((anfitrion, puerto))
        except OSError:
            return False
        finally:
            s.close()
    return True


def cola(log, n=8):
    """Las últimas líneas del log, dentro del propio mensaje de fallo: la carpeta temporal se borra al
    salir, y un «mira <log>» apuntaría a un fichero que ya no existe (Charon, 14-nov)."""
    try:
        with open(log, "rb") as f:
            lineas = f.read().decode("utf-8", "replace").splitlines()[-n:]
    except OSError:
        return ""
    return "".join(f"\n   │ {linea}" for linea in lineas)


def arrancar(nodo, args, rpc_puerto, p2p_puerto, log):
    """Arranca `nodo run <args>` en esos puertos y devuelve (proceso, url) cuando el RPC que responde es
    el SUYO: su peer id es el que su log anuncia."""
    for p in (rpc_puerto, p2p_puerto):
        if not puerto_libre(p):
            raise Falla(f"el puerto {p} está ocupado: otro proceso respondería por este nodo")
    # El hijo hereda su propia copia del descriptor: el padre cierra la suya en cuanto lo lanza.
    with open(log, "wb") as f:
        proc = subprocess.Popen([nodo, "run", *args, "--rpc-port", str(rpc_puerto), "--port", str(p2p_puerto),
                                 "--no-prometheus", "--no-mdns"], stdout=f, stderr=subprocess.STDOUT)
    url = f"http://127.0.0.1:{rpc_puerto}"
    for _ in range(180):
        if proc.poll() is not None:
            raise Falla(f"el nodo salió con código {proc.returncode}; mira {log}{cola(log)}")
        try:
            par = rpc(url, "system_localPeerId")
        except Exception:
            time.sleep(0.5)
            continue
        # El log puede ir por detrás del RPC: se espera a que anuncie su identidad. Sólo es un fallo que
        # anuncie OTRA (responde otro nodo) o que no la anuncie nunca.
        for _ in range(40):
            with open(log, errors="replace") as fl:
                anunciado = re.search(r"Local node identity is: (\S+)", fl.read())
            if anunciado:
                break
            time.sleep(0.25)
        if not anunciado:
            apagar(proc)
            raise Falla(f"el nodo no anunció su identidad en el log en 10 s; mira {log}{cola(log)}")
        if anunciado.group(1) != par:
            apagar(proc)
            raise Falla(f"en {url} responde {par}, que no es el nodo arrancado ({anunciado.group(1)}); mira {log}{cola(log)}")
        return proc, url
    apagar(proc)
    raise Falla(f"el nodo no abrió su RPC en 90 s; mira {log}{cola(log)}")


def apagar(p):
    if p and p.poll() is None:
        os.kill(p.pid, signal.SIGTERM)    # por su PID: nunca pkill
        try:
            p.wait(30)
        except subprocess.TimeoutExpired:
            os.kill(p.pid, signal.SIGKILL)
            p.wait()


def todas_las_claves(url, h, prefijo="0x"):
    out, desde = [], None
    while True:
        lote = rpc(url, "state_getKeysPaged", [prefijo, 1000, desde, h])
        out += lote
        if len(lote) < 1000:
            return out
        desde = lote[-1]


def storage(url, h):
    top = {}
    for k in todas_las_claves(url, h):
        if k.startswith("0x" + b":child_storage:".hex()):
            raise Falla("la génesis tiene child storage: este script no sabe ponerlo en el raw")
        top[k] = rpc(url, "state_getStorage", [k, h])
    return top


def compacto(b):
    """Decodifica un Compact<u32> SCALE: (valor, bytes que ocupa)."""
    m = b[0] & 3
    if m == 0:
        return b[0] >> 2, 1
    if m == 1:
        return int.from_bytes(b[:2], "little") >> 2, 2
    if m == 2:
        return int.from_bytes(b[:4], "little") >> 2, 4
    raise Falla("compact de más de 4 bytes: no lo espero aquí")


def vector_de_32(hex_scale, tam=32):
    b = bytes.fromhex(hex_scale[2:])
    n, o = compacto(b)
    return [b[o + i * tam:o + i * tam + 32] for i in range(n)]


def comprobar_fichero(spec, wasm, mainnet, jueces):
    if spec.get("chainType") != "Live":
        raise Falla(f"chainType es {spec.get('chainType')}, no Live")
    if spec.get("codeSubstitutes"):
        raise Falla("el chain spec trae codeSubstitutes: cambiarían el WASM sin tocar el hash de génesis")
    for b in spec.get("bootNodes", []):
        if not gen.BOOTNODE.match(b):
            raise Falla(f"bootnode mal escrito: {b}")
    rg = spec["genesis"].get("runtimeGenesis", {})
    if set(rg) != {"code", "config"}:
        raise Falla(f"la génesis tiene que ir como runtimeGenesis {{code, config}}, y trae {sorted(rg)}")
    if rg["code"] != "0x" + wasm.hex():
        raise Falla("el :code del chain spec no es, byte a byte, el --wasm")
    gen.comprobar(rg["config"], mainnet, jueces)
    print("   0 · el fichero: Live, sin codeSubstitutes, :code = --wasm, y la génesis pasa otra vez las guardas")
    return rg["config"]


def comprobar_estado(url, genesis):
    h = rpc(url, "chain_getBlockHash", [0])
    pre = "0x" + twox128("System") + twox128("Account")
    validadores_pedidos = {gen.a_bytes(c) for c, _, _ in genesis["session"]["keys"]}
    pedidas = {gen.a_bytes(a): int(v) for a, v in genesis["balances"]["balances"]}
    cuentas = {}
    for k in todas_las_claves(url, h, pre):
        v = bytes.fromhex(rpc(url, "state_getStorage", [k, h])[2:])
        # AccountInfo: nonce, consumers, providers, sufficients (u32) y AccountData: free, reserved, frozen.
        libre, reservado, congelado = (int.from_bytes(v[o:o + 16], "little") for o in (16, 32, 48))
        cuenta = bytes.fromhex(k[-64:])
        if reservado or congelado:
            raise Falla(f"{gen.a_ss58(cuenta)} nace con saldo reservado o congelado")
        if cuenta not in pedidas and cuenta in validadores_pedidos and libre == 0:
            continue
        cuentas[cuenta] = libre
    if cuentas != pedidas:
        sobran = {gen.a_ss58(b): v / gen.OGC for b, v in cuentas.items() if pedidas.get(b) != v}
        faltan = {gen.a_ss58(b): v / gen.OGC for b, v in pedidas.items() if cuentas.get(b) != v}
        raise Falla(f"System.Account no es la génesis pedida. En el estado: {sobran}; pedidas: {faltan}")
    emision = rpc(url, "state_getStorage", ["0x" + twox128("Balances") + twox128("TotalIssuance"), h])
    if int.from_bytes(bytes.fromhex(emision[2:]), "little") != gen.TOTAL:
        raise Falla(f"la emisión total del bloque 0 no es 1 000 000 000 OGC: {emision}")
    print(f"   1-2 · bloque 0: 1 000 000 000 OGC, y System.Account = las {len(pedidas)} cuentas pedidas y ninguna "
          f"con saldo de más")

    sudo = rpc(url, "state_getStorage", ["0x" + twox128("Sudo") + twox128("Key"), h])
    if sudo != "0x" + gen.a_bytes(genesis["sudo"]["key"]).hex():
        raise Falla(f"Sudo.Key es {sudo}, no la pedida")
    esperados = [(gen.a_bytes(c), gen.a_bytes(k["aura"]), gen.a_bytes(k["grandpa"]))
                 for c, _, k in genesis["session"]["keys"]]
    validadores = vector_de_32(rpc(url, "state_getStorage", ["0x" + twox128("Session") + twox128("Validators"), h]))
    if validadores != [c for c, _, _ in esperados]:
        raise Falla("Session.Validators no son los validadores pedidos")
    for c, a, g in esperados:
        k = "0x" + twox128("Session") + twox128("NextKeys") + xxh64(c, 0).to_bytes(8, "little").hex() + c.hex()
        if rpc(url, "state_getStorage", [k, h]) != "0x" + (a + g).hex():
            raise Falla(f"Session.NextKeys de {gen.a_ss58(c)} no son su aura y su grandpa")
    aura = vector_de_32(rpc(url, "state_getStorage", ["0x" + twox128("Aura") + twox128("Authorities"), h]))
    if aura != [a for _, a, _ in esperados]:
        raise Falla("Aura.Authorities no son las aura pedidas")
    grandpa = vector_de_32(rpc(url, "state_call", ["GrandpaApi_grandpa_authorities", "0x", h]), tam=40)
    if grandpa != [g for _, _, g in esperados]:
        raise Falla("las autoridades de GRANDPA no son las grandpa pedidas")
    print(f"   3-4 · Sudo.Key y {len(esperados)} validador(es) (Session, NextKeys, Aura y GRANDPA), los pedidos")
    return h


def diferencias(top, referencia):
    """Las claves que difieren entre dos storages, agrupadas por (pallet, item) cuando es uno admitido; las
    demás, por su prefijo de 32 bytes (o la clave entera, si es más corta)."""
    out = {}
    for k in set(top) | set(referencia):
        if top.get(k) != referencia.get(k):
            grupo = PREFIJOS.get(k[:66], k[:66])
            out[grupo] = out.get(grupo, 0) + 1
    return out


def verificar(nodo, firmador, ruta_wasm, ruta_spec, ruta_raw, esperado=None, sin_mayoria=False):
    """esperado: la génesis que el generador produce con las entradas declaradas; si se da, la del fichero
    tiene que ser idéntica. sin_mayoria: aplica la guarda de mayoría a la génesis del fichero."""
    with open(ruta_spec) as f:
        spec = json.load(f)
    with open(ruta_wasm, "rb") as f:
        wasm = f.read()
    mainnet = gen.preset(nodo, "mainnet_genesis")
    genesis = comprobar_fichero(spec, wasm, mainnet, gen.jueces_de(nodo, firmador))
    if esperado is not None and genesis != esperado:
        raise Falla("la génesis del fichero no es la que el generador produce con esas entradas: "
                    "se editó después de generarla, o las entradas no son las mismas")
    if sin_mayoria:
        gen.sin_mayoria(genesis)
    tmp = tempfile.mkdtemp(prefix="origin-verificar-")
    p = q = r = None
    try:
        ruta_validada = os.path.join(tmp, "entrada.json")
        with open(ruta_validada, "w") as f:
            json.dump(spec, f)
        p, url = arrancar(nodo, ["--chain", ruta_validada, "--tmp"], 9959, 30559, os.path.join(tmp, "construir.log"))
        h = comprobar_estado(url, genesis)
        top = storage(url, h)
        apagar(p)

        ref = dict(spec, genesis={"runtimeGenesis": {"code": spec["genesis"]["runtimeGenesis"]["code"],
                                                      "config": mainnet}})
        ruta_ref = os.path.join(tmp, "referencia.json")
        with open(ruta_ref, "w") as f:
            json.dump(ref, f)
        r, url_r = arrancar(nodo, ["--chain", ruta_ref, "--tmp"], 9961, 30561, os.path.join(tmp, "referencia.log"))
        referencia = storage(url_r, rpc(url_r, "chain_getBlockHash", [0]))
        apagar(r)
        difieren = diferencias(top, referencia)
        fuera = {g: n for g, n in difieren.items() if g not in PUEDEN_DIFERIR}
        if fuera:
            raise Falla(f"el storage del bloque 0 difiere de la génesis de mainnet fuera de las llaves: {fuera}")
        print(f"   5 · frente a la génesis de mainnet con el mismo WASM ({len(referencia)} claves), sólo difieren: "
              + ", ".join(f"{p_}.{i}" for p_, i in sorted(difieren)))

        if top.get("0x" + b":code".hex()) != "0x" + wasm.hex():
            raise Falla("el :code del bloque 0 no es el --wasm")
        raw = {k: v for k, v in spec.items() if k != "genesis"}
        raw["genesis"] = {"raw": {"top": top, "childrenDefault": {}}}
        ruta_tmp = os.path.join(tmp, "raw.json")
        raw_bytes = json.dumps(raw).encode("utf-8")
        with open(ruta_tmp, "wb") as f:
            f.write(raw_bytes)
        q, url2 = arrancar(nodo, ["--chain", ruta_tmp, "--tmp"], 9960, 30560, os.path.join(tmp, "raw.log"))
        h2 = rpc(url2, "chain_getBlockHash", [0])
        if h2 != h:
            raise Falla(f"el raw da otra génesis: {h2} frente a {h}")
        print(f"   6 · el raw ({len(top)} claves) da la misma génesis: {h}")
        # Exportar los bytes conservados, sin releer el fichero que consumió el nodo.
        # El reemplazo atómico conserva una salida anterior si la escritura falla.
        fd, entrega = tempfile.mkstemp(prefix=".origin-raw-", dir=os.path.dirname(os.path.abspath(ruta_raw)))
        try:
            with os.fdopen(fd, "wb") as f:
                f.write(raw_bytes)
            os.replace(entrega, ruta_raw)
        finally:
            if os.path.exists(entrega):
                os.unlink(entrega)
        return h
    finally:
        for proc in (p, q, r):
            apagar(proc)
        shutil.rmtree(tmp, ignore_errors=True)


def main(argv=None):
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    gen.anadir_entradas(ap)
    ap.add_argument("spec")
    ap.add_argument("--raw", required=True, help="dónde escribir el chain spec raw, sólo si todo cuadra")
    a = ap.parse_args(argv)
    try:
        esperado, _ = gen.genesis_de(a)
        h = verificar(a.nodo, a.firmador, a.wasm, a.spec, a.raw, esperado=esperado,
                      sin_mayoria=not a.permitir_mayoria)
    except (Falla, gen.Rechazo) as e:
        print(f"❌ {e}")
        return 1
    print(f"✅ génesis verificada ({h}); raw en {a.raw}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
