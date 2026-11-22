"""Contraste de cabeceras que un ensayo con un único validador no suele producir."""
import unittest

from l20_cupo import comprobar_finalidad


class FinalidadL20(unittest.TestCase):
    def rpc(self, altura_final, canonico):
        def consultar(metodo, parametros=None):
            if metodo == "chain_getFinalizedHead":
                return "cabeza-final"
            if metodo == "chain_getHeader" and parametros == ["cabeza-final"]:
                return {"number": hex(altura_final)}
            if metodo == "chain_getBlockHash" and parametros == [6] and altura_final >= 6:
                return canonico
            self.fail(f"consulta inesperada: {metodo} {parametros}")
        return consultar

    def test_espera_a_que_la_altura_este_finalizada(self):
        self.assertIsNone(comprobar_finalidad(self.rpc(5, "otro"), 6, "pago"))

    def test_confirma_el_mismo_bloque_en_la_altura_o_despues(self):
        for altura in (6, 7):
            with self.subTest(altura=altura):
                self.assertEqual(comprobar_finalidad(self.rpc(altura, "pago"), 6, "pago"),
                                 "cabeza-final")

    def test_rechaza_una_inclusion_que_ya_no_es_canonica(self):
        with self.assertRaisesRegex(AssertionError, "pago.*otro"):
            comprobar_finalidad(self.rpc(7, "otro"), 6, "pago")


if __name__ == "__main__":
    unittest.main()
