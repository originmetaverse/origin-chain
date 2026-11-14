"""La fase real del decodificador debe asociarse al extrinsic exacto, sin procesos ni RPC."""
import sys
from pathlib import Path
import unittest

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "e2e"))
import l19_genesis as ensayo


class FaseDelExtrinsic(unittest.TestCase):
    def test_selecciona_la_fase_con_namespace_que_emite_el_firmador(self):
        propio = "Phase::ApplyExtrinsic(1) · System(Event::ExtrinsicSuccess { class: Normal })"
        filas = ["Phase::Initialization · Emission(Event::BlockRewardReleased {})",
                 "Phase::ApplyExtrinsic(0) · System(Event::ExtrinsicSuccess { class: Mandatory })",
                 propio,
                 "Phase::ApplyExtrinsic(10) · System(Event::ExtrinsicSuccess { class: Normal })"]
        self.assertEqual(ensayo.eventos_del_extrinsic("\n".join(filas), 1), [propio])

    def test_el_exito_inherente_no_oculta_una_transferencia_fallida(self):
        fallo = "Phase::ApplyExtrinsic(1) · System(Event::ExtrinsicFailed { error: InsufficientBalance })"
        filas = ["Phase::ApplyExtrinsic(0) · System(Event::ExtrinsicSuccess { class: Mandatory })", fallo]
        propios = ensayo.eventos_del_extrinsic("\n".join(filas), 1)
        self.assertEqual(propios, [fallo])
        self.assertFalse(any("ExtrinsicSuccess" in e for e in propios))


if __name__ == "__main__":
    unittest.main()
