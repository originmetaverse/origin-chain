"""Las guardas del generador del chain spec de la testnet pública (L-18), sin red ni nodo.

    python3 -m unittest discover -s scripts/testnet -p 'test_*.py' -v

La génesis de mainnet de los tests es sintética, construida con las mismas cuentas que trae el preset de
verdad; las llaves débiles las juzga un doble con las tres que encontró la revisión de RV14. El preset, el
firmador y el WASM de verdad los ejercita el E2E (scripts/e2e/l18_emision.py).
"""
import copy
import hashlib
import io
import os
import sys
import unittest
from contextlib import redirect_stderr, redirect_stdout
from unittest.mock import patch

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import generar_chain_spec as gen  # noqa: E402

M = 10**6 * gen.OGC
ALICE = bytes.fromhex("d43593c715fdd31c61141abd04a99fd6822c8558854ccde39a5684e7a56da27d")
BOB_ED = bytes.fromhex("d17c2d7823ebf260fd138f2d7e27d114c0145d968b5ff5006125f2414fadae69")
PROHIBIDAS = {ALICE, BOB_ED}
DEBILES = {bytes.fromhex(h) for h in (
    "0100000000000000000000000000000000000000000000000000000000000000",   # identidad
    "ecffffffffffffffffffffffffffffffffffffffffffffffffffffffffffff7f",   # orden 2
    "eeffffffffffffffffffffffffffffffffffffffffffffffffffffffffffff7f",   # identidad no canónica
)}
# Un punto de orden 8: 31 bytes distintos, así que la entropía no lo ve (segunda revisión, 12-nov).
ORDEN_8 = bytes.fromhex("26e8958fc2b227b045c3f489f2ef98f0d5dfac05d3c63339b13802886d53fc05")
PEQUENOS = DEBILES | {ORDEN_8}
JUECES = gen.Jueces(PROHIBIDAS, DEBILES.__contains__, PEQUENOS.__contains__)


def llave(nombre):
    """32 bytes con aspecto de llave al azar, reproducibles."""
    return hashlib.blake2b(nombre.encode(), digest_size=32).digest()


SUDO, RESERVA, GRIFO, CUENTA, GRANDPA = (llave(n) for n in ("sudo", "reserva", "grifo", "cuenta", "grandpa"))


def mainnet():
    lugar = gen.a_ss58(b"\xca\xfe" + b"\0" * 30)
    return {
        "balances": {"balances": [
            [gen.a_ss58(gen.ECOSY), 400 * M], [gen.a_ss58(gen.GVTRY), 249 * M],
            [gen.a_ss58(gen.FNDT), M - gen.DEPOSITO_EXISTENCIAL],
            [gen.a_ss58(gen.SALE), 150 * M], [gen.a_ss58(gen.TEAM), 150 * M], [gen.a_ss58(gen.LIQD), 50 * M],
            [gen.a_ss58(gen.REVIVE), gen.DEPOSITO_EXISTENCIAL],
        ], "devAccounts": None},
        "sudo": {"key": gen.a_ss58(gen.FNDT)},
        "session": {"keys": [[lugar, lugar, {"aura": lugar, "grandpa": lugar}]], "nonAuthorityKeys": []},
        "fees": {"initialProfiles": []},
    }


def transformar(**cambios):
    a = dict(mainnet=mainnet(), jueces=JUECES, sudo=SUDO, reserva=RESERVA, grifo=GRIFO,
             validadores=[(CUENTA, CUENTA, GRANDPA)])
    a.update(cambios)
    return gen.transformar(**a)


def saldos(genesis):
    return {gen.a_bytes(a): v for a, v in genesis["balances"]["balances"]}


