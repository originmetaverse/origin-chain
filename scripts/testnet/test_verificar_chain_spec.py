"""Regresiones del verificador con proceso/RPC controlados; no arranca nodos."""

import copy
import io
import json
from pathlib import Path
import tempfile
import unittest
from contextlib import redirect_stdout
from unittest.mock import Mock, patch

import generar_chain_spec as gen
import verificar_chain_spec as ver
import test_generar_chain_spec as datos


class GuardasDelFichero(unittest.TestCase):
    def comprobar(self, genesis):
        spec = gen.chain_spec(genesis, b"wasm-de-prueba", "ensayo", "ensayo", "ogct", [])
        with redirect_stdout(io.StringIO()):
            return ver.comprobar_fichero(spec, b"wasm-de-prueba", datos.mainnet(), datos.JUECES)

    def test_configuracion_del_generador_pasa(self):
        g = datos.transformar()
        self.assertEqual(self.comprobar(g), g)

    def test_los_roles_con_llave_no_son_cuentas_de_pallet_ni_se_solapan(self):
        for sudo in (gen.GVTRY, datos.CUENTA, datos.GRANDPA):
            with self.subTest(sudo=sudo.hex()):
                g = datos.transformar()
                g["sudo"]["key"] = gen.a_ss58(sudo)
                with self.assertRaises((gen.Rechazo, ver.Falla)):
                    self.comprobar(g)

    def test_no_acepta_un_pool_o_un_vault_distinto_al_de_mainnet(self):
        for cuenta in (gen.ECOSY, gen.GVTRY, datos.SUDO, gen.REVIVE):
            with self.subTest(cuenta=cuenta.hex()):
                g = datos.transformar()
                for a in g["balances"]["balances"]:
                    if gen.a_bytes(a[0]) == cuenta:
                        a[1] -= 1
                    elif gen.a_bytes(a[0]) == datos.RESERVA:
                        a[1] += 1
                # Se conserva el total: el rechazo tiene que defender también el reparto fijo.
                self.assertEqual(sum(v for _, v in g["balances"]["balances"]), gen.TOTAL)
                with self.assertRaises((gen.Rechazo, ver.Falla)):
                    self.comprobar(g)

    def test_el_conjunto_vacio_no_es_una_genesis_publica(self):
        g = datos.transformar()
        g["session"]["keys"] = []
        with self.assertRaises((gen.Rechazo, ver.Falla)):
            self.comprobar(g)

    def test_sudo_y_validador_no_coinciden_aunque_el_reparto_se_conserve(self):
        g = datos.transformar()
        g["sudo"]["key"] = gen.a_ss58(datos.CUENTA)
        for a in g["balances"]["balances"]:
            if gen.a_bytes(a[0]) == datos.SUDO:
                a[0] = gen.a_ss58(datos.CUENTA)
        with self.assertRaises((gen.Rechazo, ver.Falla)):
            self.comprobar(g)

    def test_la_cuenta_y_el_identificador_de_sesion_coinciden(self):
        g = datos.transformar()
        g["session"]["keys"][0][1] = gen.a_ss58(datos.GRANDPA)
        with self.assertRaises((gen.Rechazo, ver.Falla)):
            self.comprobar(g)

    def test_una_cuenta_no_puede_aparecer_dos_veces_en_balances(self):
        g = datos.transformar()
        a, valor = g["balances"]["balances"][0]
        g["balances"]["balances"][0][1] = valor - 1
        g["balances"]["balances"].append([a, 1])
        # Su propio mensaje: sin él, la guarda de saldos fijos lo tapaba y el mutante sobrevivía.
        with self.assertRaisesRegex(gen.Rechazo, "repite una cuenta de balances"):
            self.comprobar(g)

    def test_el_grifo_no_nace_con_saldo_cero_o_negativo(self):
        for saldo in (0, -1):
            with self.subTest(saldo=saldo):
                g = datos.transformar()
                grifo = next(a for a in g["balances"]["balances"] if gen.a_bytes(a[0]) == datos.GRIFO)
                reserva = next(a for a in g["balances"]["balances"] if gen.a_bytes(a[0]) == datos.RESERVA)
                reserva[1] += grifo[1] - saldo
                grifo[1] = saldo
                with self.assertRaises((gen.Rechazo, ver.Falla)):
                    self.comprobar(g)


