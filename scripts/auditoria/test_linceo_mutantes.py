#!/usr/bin/env python3
"""Comprueba sin compilar que los 15 mutantes de `linceo_mutantes_i1_i12.py`
casan exactamente una vez con el árbol actual del repositorio.
"""

from pathlib import Path
import unittest

import linceo_mutantes_i1_i12 as m

RAIZ = Path(__file__).resolve().parents[2]


def comprobar_patron_unico(mutante, raiz=RAIZ):
    ruta = raiz / mutante.fichero
    assert ruta.is_file(), f"{mutante.codigo}: no existe {mutante.fichero}"
    texto = ruta.read_text(encoding="utf-8")
    n = texto.count(mutante.original)
    assert n == 1, (
        f"{mutante.codigo} ({mutante.fichero}): se esperaba 1 ocurrencia del "
        f"patrón original y hay {n}"
    )
    assert mutante.original != mutante.mutado, (
        f"{mutante.codigo}: el patrón mutado es idéntico al original"
    )


class TestLinceoMutantes(unittest.TestCase):
    def test_todos_los_patrones_casan_una_sola_vez(self):
        self.assertGreaterEqual(len(m.MUTANTES), 15)
        for mut in m.MUTANTES:
            with self.subTest(codigo=mut.codigo):
                comprobar_patron_unico(mut)

    def test_contrafactual_patron_inventado_falla_en_asercion(self):
        falso = m.Mutante(
            codigo="M_FALSO",
            invariante="I-0",
            nombre="Patrón inexistente de control",
            fichero="scripts/auditoria/linceo_mutantes_i1_i12.py",
            original="PATRON_INEXISTENTE_QUE_NO_DEBE_CASAR_JAMAS",
            mutado="OTRO",
            comando=["true"],
        )
        with self.assertRaises(AssertionError):
            comprobar_patron_unico(falso)


if __name__ == "__main__":
    unittest.main()
