"""Comprueba las fronteras del ensayo con RPC y envíos controlados, sin red."""

import contextlib
import importlib.util
import io
from pathlib import Path
import unittest
from unittest.mock import patch


SCRIPT = Path(__file__).resolve().parents[1] / "e2e" / "spec23_contratos.py"


def cargar():
    spec = importlib.util.spec_from_file_location("spec23_bajo_prueba", SCRIPT)
    m = importlib.util.module_from_spec(spec)
    with patch("urllib.request.urlopen", side_effect=AssertionError("HTTP prohibido")):
        spec.loader.exec_module(m)
    return m


class FronteraDelEnsayo(unittest.TestCase):
    def ejecutar(self, altura=999, version=22, permiso="efimero"):
        m = cargar()
        h = "ab" * 32
        env = {} if permiso is None else {"ORIGIN_ENSAYO": permiso}
        with patch.dict(m.os.environ, env, clear=True), \
                patch.object(m, "best", return_value=altura) as best, \
                patch.object(m, "rpc", return_value={"result": {"specVersion": version}}) as rpc, \
                patch.object(m, "codigo", return_value=(h, 64)) as codigo, \
                patch.object(m, "codigos_guardados", side_effect=[[h], []]), \
                patch.object(m, "enviar", return_value=(1, ["ExtrinsicSuccess"])) as enviar, \
                patch("urllib.request.urlopen", side_effect=AssertionError("HTTP prohibido")), \
                patch("subprocess.run", side_effect=AssertionError("procesos prohibidos")), \
                contextlib.redirect_stdout(io.StringIO()):
            rechazo = False
            try:
                m.antes()
            except SystemExit as e:
                self.assertEqual(e.code, 1)
                rechazo = True
        return rechazo, best.call_count, rpc.call_count, codigo.call_count, enviar.call_args_list

    def test_sin_peticion_explicita_no_consulta_ni_firma(self):
        for permiso in (None, "si", "EFIMERO"):
            with self.subTest(permiso=permiso):
                rechazo, best, rpc, codigo, envios = self.ejecutar(permiso=permiso)
                self.assertTrue(rechazo)
                self.assertEqual((best, rpc, codigo, envios), (0, 0, 0, []))

    def test_altura_mil_y_superior_rechazan_antes_de_preparar_o_enviar(self):
        for altura in (1000, 1001, 1_000_000):
            with self.subTest(altura=altura):
                rechazo, _, rpc, codigo, envios = self.ejecutar(altura=altura)
                self.assertTrue(rechazo, f"altura {altura}: el ensayo debe negarse")
                self.assertEqual((rpc, codigo, envios), (0, 0, []))

    def test_el_borde_inferior_sigue_permitiendo_el_ensayo(self):
        rechazo, best, rpc, codigo, envios = self.ejecutar(altura=999)
        self.assertFalse(rechazo)
        self.assertEqual((best, rpc, codigo), (1, 1, 1))
        self.assertEqual([c.args[0] for c in envios], ["subir_codigo", "retirar_codigo:" + "ab" * 32])

    def test_otra_version_no_prepara_ni_envia_codigo(self):
        rechazo, _, _, codigo, envios = self.ejecutar(version=23)
        self.assertTrue(rechazo)
        self.assertEqual((codigo, envios), (0, []))


if __name__ == "__main__":
    unittest.main()