class FronterasDeLosFicheros(unittest.TestCase):
    def ejecutar(self, cambiar_spec=False, cambiar_raw=False, raw_incorrecto=False, salida_previa=False,
                 emision_referencia_distinta=False):
        # Sólo se dobla el proceso/RPC y la construcción de storage del nodo. Los
        # pasos de comprobar fichero, diferencias, :code y exportación son reales.
        with tempfile.TemporaryDirectory(prefix="origin-auditoria-") as d:
            d = Path(d)
            wasm = b"wasm-de-prueba"
            g = datos.transformar()
            spec = gen.chain_spec(g, wasm, "ensayo", "ensayo", "ogct", [])
            entrada, ruta_wasm, salida = d / "spec.json", d / "runtime.wasm", d / "raw.json"
            entrada.write_text(json.dumps(spec))
            ruta_wasm.write_bytes(wasm)
            if salida_previa:
                salida.write_bytes(b"entrega-anterior")
            top = {"0x3a636f6465": "0x" + wasm.hex()}
            arrancados = []
            observados = {}

            def arrancar(nodo, args, *rest):
                ruta = Path(args[args.index("--chain") + 1])
                if not arrancados and cambiar_spec:
                    alterado = copy.deepcopy(spec)
                    alterado["genesis"]["runtimeGenesis"]["config"]["sudo"]["key"] = gen.a_ss58(datos.CUENTA)
                    entrada.write_text(json.dumps(alterado))
                cargado = json.loads(ruta.read_bytes())
                indice = len(arrancados)
                arrancados.append(cargado)
                if indice == 2:
                    observados["raw_cargado"] = copy.deepcopy(cargado)
                    if cambiar_raw:
                        alterado = copy.deepcopy(cargado)
                        alterado["genesis"]["raw"]["top"]["0x3a636f6465"] = "0x00"
                        ruta.write_text(json.dumps(alterado))
                return Mock(), f"nodo-{indice}"

            def rpc(url, metodo, args=None):
                self.assertEqual(metodo, "chain_getBlockHash")
                return "0xotro" if url == "nodo-2" and raw_incorrecto else "0xverificado"

            def storage(url, _hash):
                estado = dict(top)
                clave = "0x" + ver.twox128("Balances") + ver.twox128("TotalIssuance")
                valor = gen.TOTAL + (gen.DEPOSITO_EXISTENCIAL
                                     if emision_referencia_distinta and url == "nodo-1" else 0)
                estado[clave] = "0x" + valor.to_bytes(16, "little").hex()
                return estado

            with patch.object(gen, "preset", return_value=datos.mainnet()), \
                    patch.object(gen, "jueces_de", return_value=datos.JUECES), \
                    patch.object(ver, "arrancar", side_effect=arrancar), \
                    patch.object(ver, "apagar"), \
                    patch.object(ver, "comprobar_estado", return_value="0xverificado"), \
                    patch.object(ver, "storage", side_effect=storage), \
                    patch.object(ver, "rpc", side_effect=rpc), \
                    patch("urllib.request.urlopen", side_effect=AssertionError("HTTP prohibido")), \
                    patch("subprocess.Popen", side_effect=AssertionError("procesos prohibidos")), \
                    redirect_stdout(io.StringIO()):
                try:
                    ver.verificar("nodo", "firmador", str(ruta_wasm), str(entrada), str(salida))
                except ver.Falla:
                    if salida_previa:
                        self.assertEqual(salida.read_bytes(), b"entrega-anterior")
                    else:
                        self.assertFalse(salida.exists())
                    return None, arrancados, observados
            return json.loads(salida.read_bytes()), arrancados, observados

    def test_el_raw_que_sale_es_el_que_cargo_el_nodo(self):
        salida, _, observados = self.ejecutar(cambiar_raw=True)
        if salida is not None:
            self.assertEqual(salida, observados["raw_cargado"],
                             "no se exportan bytes distintos de los comprobados")

    def test_el_nodo_recibe_la_configuracion_que_se_valido(self):
        _, arrancados, _ = self.ejecutar(cambiar_spec=True)
        self.assertEqual(arrancados[0]["genesis"]["runtimeGenesis"]["config"], datos.transformar())

    def test_un_hash_raw_distinto_no_produce_salida(self):
        salida, _, _ = self.ejecutar(raw_incorrecto=True)
        self.assertIsNone(salida)

    def test_un_hash_raw_distinto_conserva_una_entrega_anterior(self):
        salida, _, _ = self.ejecutar(raw_incorrecto=True, salida_previa=True)
        self.assertIsNone(salida)

    def test_la_emision_de_mainnet_y_testnet_debe_coincidir_exactamente(self):
        salida, arrancados, _ = self.ejecutar(emision_referencia_distinta=True)
        self.assertIsNone(salida, "no se exporta raw si mainnet todavía acuña un ED de más")
        self.assertEqual(len(arrancados), 2, "se rechaza antes de arrancar el raw")

    def test_sin_interferencias_exporta_la_genesis_comprobada(self):
        salida, _, observados = self.ejecutar()
        self.assertEqual(salida, observados["raw_cargado"])