class LaGenesisDeLaTestnet(unittest.TestCase):
    def test_conserva_el_ed_ya_financiado_desde_fndt_sin_cobrarlo_a_la_reserva(self):
        # L-19: el preset nuevo financia revive desde FNDT; el generador no vuelve a pagarlo.
        m = mainnet()
        try:
            g = transformar(mainnet=m)
        except gen.Rechazo as e:
            self.fail(f"el generador debe admitir el preset L-19 con revive prefinanciado: {e}")
        sal = saldos(g)
        self.assertEqual(sal[SUDO], M - gen.DEPOSITO_EXISTENCIAL)
        self.assertEqual(sal[RESERVA], 350 * M - gen.GRIFO_SALDO)
        self.assertEqual(sal[gen.REVIVE], gen.DEPOSITO_EXISTENCIAL)
        self.assertEqual(sum(sal.values()), gen.TOTAL)

    def test_conserva_el_pool_y_el_vault_y_pone_las_llaves_de_verdad(self):
        g = transformar()
        self.assertEqual(saldos(g), {
            gen.ECOSY: 400 * M, gen.GVTRY: 249 * M, SUDO: M - gen.DEPOSITO_EXISTENCIAL, GRIFO: gen.GRIFO_SALDO,
            RESERVA: 350 * M - gen.GRIFO_SALDO, gen.REVIVE: gen.DEPOSITO_EXISTENCIAL,
        })
        self.assertEqual(sum(saldos(g).values()), gen.TOTAL)
        self.assertEqual(gen.a_bytes(g["sudo"]["key"]), SUDO)
        c, _, k = g["session"]["keys"][0]
        self.assertEqual((gen.a_bytes(c), gen.a_bytes(k["aura"]), gen.a_bytes(k["grandpa"])),
                         (CUENTA, CUENTA, GRANDPA))
        self.assertEqual(g["fees"], {"initialProfiles": []}, "lo que no es una llave queda como en mainnet")

    def test_el_grifo_caliente_no_se_lleva_el_gobierno(self):
        fracciones, quorum = gen.reparto_del_voto(transformar())
        self.assertLess(fracciones[GRIFO], 0.01, "el grifo es una llave caliente: no puede votar por todos")
        self.assertLess(gen.GRIFO_SALDO, quorum, "solo, el grifo no alcanza el quórum")

    def test_un_grifo_mayor_que_la_reserva_se_rechaza(self):
        with self.assertRaisesRegex(gen.Rechazo, "no caben en la reserva"):
            transformar(grifo_saldo=350 * M)

    def test_no_toca_la_genesis_de_entrada(self):
        m = mainnet()
        antes = copy.deepcopy(m)
        transformar(mainnet=m)
        self.assertEqual(m, antes)


class LasLlavesDeDesarrolloNoEntran(unittest.TestCase):
    def test_ninguna_llave_conocida_en_ningun_sitio(self):
        casos = {
            "sudo": dict(sudo=ALICE),
            "reserva": dict(reserva=ALICE),
            "grifo": dict(grifo=ALICE),
            "cuenta": dict(validadores=[(ALICE, CUENTA, GRANDPA)]),
            "aura": dict(validadores=[(CUENTA, ALICE, GRANDPA)]),
            "grandpa": dict(validadores=[(CUENTA, CUENTA, BOB_ED)]),
        }
        for que, cambio in casos.items():
            # «es una»: la primera vara, en la entrada. La segunda («sobrevive una») tiene su propio test.
            with self.subTest(que), self.assertRaisesRegex(gen.Rechazo, "es una llave de desarrollo"):
                transformar(**cambio)

    def test_una_cuenta_de_pallet_no_puede_ser_sudo(self):
        with self.assertRaisesRegex(gen.Rechazo, "pallet"):
            transformar(sudo=gen.GVTRY)

    def test_las_constantes_de_la_fuente_real_incluyen_a_alice(self):
        # Control positivo sobre el fichero de verdad: si el regex dejara de casar, esto lo dice.
        with open(gen.FUENTE) as f:
            constantes = gen.constantes_de_desarrollo(f.read())
        self.assertIn(ALICE, constantes)
        self.assertGreaterEqual(len(constantes), 7)

    def test_la_lista_del_firmador_se_lee_linea_a_linea(self):
        salida = f"sr25519 //Alice 0x{ALICE.hex()}\ned25519 //Bob 0x{BOB_ED.hex()}\n"
        self.assertEqual(gen.llaves_del_firmador(salida), {ALICE, BOB_ED})

    def test_si_el_firmador_no_trae_las_constantes_el_instrumento_esta_roto(self):
        with patch.object(gen.subprocess, "run") as run:
            run.return_value.stdout = f"sr25519 //Alice 0x{ALICE.hex()}\n"   # le faltan las demás
            with self.assertRaisesRegex(gen.Rechazo, "instrumento roto"):
                gen.prohibidas_de("nodo", "firmador")


