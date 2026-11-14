"""La guarda de construir_wasm.py: un WASM viejo o de otra spec no se entrega (Charon, 14-nov)."""
import os
from pathlib import Path
import sys
import tempfile
import time
import unittest

sys.path.insert(0, str(Path(__file__).resolve().parent))
import construir_wasm as cw


def compact(n):
    assert n < 64
    return bytes([n << 2])


def leb(n):
    out = bytearray()
    while True:
        b = n & 0x7F
        n >>= 7
        out.append(b | (0x80 if n else 0))
        if not n:
            return bytes(out)


def wasm_con_version(spec, nombre=b"origin-chain"):
    """Un módulo mínimo con la sección personalizada que escribe sp_version."""
    cuerpo = (compact(len(nombre)) + nombre + compact(3) + b"imp" + (1).to_bytes(4, "little")
              + spec.to_bytes(4, "little") + (1).to_bytes(4, "little"))
    seccion = leb(len(b"runtime_version")) + b"runtime_version" + cuerpo
    otra = leb(4) + b"otra" + b"\x01\x02"                      # una sección personalizada que no es la buena
    return (b"\0asm\x01\0\0\0" + b"\x00" + leb(len(otra)) + otra
            + b"\x00" + leb(len(seccion)) + seccion)


class LaVersionDelWasm(unittest.TestCase):
    def test_lee_nombre_y_spec_de_la_seccion(self):
        self.assertEqual(cw.version_del_wasm(wasm_con_version(24)), ("origin-chain", 24))

    def test_un_fichero_que_no_es_wasm_o_sin_seccion_se_rechaza(self):
        with self.assertRaisesRegex(cw.Viejo, "no es un módulo WASM"):
            cw.version_del_wasm(b"\x52\xbc\x53\x76comprimido")
        with self.assertRaisesRegex(cw.Viejo, "no tiene sección runtime_version"):
            cw.version_del_wasm(b"\0asm\x01\0\0\0")

    def test_control_positivo_con_el_wasm_real_si_esta_construido(self):
        objetivo = os.environ.get("CARGO_TARGET_DIR") or os.path.join(cw.RAIZ, "target")
        real = Path(objetivo) / "release" / "wbuild" / "origin-chain-runtime" / "origin_chain_runtime.compact.wasm"
        if not real.exists():
            self.skipTest("sin WASM construido en este target")
        nombre, spec = cw.version_del_wasm(real.read_bytes())
        self.assertEqual(nombre, "origin-chain")
        self.assertGreater(spec, 23)

    def test_lib_rs_declara_un_solo_spec_version(self):
        self.assertGreater(cw.spec_declarada(), 0)
        with tempfile.TemporaryDirectory() as d:
            lib = Path(d) / "lib.rs"
            lib.write_text("    spec_version: 7,\n    spec_version: 8,\n")
            with self.assertRaisesRegex(cw.Viejo, "un solo spec_version"):
                cw.spec_declarada(str(lib))


class LaGuardaNoEntregaUnWasmViejo(unittest.TestCase):
    """El criterio: los dos WASM los escribió ESTA ejecución, y dicen la spec declarada."""

    def preparar(self, d, spec, hace_segundos=(0, 0)):
        plano = Path(d) / "runtime.compact.wasm"
        comprimido = Path(d) / "runtime.compact.compressed.wasm"
        plano.write_bytes(wasm_con_version(spec))
        comprimido.write_bytes(b"\x52\xbc\x53\x76comprimido")
        ahora = time.time()
        for f, hace in zip((plano, comprimido), hace_segundos):
            os.utime(f, (ahora - hace, ahora - hace))
        return (str(plano), str(comprimido)), ahora - 5

    def test_los_wasm_de_esta_ejecucion_con_su_spec_pasan(self):
        with tempfile.TemporaryDirectory() as d:
            wasms, desde = self.preparar(d, 24)
            self.assertEqual(cw.comprobar(wasms, 24, desde), 24)

    def test_un_wasm_de_otra_spec_no_pasa(self):
        """Lo del 14-nov: en wbuild había un WASM de la spec 23 con la 24 declarada."""
        with tempfile.TemporaryDirectory() as d:
            wasms, desde = self.preparar(d, 23)
            with self.assertRaisesRegex(cw.Viejo, "spec 23; lib.rs declara origin-chain spec 24"):
                cw.comprobar(wasms, 24, desde)

    def test_un_wasm_de_antes_de_este_build_no_pasa_aunque_su_spec_cuadre(self):
        """Lo de la spec 20: el código cambió sin subir la spec, y wbuild guardaba el WASM anterior."""
        with tempfile.TemporaryDirectory() as d:
            wasms, desde = self.preparar(d, 24, hace_segundos=(3600, 0))
            with self.assertRaisesRegex(cw.Viejo, "no lo escribió este build"):
                cw.comprobar(wasms, 24, desde)

    def test_un_comprimido_de_antes_no_pasa_aunque_el_plano_sea_nuevo(self):
        """El que se despliega es el comprimido: también tiene que ser de esta ejecución."""
        with tempfile.TemporaryDirectory() as d:
            wasms, desde = self.preparar(d, 24, hace_segundos=(0, 3600))
            with self.assertRaisesRegex(cw.Viejo, "compressed.wasm no lo escribió este build"):
                cw.comprobar(wasms, 24, desde)


if __name__ == "__main__":
    unittest.main()