class LoVerificadoEsLoQueSeGenero(unittest.TestCase):
    """Charon, al aterrizar TEMIS-L18-01: la segunda vara admite que el vault crezca (el reparto le pasa
    reserva). Lo que cierra un JSON editado dentro de las reglas es rehacer la génesis con las entradas."""

    def spec_y_ruta(self, d, genesis):
        spec = gen.chain_spec(genesis, b"wasm-de-prueba", "ensayo", "ensayo", "ogct", [])
        entrada, wasm = Path(d) / "spec.json", Path(d) / "runtime.wasm"
        entrada.write_text(json.dumps(spec))
        wasm.write_bytes(b"wasm-de-prueba")
        return str(entrada), str(wasm)

    def verificar(self, genesis, **kwargs):
        with tempfile.TemporaryDirectory(prefix="origin-auditoria-") as d:
            entrada, wasm = self.spec_y_ruta(d, genesis)
            with patch.object(gen, "preset", return_value=datos.mainnet()), \
                    patch.object(gen, "jueces_de", return_value=datos.JUECES), \
                    patch.object(ver, "arrancar", side_effect=AssertionError("no debía arrancar ningún nodo")), \
                    redirect_stdout(io.StringIO()):
                ver.verificar("nodo", "firmador", wasm, entrada, str(Path(d) / "raw.json"), **kwargs)

    def test_un_json_editado_dentro_de_las_reglas_no_pasa_si_se_rehace(self):
        bueno = datos.transformar()
        editado = copy.deepcopy(bueno)
        for a in editado["balances"]["balances"]:
            if gen.a_bytes(a[0]) == datos.RESERVA:
                a[1] -= 1
            elif gen.a_bytes(a[0]) == gen.GVTRY:
                a[1] += 1
        gen.comprobar(editado, datos.mainnet(), datos.JUECES)  # la segunda vara lo admite...
        with self.assertRaisesRegex(ver.Falla, "no es la que el generador produce"):
            self.verificar(editado, esperado=bueno)            # ...pero rehacerla lo delata

    def test_la_mayoria_tambien_la_niega_el_verificador(self):
        with self.assertRaisesRegex(gen.Rechazo, "el DAO de la testnet sería esa cuenta"):
            self.verificar(datos.transformar(), sin_mayoria=True)

    def test_un_vault_menor_que_el_de_mainnet_no_pasa(self):
        g = datos.transformar()
        for a in g["balances"]["balances"]:
            if gen.a_bytes(a[0]) == gen.GVTRY:
                a[1] -= 1
            elif gen.a_bytes(a[0]) == datos.RESERVA:
                a[1] += 1
        with self.assertRaisesRegex(gen.Rechazo, "menos que en mainnet"):
            gen.comprobar(g, datos.mainnet(), datos.JUECES)

    def test_una_cuenta_de_pallet_de_mas_no_pasa(self):
        g = datos.transformar()
        reserva = next(a for a in g["balances"]["balances"] if gen.a_bytes(a[0]) == datos.RESERVA)
        reserva[1] -= 10**18
        g["balances"]["balances"].append([gen.a_ss58(gen.de_pallet(b"og/subsy")), 10**18])
        with self.assertRaisesRegex(gen.Rechazo, "exactamente el pool, el vault y revive"):
            gen.comprobar(g, datos.mainnet(), datos.JUECES)

    def test_con_el_reparto_el_vault_crece_y_pasa(self):
        hermanas = [(f"h{i}", datos.llave(f"h{i}"), datos.M) for i in range(15)]
        g = datos.transformar(grifo_saldo=10 * datos.M, reparto=hermanas, al_tesoro=300 * datos.M)
        gen.comprobar(g, datos.mainnet(), datos.JUECES)
        gen.sin_mayoria(g)