class LasLlavesDebilesNoEntran(unittest.TestCase):
    def test_baja_entropia_en_cualquier_sitio(self):
        casos = {
            "el punto identidad de sudo": dict(sudo=b"\0" * 32),
            "un placeholder nuevo": dict(reserva=b"SUDO" + b"\0" * 28),
            "bytes repetidos": dict(grifo=bytes([7]) * 32),
            "una aura fabricada": dict(validadores=[(CUENTA, bytes(range(8)) * 4, GRANDPA)]),
        }
        for que, cambio in casos.items():
            with self.subTest(que), self.assertRaisesRegex(gen.Rechazo, "bytes distintos: es un"):
                transformar(**cambio)

    def test_una_grandpa_debil_se_rechaza(self):
        # Fuera de la curva o no canónica, con aspecto de llave: sólo la ve is_strong_ed25519_key.
        debil = llave("no canónica")
        jueces = gen.Jueces(PROHIBIDAS, {debil}.__contains__, PEQUENOS.__contains__)
        with self.assertRaisesRegex(gen.Rechazo, "ed25519 débil"):
            transformar(validadores=[(CUENTA, CUENTA, debil)], jueces=jueces)

    def test_un_punto_de_orden_pequeno_no_entra_en_ningun_sitio(self):
        # Una cuenta también se verifica con MultiSignature::Ed25519: con una de orden pequeño, Root es de todos.
        casos = {
            "sudo": dict(sudo=ORDEN_8), "reserva": dict(reserva=ORDEN_8), "grifo": dict(grifo=ORDEN_8),
            "cuenta": dict(validadores=[(ORDEN_8, CUENTA, GRANDPA)]),
            "grandpa": dict(validadores=[(CUENTA, CUENTA, ORDEN_8)]),
        }
        for que, cambio in casos.items():
            with self.subTest(que), self.assertRaisesRegex(gen.Rechazo, "es un punto ed25519 de orden pequeño"):
                transformar(**cambio)

    def test_el_juez_de_debilidad_ed25519_solo_mira_las_grandpa(self):
        llamadas = []
        transformar(jueces=gen.Jueces(PROHIBIDAS, lambda b: llamadas.append(b) or False, PEQUENOS.__contains__))
        self.assertEqual(sorted(llamadas), sorted([GRANDPA, GRANDPA]), "una vez en la entrada y otra en el resultado")

    def test_el_juez_de_orden_pequeno_mira_todas_las_llaves(self):
        llamadas = set()
        transformar(jueces=gen.Jueces(PROHIBIDAS, DEBILES.__contains__, lambda b: llamadas.add(b) or False))
        self.assertTrue({SUDO, RESERVA, GRIFO, CUENTA, GRANDPA} <= llamadas)


class ElJuezDelFirmador(unittest.TestCase):
    def test_un_veredicto_incoherente_es_un_instrumento_roto(self):
        juez = gen._juez_del_firmador("firmador", "llave_de_orden_pequeno", "pequeno", "no")
        with patch.object(gen.subprocess, "run") as run:
            run.return_value.stdout, run.return_value.returncode = "no\n", 1   # dice «no» pero sale con 1
            with self.assertRaisesRegex(gen.Rechazo, "instrumento roto"):
                juez(SUDO)
            run.return_value.stdout, run.return_value.returncode = "", 101    # un pánico
            with self.assertRaisesRegex(gen.Rechazo, "instrumento roto"):
                juez(SUDO)
            run.return_value.stdout, run.return_value.returncode = "pequeno\n", 1
            self.assertTrue(juez(SUDO))


class LasLlavesNoSeRepiten(unittest.TestCase):
    def test_sudo_y_grifo_distintos(self):
        with self.assertRaisesRegex(gen.Rechazo, "repite"):
            transformar(grifo=SUDO)

    def test_dos_validadores_no_comparten_grandpa(self):
        otra = llave("otra")
        with self.assertRaisesRegex(gen.Rechazo, "repite"):
            transformar(validadores=[(CUENTA, CUENTA, GRANDPA), (otra, otra, GRANDPA)])

    def test_la_cuenta_de_un_validador_puede_ser_su_aura(self):
        transformar(validadores=[(CUENTA, CUENTA, GRANDPA)])

    def test_pero_no_la_aura_de_otro(self):
        otra = llave("otra")
        with self.assertRaisesRegex(gen.Rechazo, "repite"):
            transformar(validadores=[(CUENTA, CUENTA, GRANDPA), (otra, CUENTA, llave("g2"))])


