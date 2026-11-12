"""Regresión sin red: comprobar no firma ni altera el conjunto de validadores.

    python3 -m unittest discover -s scripts/auditoria -p 'test_*.py' -v
"""

import contextlib
import importlib.util
import io
from pathlib import Path
import unittest
from unittest.mock import patch


SCRIPT = Path(__file__).resolve().parents[1] / "e2e" / "spec22_validadores.py"


def cargar():
    spec = importlib.util.spec_from_file_location("spec22_bajo_prueba", SCRIPT)
    module = importlib.util.module_from_spec(spec)
    with patch("urllib.request.urlopen", side_effect=AssertionError("red prohibida")):
        spec.loader.exec_module(module)
    return module


def rechazo(call):
    if call.startswith("alta_validador:"):
        return 1, ["Sudid Err Module index: 15, error: [4, 0, 0, 0]"]
    if call.startswith("baja_validador:"):
        return 2, ["Sudid Err Module index: 15, error: [3, 0, 0, 0]"]
    return 3, ["ExtrinsicFailed index: 0, error: [5, 0, 0, 0]"]


class ComprobarSinEfectos(unittest.TestCase):
    def test_comprobar_con_dos_validadores_no_envia_ninguna_transaccion(self):
        m = cargar()
        inicial = [m.ALICE_HEX, "03" * 32]  # Bob no es validador ni tiene llaves.
        deseado = inicial.copy()
        llamadas = []

        def estado():
            return dict(deseado=deseado.copy(), sesion=inicial.copy(), aura=[], grandpa=[])

        def enviar(call, *args, **kwargs):
            llamadas.append(call)
            if call.startswith("alta_validador:"):
                return rechazo(call)
            if call.startswith("baja_validador:"):
                # remove_validator(Root) permite quitar uno de dos: MinValidators = 1.
                deseado.remove(call.split("0x")[1])
                return 2, ["Sudid Ok", "ValidatorRemoved"]
            return 3, ["ExtrinsicFailed index: 0, error: [5, 0, 0, 0]"]

        with patch.object(m, "rpc", return_value={"result": {"specVersion": 22}}), \
                patch.object(m, "estado", side_effect=estado), \
                patch.object(m, "enviar", side_effect=enviar), \
                patch("urllib.request.urlopen", side_effect=AssertionError("red prohibida")), \
                patch("subprocess.run", side_effect=AssertionError("procesos prohibidos")), \
                contextlib.redirect_stdout(io.StringIO()):
            m.comprobar()
        self.assertEqual(llamadas, [], "comprobar debe ser de sólo lectura, también con varios validadores")
        self.assertEqual(deseado, inicial)

    def test_comprobar_con_un_validador_tampoco_firma(self):
        m = cargar()
        e = dict(deseado=[m.ALICE_HEX], sesion=[m.ALICE_HEX], aura=[], grandpa=[])
        with patch.object(m, "rpc", return_value={"result": {"specVersion": 22}}), \
                patch.object(m, "estado", return_value=e), \
                patch.object(m, "enviar", side_effect=rechazo) as enviar, \
                contextlib.redirect_stdout(io.StringIO()):
            m.comprobar()
        self.assertEqual(enviar.call_count, 0)

    def test_rechazos_aborta_con_varios_validadores_antes_de_firmar(self):
        m = cargar()
        e = dict(deseado=[m.ALICE_HEX, "03" * 32], sesion=[m.ALICE_HEX, "03" * 32])

        def rpc(method, params=None):
            return {"result": {"specVersion": 22}} if method == "state_getRuntimeVersion" else {"result": None}

        with patch.object(m, "rpc", side_effect=rpc), \
                patch.object(m, "estado", return_value=e), \
                patch.object(m, "enviar", side_effect=rechazo) as enviar, \
                contextlib.redirect_stdout(io.StringIO()), self.assertRaises(SystemExit):
            m.rechazos()
        enviar.assert_not_called()

    def test_rechazos_aborta_si_bob_ya_tiene_llaves_antes_de_firmar(self):
        m = cargar()
        e = dict(deseado=[m.ALICE_HEX], sesion=[m.ALICE_HEX])

        def rpc(method, params=None):
            if method == "state_getRuntimeVersion":
                return {"result": {"specVersion": 22}}
            self.assertEqual(method, "state_getStorage")
            self.assertTrue(params[0].startswith(m.k("Session", "NextKeys")))
            return {"result": "0x01"}

        with patch.object(m, "rpc", side_effect=rpc), patch.object(m, "estado", return_value=e), \
                patch.object(m, "enviar", side_effect=rechazo) as enviar, \
                contextlib.redirect_stdout(io.StringIO()), \
                self.assertRaises(SystemExit):
            m.rechazos()
        enviar.assert_not_called()

    def test_rechazos_sigue_probando_los_tres_caminos_en_su_fixture(self):
        m = cargar()
        e = dict(deseado=[m.ALICE_HEX], sesion=[m.ALICE_HEX])

        def rpc(method, params=None):
            return {"result": {"specVersion": 22}} if method == "state_getRuntimeVersion" else {"result": None}

        with patch.object(m, "rpc", side_effect=rpc), patch.object(m, "estado", return_value=e), \
                patch.object(m, "enviar", side_effect=rechazo) as enviar, \
                contextlib.redirect_stdout(io.StringIO()):
            m.rechazos()
        self.assertEqual([c.args[0] for c in enviar.call_args_list], [
            f"alta_validador:0x{m.BOB_HEX}", f"baja_validador:0x{m.ALICE_HEX}", "purgar_llaves"
        ])


if __name__ == "__main__":
    unittest.main()