class ElNodoQueRespondeEsElArrancado(unittest.TestCase):
    """sc-cli salta a otro puerto si el suyo está ocupado: el peer id del RPC tiene que ser el del log."""

    def arrancar(self, anuncio):
        with tempfile.TemporaryDirectory(prefix="origin-auditoria-") as d:
            log = Path(d) / "nodo.log"
            proc = Mock()
            proc.poll.return_value = None

            def popen(*args, **kwargs):
                log.write_text(anuncio)
                return proc

            with patch.object(ver, "puerto_libre", return_value=True), \
                    patch.object(ver.subprocess, "Popen", side_effect=popen), \
                    patch.object(ver, "rpc", return_value="12D3KooWEsteNodo"), \
                    patch.object(ver, "apagar"), patch.object(ver.time, "sleep"):
                return ver.arrancar("nodo", ["--chain", "x"], 1, 2, str(log))

    def test_si_el_log_anuncia_el_mismo_peer_id_arranca(self):
        _, url = self.arrancar("… Local node identity is: 12D3KooWEsteNodo\n")
        self.assertEqual(url, "http://127.0.0.1:1")

    def test_si_responde_otro_nodo_falla(self):
        with self.assertRaisesRegex(ver.Falla, "no es el nodo arrancado"):
            self.arrancar("… Local node identity is: 12D3KooWOtroNodo\n")

    def test_si_el_log_nunca_anuncia_identidad_falla(self):
        with self.assertRaisesRegex(ver.Falla, "no anunció su identidad"):
            self.arrancar("… sin identidad\n")

    def test_si_el_nodo_muere_el_fallo_trae_su_error_aunque_se_borre_el_log(self):
        """Charon, 14-nov: el E2E borra su carpeta al salir, y «mira <log>» apuntaba a un fichero que ya
        no existía. El error del nodo tiene que viajar en el propio mensaje."""
        with tempfile.TemporaryDirectory(prefix="origin-auditoria-") as d:
            log = Path(d) / "nodo.log"
            proc = Mock()
            proc.poll.return_value = 1
            proc.returncode = 1

            def popen(*args, **kwargs):
                log.write_text("arranque\nError: Development wasm not available\n")
                return proc

            with patch.object(ver, "puerto_libre", return_value=True), \
                    patch.object(ver.subprocess, "Popen", side_effect=popen):
                with self.assertRaises(ver.Falla) as r:
                    ver.arrancar("nodo", ["--dev"], 1, 2, str(log))
        self.assertIn("salió con código 1", str(r.exception))
        self.assertIn("Error: Development wasm not available", str(r.exception))
        self.assertEqual(ver.cola(str(log)), "", "sin log no hay cola, y no se rompe")


if __name__ == "__main__":
    unittest.main()