class SiLaGenesisDeMainnetCambiaSeNiega(unittest.TestCase):
    def test_sin_revive_o_con_otro_saldo_se_niega_aunque_el_total_se_conserve(self):
        for saldo in (None, 0, gen.DEPOSITO_EXISTENCIAL - 1, gen.DEPOSITO_EXISTENCIAL + 1):
            with self.subTest(saldo=saldo):
                m = mainnet()
                entrada = m["balances"]["balances"]
                fndt = next(a for a in entrada if gen.a_bytes(a[0]) == gen.FNDT)
                revive = next(a for a in entrada if gen.a_bytes(a[0]) == gen.REVIVE)
                fndt[1] += revive[1] - (saldo or 0)
                if saldo is None:
                    entrada.remove(revive)
                else:
                    revive[1] = saldo
                self.assertEqual(sum(v for _, v in entrada), gen.TOTAL)
                with self.assertRaisesRegex(gen.Rechazo, "prefinanciar revive"):
                    transformar(mainnet=m)

    def test_revive_duplicado_no_se_fusiona_aunque_el_total_se_conserve(self):
        m = mainnet()
        entrada = m["balances"]["balances"]
        revive = next(a for a in entrada if gen.a_bytes(a[0]) == gen.REVIVE)
        revive[1] -= 1
        entrada.append([revive[0], 1])
        self.assertEqual(sum(v for _, v in entrada), gen.TOTAL)
        with self.assertRaisesRegex(gen.Rechazo, "mainnet repite una cuenta"):
            transformar(mainnet=m)

    def test_si_no_suma_mil_millones(self):
        m = mainnet()
        m["balances"]["balances"][3][1] += 1
        # La guarda de la entrada; la del resultado («el resultado no suma») es otra vara.
        with self.assertRaisesRegex(gen.Rechazo, "génesis de mainnet suma"):
            transformar(mainnet=m)

    def test_si_el_pool_no_tiene_sus_400m(self):
        m = mainnet()
        m["balances"]["balances"][0][1] -= M
        m["balances"]["balances"][3][1] += M
        with self.assertRaisesRegex(gen.Rechazo, "pool"):
            transformar(mainnet=m)

    def test_si_trae_una_cuenta_que_no_conoce(self):
        m = mainnet()
        m["balances"]["balances"][5][0] = gen.a_ss58(llave("desconocida"))
        with self.assertRaisesRegex(gen.Rechazo, "no conoce"):
            transformar(mainnet=m)


class LaSegundaVara(unittest.TestCase):
    def test_detecta_un_resultado_que_no_sume_mil_millones(self):
        m = mainnet()
        g = transformar(mainnet=m)
        g["balances"]["balances"][0][1] += 1
        with self.assertRaisesRegex(gen.Rechazo, "el resultado no suma"):
            gen.comprobar(g, m, JUECES)

    def test_detecta_un_placeholder_que_sobreviva(self):
        m = mainnet()
        g = transformar(mainnet=m)
        g["sudo"]["key"] = gen.a_ss58(gen.FNDT)
        with self.assertRaisesRegex(gen.Rechazo, "placeholder de mainnet"):
            gen.comprobar(g, m, JUECES)

    def test_detecta_una_llave_de_desarrollo_que_sobreviva(self):
        m = mainnet()
        g = transformar(mainnet=m)
        g["session"]["keys"][0][2]["grandpa"] = gen.a_ss58(BOB_ED)
        with self.assertRaisesRegex(gen.Rechazo, "sobrevive como una llave de desarrollo"):
            gen.comprobar(g, m, JUECES)

    def test_detecta_una_llave_de_baja_entropia_que_sobreviva(self):
        m = mainnet()
        g = transformar(mainnet=m)
        g["sudo"]["key"] = gen.a_ss58(b"\0" * 32)
        with self.assertRaisesRegex(gen.Rechazo, "sobrevive como un placeholder"):
            gen.comprobar(g, m, JUECES)

    def test_detecta_un_punto_de_orden_pequeno_que_sobreviva(self):
        m = mainnet()
        g = transformar(mainnet=m)
        g["sudo"]["key"] = gen.a_ss58(ORDEN_8)
        with self.assertRaisesRegex(gen.Rechazo, "sobrevive como un punto ed25519 de orden pequeño"):
            gen.comprobar(g, m, JUECES)


