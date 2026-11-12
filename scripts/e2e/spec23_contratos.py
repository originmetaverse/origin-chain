#!/usr/bin/env python3
"""E2E de la spec 23 contra un nodo vivo: los contratos, sólo con código que aprueba la gobernanza.

    ORIGIN_ENSAYO=efimero ORIGIN_RPC=http://127.0.0.1:9955 python3 scripts/e2e/spec23_contratos.py antes  # spec 22
    ORIGIN_RPC=http://127.0.0.1:9944 python3 scripts/e2e/spec23_contratos.py comprobar    # spec 23

antes (SÓLO en un ensayo con la spec 22, nunca en la testnet de la casa): el agujero, en rojo.
  A1. //Alice sube el programa mínimo con su firma, y la cadena lo GUARDA.
  A2. //Alice lo retira (remove_code; es la dueña), para que la spec 23 parta de cero.
comprobar (spec 23):
  1. un firmado no sube código: upload_code → BadOrigin, e instantiate_with_code → BadOrigin;
  2. el bytecode EVM se rechaza por ser EVM: instantiate_with_code → CodeRejected;
  3. sin fondos en og/cntrs, Root no puede subir: Sudid con StorageDepositNotEnoughFunds;
  4. se fondea og/cntrs y Root sube: Sudid Ok, el código queda guardado bajo su keccak y el
     depósito sale de og/cntrs, no de //Alice;
  5. //Alice (mapeada) instancia el código aprobado (Instantiated) y llama al contrato;
  6. no hay más códigos que el aprobado, y la finalidad sigue.
Se detiene en el primer fallo, con código de salida 1. Firma con `firmar_como_wallet` (el canal de
un wallet) y lee el estado por RPC.
"""
import os, subprocess, sys, time

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from upgrade_en_vivo import TOOL, ALICE, rpc, best, finalizado, falla  # noqa: E402
from spec22_validadores import enviar, k, esperar_finalidad  # noqa: E402

# Los errores de revive (pallet 11) que mira este E2E, por su índice en pallet-revive 0.10.1.
CODE_REJECTED = "index: 11, error: [27, 0, 0, 0]"
SIN_FONDOS = "index: 11, error: [23, 0, 0, 0]"
CUENTA_CONTRATOS = ("modl" + "og/cntrs").encode().hex().ljust(64, "0")
DEPOSITO_FONDEO = 10 * 10**18  # 10 OGC: el programa mínimo deja unos 2,1 OGC de depósito


def codigo():
    """(keccak, bytes) del programa mínimo, tal como lo construye el firmador."""
    out = subprocess.run([TOOL, "codigo_minimo"], capture_output=True, text=True, check=True).stdout
    campos = dict(l.split(None, 1) for l in out.strip().splitlines())
    return campos["keccak"].strip()[2:], int(campos["bytes"])


def codigos_guardados():
    pre = k("Revive", "PristineCode")
    return rpc("state_getKeysPaged", [pre, 1000])["result"]


def libre(cuenta_hex):
    clave = k("System", "Account", blake2_128_concat(cuenta_hex))
    v = rpc("state_getStorage", [clave])["result"]
    if not v:
        return 0
    b = bytes.fromhex(v[2:])
    return int.from_bytes(b[16:32], "little")


def blake2_128_concat(cuenta_hex):
    import hashlib
    b = bytes.fromhex(cuenta_hex)
    return hashlib.blake2b(b, digest_size=16).hexdigest() + cuenta_hex


def fallo_con(evs, texto):
    return any("ExtrinsicFailed" in e and texto in e for e in evs)


def antes():
    # «antes» ESCRIBE en la red: sube código con la firma de //Alice. La spec 22 no basta para
    # distinguir un ensayo de la testnet de la casa, que también va en la 22 hasta el upgrade (lo
    # señalé a Temis el 12-nov y lo cierro aquí): hace falta pedirlo a propósito Y que la cadena
    # sea recién nacida.
    if os.environ.get("ORIGIN_ENSAYO") != "efimero":
        falla("«antes» escribe en la red: sólo con ORIGIN_ENSAYO=efimero, en un nodo --dev efímero")
    altura = best()
    if altura >= 1000:
        falla(f"«antes» sólo corre por debajo del bloque 1000, y esta va por #{altura}")
    v = rpc("state_getRuntimeVersion")["result"]["specVersion"]
    if v != 22:
        falla(f"«antes» es para la spec 22 y el nodo anuncia {v}")
    h, _ = codigo()
    print(f"A1 · spec 22: //Alice sube el programa mínimo (keccak {h[:16]}…) con su firma")
    n, evs = enviar("subir_codigo")
    if not any("ExtrinsicSuccess" in e for e in evs) or h not in [c[-64:] for c in codigos_guardados()]:
        falla("con la spec 22 la subida firmada debía GUARDAR el código\n" + "\n".join(evs))
    print(f"   ❗ guardado en #{n}: con la spec 22 cualquiera con firma sube código")
    n, evs = enviar(f"retirar_codigo:{h}")
    if codigos_guardados():
        falla("A2 · remove_code no dejó el registro vacío\n" + "\n".join(evs))
    print(f"A2 · retirado en #{n}: la spec 23 parte de 0 códigos")


