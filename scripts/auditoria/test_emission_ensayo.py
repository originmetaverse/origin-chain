"""La selección ambigua del ensayo se rechaza antes de arrancar nodos."""
import contextlib
import io
import os
from pathlib import Path
import sys
import unittest
from unittest.mock import patch

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "e2e"))
import l18_emision as ensayo


class ModoDelEnsayo(unittest.TestCase):
    def test_los_modos_son_excluyentes_antes_de_generar_llaves(self):
        with patch.dict(os.environ, {"ORIGIN_NODO": "nodo-de-prueba", "ORIGIN_WASM": "wasm-de-prueba"}), \
                patch.object(ensayo, "llaves_de_sesion", side_effect=AssertionError("no debe arrancar")) as llaves, \
                contextlib.redirect_stdout(io.StringIO()) as salida:
            with self.assertRaises(SystemExit) as r:
                ensayo.ensayo(True, True)
            self.assertEqual(r.exception.code, 1)
            self.assertIn("elige sólo un modo", salida.getvalue())
            llaves.assert_not_called()


if __name__ == "__main__":
    unittest.main()