class ElChainSpec(unittest.TestCase):
    def test_va_como_config_completa_y_live(self):
        s = gen.chain_spec(transformar(), b"\0asm", "n", "i", "ogct", [])
        self.assertEqual(s["chainType"], "Live")
        self.assertIn("config", s["genesis"]["runtimeGenesis"])
        self.assertNotIn("patch", s["genesis"]["runtimeGenesis"])

    def test_un_bootnode_mal_escrito_se_rechaza(self):
        with self.assertRaisesRegex(gen.Rechazo, "bootnode"):
            gen.chain_spec(transformar(), b"", "n", "i", "p", ["rp1:30333"])

    def test_un_bootnode_bien_escrito_pasa(self):
        b = "/dns/testnet.example.org/tcp/30333/p2p/12D3KooWEyoppNCUx8Yx66oV9fJnriXwCcXwDDUA2kj6vnc6iDEp"
        self.assertEqual(gen.chain_spec(transformar(), b"", "n", "i", "p", [b])["bootNodes"], [b])


class ElProgramaPrincipal(unittest.TestCase):
    def ejecutar(self, sudo, *extra):
        argv = ["--nodo", "n", "--firmador", "f", "--wasm", os.devnull, "--sudo", sudo,
                "--reserva", "0x" + RESERVA.hex(), "--grifo", "0x" + GRIFO.hex(),
                "--validador", f"0x{CUENTA.hex()},0x{CUENTA.hex()},0x{GRANDPA.hex()}", *extra]
        out, err = io.StringIO(), io.StringIO()
        with patch.object(gen, "preset", return_value=mainnet()), \
                patch.object(gen, "jueces_de", return_value=JUECES), \
                redirect_stdout(out), redirect_stderr(err):
            rc = gen.main(argv)
        return rc, out.getvalue(), err.getvalue()

    def test_con_alice_de_sudo_sale_con_1_y_no_escribe_nada(self):
        rc, out, err = self.ejecutar("5GrwvaEF5zXb26Fz9rcQpDWS57CtERHpNehXCPcNoHGKutQY")
        self.assertEqual((rc, out), (1, ""))
        self.assertIn("desarrollo", err)

    def test_un_hex_mal_formado_es_un_rechazo_no_una_excepcion(self):
        rc, out, err = self.ejecutar("0xzz" + "0" * 62)
        self.assertEqual((rc, out), (1, ""))
        self.assertIn("hexadecimal", err)

    def test_sin_reparto_se_niega_porque_la_reserva_seria_el_dao(self):
        rc, out, err = self.ejecutar("0x" + SUDO.hex())
        self.assertEqual((rc, out), (1, ""))
        self.assertIn("el DAO de la testnet sería esa cuenta", err)

    def test_con_llaves_buenas_escribe_el_chain_spec_y_avisa_sin_bootnodes(self):
        rc, out, err = self.ejecutar("0x" + SUDO.hex(), "--permitir-mayoria")
        self.assertEqual(rc, 0)
        self.assertIn('"chainType": "Live"', out)
        self.assertIn("sin --bootnode", err)