def comprobar():
    v = rpc("state_getRuntimeVersion")["result"]["specVersion"]
    if v != 23:
        falla(f"«comprobar» es para la spec 23 y el nodo anuncia {v}")
    h, tam = codigo()
    print(f"spec 23 · programa mínimo de {tam} bytes, keccak {h[:16]}…")
    if codigos_guardados():
        falla(f"se esperaban 0 códigos guardados y hay {len(codigos_guardados())}")

    n, evs = enviar("mapear")
    if not (any("ExtrinsicSuccess" in e for e in evs) or fallo_con(evs, "error: [")):
        falla("map_account no se incluyó\n" + "\n".join(evs))
    print(f"0 · //Alice mapeada (#{n})")

    n, evs = enviar("subir_codigo")
    if not fallo_con(evs, "BadOrigin"):
        falla("1 · upload_code firmado debía dar BadOrigin\n" + "\n".join(evs))
    n2, evs = enviar("instanciar_con_codigo")
    if not fallo_con(evs, "BadOrigin"):
        falla("1 · instantiate_with_code firmado debía dar BadOrigin\n" + "\n".join(evs))
    print(f"1 · un firmado no sube: upload_code y instantiate_with_code → BadOrigin (#{n}, #{n2})")

    n, evs = enviar("subir_evm")
    if not fallo_con(evs, CODE_REJECTED):
        falla("2 · el bytecode EVM debía dar CodeRejected\n" + "\n".join(evs))
    print(f"2 · bytecode EVM → CodeRejected (#{n})")

    if libre(CUENTA_CONTRATOS) == 0:
        n, evs = enviar("subir_codigo_sudo")
        if not any("Sudid" in e and SIN_FONDOS in e for e in evs):
            falla("3 · sin fondos en og/cntrs, Root debía chocar con StorageDepositNotEnoughFunds\n" + "\n".join(evs))
        print(f"3 · og/cntrs sin fondos: Root no sube (StorageDepositNotEnoughFunds, #{n})")
        n, evs = enviar(f"transferir:{CUENTA_CONTRATOS}:{DEPOSITO_FONDEO}")
        if not any("ExtrinsicSuccess" in e for e in evs):
            falla("no se pudo fondear og/cntrs\n" + "\n".join(evs))
        print(f"   og/cntrs fondeada con 10 OGC (#{n})")
    else:
        print("3 · og/cntrs ya tenía fondos: el caso sin fondos lo cubre el test del runtime")

    antes_cuenta, antes_alice = libre(CUENTA_CONTRATOS), libre(ALICE_HEX)
    n, evs = enviar("subir_codigo_sudo")
    if not any("Sudid" in e and "Ok(())" in e for e in evs):
        falla("4 · sudo(upload_code) debía entrar\n" + "\n".join(evs))
    guardados = [c[-64:] for c in codigos_guardados()]
    if guardados != [h]:
        falla(f"4 · se esperaba sólo el código {h[:16]}…, y hay {guardados}")
    pago = antes_cuenta - libre(CUENTA_CONTRATOS)
    tasa = antes_alice - libre(ALICE_HEX)
    if pago <= 0:
        falla("4 · el depósito no salió de og/cntrs")
    print(f"4 · Root sube (#{n}): guardado bajo su keccak; og/cntrs paga {pago / 1e18:.4f} OGC "
          f"y //Alice sólo la comisión del sudo ({tasa / 1e18:.6f} OGC)")

    n, evs = enviar(f"instanciar:{h}")
    inst = [e for e in evs if "Instantiated" in e]
    if not inst:
        falla("5 · //Alice debía instanciar el código aprobado\n" + "\n".join(evs))
    contrato = inst[0].split("contract:")[1].strip(" })").split()[0].strip(",}")
    n2, evs = enviar(f"llamar:{contrato[2:]}")
    if not any("ExtrinsicSuccess" in e for e in evs):
        falla("5 · la llamada al contrato debía entrar\n" + "\n".join(evs))
    print(f"5 · //Alice instancia {contrato} (#{n}) y lo llama (#{n2})")

    if [c[-64:] for c in codigos_guardados()] != [h]:
        falla("6 · instanciar no puede añadir códigos")
    f = esperar_finalidad(n2)
    print(f"6 · sigue habiendo un solo código y la finalidad va en #{f}")
    print("✅ spec 23: contratos sólo con código aprobado, medido por el canal de un wallet")


ALICE_HEX = "d43593c715fdd31c61141abd04a99fd6822c8558854ccde39a5684e7a56da27d"

if __name__ == "__main__":
    modo = sys.argv[1] if len(sys.argv) > 1 else ""
    if modo == "antes":
        antes()
    elif modo == "comprobar":
        comprobar()
    else:
        falla("uso: spec23_contratos.py antes | comprobar")