class ElRepartoDelVoto(unittest.TestCase):
    """David, 13-nov: «Reparte parte del voto entre testers y hermanas»."""

    def hermanas(self, n):
        return [(f"hermana {i}", llave(f"hermana {i}"), 1 * M) for i in range(n)]

    def propuesta(self, n, **cambios):
        a = dict(grifo_saldo=10 * M, reparto=self.hermanas(n), al_tesoro=300 * M)
        a.update(cambios)
        return transformar(**a)

    def test_lo_de_las_hermanas_y_el_tesoro_sale_de_la_reserva(self):
        g = self.propuesta(15)
        sal = saldos(g)
        self.assertEqual(sal[RESERVA], 350 * M - 10 * M - 300 * M - 15 * M)
        self.assertEqual(sal[gen.GVTRY], 249 * M + 300 * M)
        self.assertTrue(all(sal[c] == 1 * M for _, c, _ in self.hermanas(15)))
        self.assertEqual(sum(sal.values()), gen.TOTAL)

    def test_lo_que_va_al_tesoro_no_vota(self):
        fracciones, quorum = gen.reparto_del_voto(self.propuesta(15))
        self.assertNotIn(gen.GVTRY, fracciones)
        self.assertEqual(quorum, 5_100_000 * gen.OGC, "51M pueden votar: sudo 1 + reserva 25 + grifo 10 + 15")

    def test_el_quorum_se_redondea_hacia_arriba_como_en_el_runtime(self):
        # configs.rs usa div_ceil(10). Lo que va a una hermana sale de la reserva y no cambia lo que puede
        # votar; lo que NO va al tesoro, sí: con un planck menos al tesoro pueden votar 51M y un planck, y el
        # quórum es 5,1M y un planck, no 5,1M.
        _, quorum = gen.reparto_del_voto(self.propuesta(15, al_tesoro=300 * M - 1))
        self.assertEqual(quorum, 5_100_000 * gen.OGC + 1)

    def test_con_15_hermanas_nadie_tiene_la_mayoria(self):
        gen.sin_mayoria(self.propuesta(15))

    def test_con_14_la_reserva_aun_manda_y_se_niega(self):
        with self.assertRaisesRegex(gen.Rechazo, "el DAO de la testnet sería esa cuenta"):
            gen.sin_mayoria(self.propuesta(14))

    def test_sin_reparto_la_reserva_tiene_casi_todo_y_se_niega(self):
        with self.assertRaisesRegex(gen.Rechazo, "el DAO de la testnet sería esa cuenta"):
            gen.sin_mayoria(transformar())

    def test_la_cuenta_de_una_hermana_pasa_por_los_jueces(self):
        casos = {"de desarrollo": (ALICE, "es una llave de desarrollo"),
                 "de orden pequeño": (ORDEN_8, "orden pequeño"),
                 "de baja entropía": (b"HERMANA" + b"\0" * 25, "bytes distintos")}
        for que, (cuenta, error) in casos.items():
            with self.subTest(que), self.assertRaisesRegex(gen.Rechazo, error):
                self.propuesta(0, reparto=[("Mala", cuenta, M)])

    def test_una_hermana_no_puede_repetir_otra_llave(self):
        with self.assertRaisesRegex(gen.Rechazo, "repite"):
            self.propuesta(0, reparto=[("Copia", SUDO, M)])
        with self.assertRaisesRegex(gen.Rechazo, "repite o deja vacío"):
            self.propuesta(0, reparto=[("Una", llave("a"), M), ("Una", llave("b"), M)])

    def test_un_reparto_que_no_cabe_en_la_reserva_se_rechaza(self):
        with self.assertRaisesRegex(gen.Rechazo, "no caben en la reserva"):
            self.propuesta(0, al_tesoro=340 * M)

    def test_el_fichero_del_repo_se_lee_y_sus_cuentas_son_validas(self):
        reparto, grifo, tesoro = gen.leer_reparto(os.path.join(os.path.dirname(gen.__file__), "reparto.json"))
        self.assertEqual((grifo, tesoro), (10 * M, 300 * M))
        self.assertIn("Charon", [n for n, _, _ in reparto])
        for nombre, cuenta, ogc in reparto:
            self.assertEqual(ogc, 1 * M, nombre)
            JUECES.juzgar(nombre, cuenta)

    def test_un_fichero_roto_es_un_rechazo(self):
        with self.assertRaisesRegex(gen.Rechazo, "no se puede leer"):
            gen.leer_reparto(os.devnull)


class LasDirecciones(unittest.TestCase):
    def test_ss58_de_alice_ida_y_vuelta(self):
        self.assertEqual(gen.a_ss58(ALICE), "5GrwvaEF5zXb26Fz9rcQpDWS57CtERHpNehXCPcNoHGKutQY")
        self.assertEqual(gen.a_bytes("5GrwvaEF5zXb26Fz9rcQpDWS57CtERHpNehXCPcNoHGKutQY"), ALICE)

    def test_una_suma_de_control_mala_se_rechaza(self):
        with self.assertRaisesRegex(gen.Rechazo, "SS58"):
            gen.a_bytes("5GrwvaEF5zXb26Fz9rcQpDWS57CtERHpNehXCPcNoHGKutQZ")


if __name__ == "__main__":
    unittest.main()
