"""Vectores públicos de prueba y modelo local de entrar/v1."""

import argparse
from concurrent.futures import ThreadPoolExecutor
from contextlib import closing
from decimal import Decimal
from hashlib import sha256
import json
from pathlib import Path
import re
import sqlite3
import subprocess
from tempfile import TemporaryDirectory
from threading import Barrier

DOMAIN = b"origin-oit/entrar/v1"
AUDIENCE = "https://identidad.example.invalid"
OTHER_AUDIENCE = "https://otra.example.invalid"
ORIGINS = {AUDIENCE, OTHER_AUDIENCE}
FIELDS = {"aud", "did", "exp", "generation", "iat", "nonce", "signer", "v"}
HEX32 = re.compile(r"[a-f0-9]{64}")
HEX64 = re.compile(r"[a-f0-9]{128}")
MAX_UINT = 2**53 - 1
IAT = 1_796_040_000
VECTOR = Path(__file__).with_name("entrar-v1.json")

# RFC 8032 §7.1 y semillas deliberadamente públicas para las dos llaves AGI.
# Se usan exclusivamente para generar las firmas reproducibles de esta prueba.
PERSON_BIRTH = "9d61b19deffd5a60ba844af492ec2cc44449c5697b326919703bac031cae7f60"
PERSON_DEVICE = "4ccd089b28ff96da9db6c346ec114e0f5b8a319f35aba624da8cf6ed4fb8a6fb"
AGI_BIRTH = "11" * 32
AGI_CURRENT = "22" * 32
PERSON_DID = "1cdfbc84f67894a257f295e38d1bfcee4e5f115a3aff96f6e671a20d8b52635e"
AGI_DID = "ea484da28858c031dd846d75f443efa429c142466e68df478ec0761dcb1bc544"


def openssl(*args, data=None, check=True):
    return subprocess.run(
        ["openssl", *args], input=data, capture_output=True, check=check,
    )


def private_der(seed):
    return bytes.fromhex("302e020100300506032b657004220420" + seed)


def public_key(seed):
    return openssl(
        "pkey", "-inform", "DER", "-pubout", "-outform", "DER",
        data=private_der(seed),
    ).stdout[-32:].hex()


def sign(seed, message):
    with TemporaryDirectory() as temp:
        key, payload = (Path(temp) / file for file in ("key.der", "message"))
        key.write_bytes(private_der(seed))
        payload.write_bytes(message)
        return openssl(
            "pkeyutl", "-sign", "-rawin", "-keyform", "DER",
            "-inkey", str(key), "-in", str(payload),
        ).stdout.hex()


def verify_known_key(signer, message, signature):
    # Este modelo sólo verifica las llaves públicas fuertes de los fixtures.
    # El servicio real también debe aplicar el predicado de llave fuerte R2.
    if signer not in KNOWN_KEYS or not HEX64.fullmatch(signature):
        return False
    with TemporaryDirectory() as temp:
        key, payload, proof = (Path(temp) / file for file in ("key.der", "message", "sig"))
        key.write_bytes(bytes.fromhex("302a300506032b6570032100" + signer))
        payload.write_bytes(message)
        proof.write_bytes(bytes.fromhex(signature))
        return openssl(
            "pkeyutl", "-verify", "-rawin", "-pubin", "-keyform", "DER",
            "-inkey", str(key), "-in", str(payload), "-sigfile", str(proof),
            check=False,
        ).returncode == 0


def reject_constant(name):
    raise ValueError(f"constante JSON inválida: {name}")


def unique_object(pairs):
    result = {}
    for key, value in pairs:
        if key in result:
            raise ValueError(f"campo repetido: {key}")
        result[key] = value
    return result


def decode(raw):
    body = json.loads(
        raw.decode("utf-8", errors="strict"),
        object_pairs_hook=unique_object,
        parse_float=Decimal,
        parse_constant=reject_constant,
    )
    if not isinstance(body, dict) or body.keys() != FIELDS:
        raise ValueError("campos de entrar/v1")
    for key in ("v", "iat", "exp", "generation"):
        value = body[key]
        if type(value) not in (int, Decimal) or not 0 <= value <= MAX_UINT or value != int(value):
            raise ValueError(f"entero fuera del perfil: {key}")
        body[key] = int(value)
    if body["v"] != 1 or not isinstance(body["aud"], str):
        raise ValueError("versión u origen inválido")
    for key in ("did", "nonce", "signer"):
        if not isinstance(body[key], str) or not HEX32.fullmatch(body[key]):
            raise ValueError(f"valor de 32 bytes inválido: {key}")
    body["aud"].encode("utf-8", errors="strict")
    return body


def jcs(body):
    # Tras validar el origen contra la lista de prueba, todos los valores
    # son ASCII o enteros seguros y todas las claves son ASCII.
    return json.dumps(body, sort_keys=True, separators=(",", ":")).encode("ascii")


def to_sign(body):
    return DOMAIN + b"\x00" + jcs(body)


def example(kind, birth, authority, signer, did):
    current = public_key(authority)
    public = public_key(signer)
    state = {
        "kind": kind,
        "birth_key": public_key(birth),
        "did": did,
        "generation": 7 if kind == "persona" else 3,
        "authority": current,
        "devices": [public] if kind == "persona" else [],
    }
    body = {
        "v": 1, "aud": AUDIENCE, "iat": IAT, "exp": IAT + 300, "did": did,
        "nonce": sha256(b"fixture entrar/v1 " + kind.encode()).hexdigest(),
        "signer": public, "generation": state["generation"],
    }
    payload = to_sign(body)
    return {
        "state": state, "body": body, "jcs": jcs(body).decode(),
        "message_hex": payload.hex(), "signature_hex": sign(signer, payload),
    }


def generate():
    return {
        "profile": DOMAIN.decode(),
        "fixtures": "sintéticos y públicos",
        "examples": [
            example("persona", PERSON_BIRTH, PERSON_BIRTH, PERSON_DEVICE, PERSON_DID),
            example("agi", AGI_BIRTH, AGI_CURRENT, AGI_CURRENT, AGI_DID),
        ],
    }


def connect(path):
    return sqlite3.connect(path, timeout=5)


def setup(path, fixture, issued=None):
    body, state = fixture["body"], fixture["state"]
    with closing(connect(path)) as db, db:
        db.executescript("""
            CREATE TABLE challenges (nonce TEXT PRIMARY KEY, body BLOB, consumed INTEGER);
            CREATE TABLE sessions (nonce TEXT PRIMARY KEY);
            CREATE TABLE identities (did TEXT PRIMARY KEY, kind TEXT, generation INTEGER,
                                     authority TEXT, available INTEGER);
            CREATE TABLE devices (did TEXT, signer TEXT, generation INTEGER, active INTEGER);
        """)
        db.execute("INSERT INTO challenges VALUES (?, ?, 0)", (body["nonce"], issued or to_sign(body)))
        db.execute("INSERT INTO identities VALUES (?, ?, ?, ?, 1)", (
            state["did"], state["kind"], state["generation"], state["authority"],
        ))
        db.executemany("INSERT INTO devices VALUES (?, ?, ?, 1)", (
            (state["did"], device, state["generation"]) for device in state["devices"]
        ))


def redeem(path, raw, signature, now, origin=AUDIENCE):
    try:
        body = decode(raw)
    except (ValueError, ArithmeticError):
        return "json"
    if body["aud"] not in ORIGINS or body["aud"] != origin:
        return "origen"
    message = to_sign(body)
    if not verify_known_key(body["signer"], message, signature):
        return "firma"
    with closing(connect(path)) as db, db:
        db.execute("BEGIN IMMEDIATE")
        if not body["iat"] <= now < body["exp"] or not 0 < body["exp"] - body["iat"] <= 300:
            return "vigencia"
        challenge = db.execute(
            "SELECT body, consumed FROM challenges WHERE nonce = ?", (body["nonce"],),
        ).fetchone()
        if challenge is None or challenge[0] != message:
            return "reto"
        if challenge[1]:
            return "usado"
        state = db.execute(
            "SELECT kind, generation, authority, available FROM identities WHERE did = ?",
            (body["did"],),
        ).fetchone()
        if state is None or not state[3]:
            return "estado"
        kind, generation, authority, _ = state
        if generation != body["generation"]:
            return "generación"
        if body["signer"] != authority:
            device = kind == "persona" and db.execute(
                "SELECT 1 FROM devices WHERE did = ? AND signer = ? AND generation = ? AND active = 1",
                (body["did"], body["signer"], generation),
            ).fetchone()
            if not device:
                return "firmante"
        db.execute("UPDATE challenges SET consumed = 1 WHERE nonce = ?", (body["nonce"],))
        db.execute("INSERT INTO sessions VALUES (?)", (body["nonce"],))
    return "sesión"


def effects(path):
    with closing(connect(path)) as db:
        return (
            db.execute("SELECT count(*) FROM sessions").fetchone()[0],
            db.execute("SELECT count(*) FROM challenges WHERE consumed = 1").fetchone()[0],
        )


def change(path, sql, args=()):
    with closing(connect(path)) as db, db:
        db.execute(sql, args)


def check_case(temp, name, fixture, expected, *, raw=None, signature=None, now=IAT,
               origin=AUDIENCE, sql=None, args=(), issued=None):
    path = Path(temp) / (name + ".db")
    setup(path, fixture, issued)
    if sql:
        change(path, sql, args)
    actual = redeem(
        path, jcs(fixture["body"]) if raw is None else raw,
        signature or fixture["signature_hex"], now, origin,
    )
    assert actual == expected, (name, actual, expected)
    assert effects(path) == ((1, 1) if expected == "sesión" else (0, 0)), name
    print(f"ok {name}: {actual}")


def verify(vector):
    person, agi = vector["examples"]
    for fixture in (person, agi):
        assert jcs(fixture["body"]).decode() == fixture["jcs"]
        assert to_sign(fixture["body"]).hex() == fixture["message_hex"]
    body = person["body"]
    signature = person["signature_hex"]
    with TemporaryDirectory() as temp:
        check_case(temp, "persona-dispositivo-al-emitir", person, "sesión")
        check_case(temp, "agi-llave-actual-antes-de-expirar", agi, "sesión", now=IAT + 299)
        transport = json.dumps(dict(reversed(list(body.items()))), indent=2).encode()
        check_case(temp, "transporte-reordenado", person, "sesión", raw=transport)
        check_case(temp, "campo-generacion-cambiado", person, "firma",
                   raw=jcs({**body, "generation": 8}))
        check_case(temp, "sin-separador-de-dominio", person, "firma",
                   signature=sign(PERSON_DEVICE, DOMAIN + jcs(body)))

        duplicate = b'{"v":1,' + jcs(body)[1:]
        for name, raw in (
            ("clave-duplicada", duplicate),
            ("campo-desconocido", jcs({**body, "extra": 1})),
            ("unicode-invalido", jcs({**body, "aud": "\ud800"})),
            ("hex-mayusculo", jcs({**body, "nonce": body["nonce"].upper()})),
            ("entero-inseguro", jcs({**body, "generation": MAX_UINT + 1})),
            ("booleano-como-entero", jcs({**body, "v": True})),
        ):
            check_case(temp, name, person, "json", raw=raw)
        check_case(temp, "origen-distinto-aprobado", person, "origen", origin=OTHER_AUDIENCE)
        origin_with_path = {**body, "aud": AUDIENCE + "/entrar"}
        check_case(temp, "origen-con-ruta", person, "origen", raw=jcs(origin_with_path),
                   signature=sign(PERSON_DEVICE, to_sign(origin_with_path)),
                   origin=origin_with_path["aud"], issued=to_sign(origin_with_path))
        check_case(temp, "antes-de-iat", person, "vigencia", now=IAT - 1)
        check_case(temp, "exactamente-exp", person, "vigencia", now=IAT + 300)
        long_body = {**body, "exp": IAT + 301}
        check_case(temp, "ventana-301", person, "vigencia", raw=jcs(long_body),
                   signature=sign(PERSON_DEVICE, to_sign(long_body)), issued=to_sign(long_body))
        check_case(temp, "reto-no-emitido", person, "reto", sql="DELETE FROM challenges")
        check_case(temp, "cuerpo-distinto-al-emitido", person, "reto",
                   issued=to_sign({**body, "generation": 8}))
        check_case(temp, "estado-no-disponible", person, "estado",
                   sql="UPDATE identities SET available = 0")
        check_case(temp, "dispositivo-revocado", person, "firmante",
                   sql="UPDATE devices SET active = 0")
        check_case(temp, "agi-generacion-obsoleta", agi, "generación",
                   sql="UPDATE identities SET generation = generation + 1")
        check_case(temp, "agi-llave-ya-no-vigente", agi, "firmante",
                   sql="UPDATE identities SET authority = ?", args=(person["state"]["authority"],))
        agi_with_device = {
            **agi, "state": {
                **agi["state"], "authority": person["state"]["authority"],
                "devices": [agi["body"]["signer"]],
            },
        }
        check_case(temp, "agi-sin-delegacion-a-equipo", agi_with_device, "firmante")

        path = Path(temp) / "race.db"
        setup(path, person)
        barrier = Barrier(2, timeout=5)

        def raced_redeem():
            barrier.wait()
            return redeem(path, jcs(body), signature, IAT)

        with ThreadPoolExecutor(max_workers=2) as pool:
            actual = sorted(pool.map(lambda _: raced_redeem(), range(2)))
        assert actual == ["sesión", "usado"], ("simultáneos-reto-único", actual)
        assert effects(path) == (1, 1)
        assert redeem(path, jcs(body), signature, IAT) == "usado"
        assert effects(path) == (1, 1)
        print("ok simultáneos-reto-único y reintento: una sesión y un consumo")

        path = Path(temp) / "rollback.db"
        setup(path, person)
        change(path, """
            CREATE TRIGGER session_error BEFORE INSERT ON sessions
            BEGIN SELECT RAISE(ABORT, 'fallo simulado'); END
        """)
        try:
            redeem(path, jcs(body), signature, IAT)
        except sqlite3.IntegrityError as error:
            assert str(error) == "fallo simulado"
        else:
            raise AssertionError("se esperaba fallo al crear sesión")
        assert effects(path) == (0, 0)
        change(path, "DROP TRIGGER session_error")
        assert redeem(path, jcs(body), signature, IAT) == "sesión"
        assert effects(path) == (1, 1)
        print("ok fallo-al-crear-sesión: rollback y reintento")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--generar", action="store_true", help="emite el vector reproducible")
    args = parser.parse_args()
    regenerated = generate()
    KNOWN_KEYS = {
        key for row in regenerated["examples"]
        for key in [row["state"]["birth_key"], row["state"]["authority"], *row["state"]["devices"]]
    }
    if args.generar:
        print(json.dumps(regenerated, ensure_ascii=False, indent=2))
    else:
        frozen = json.loads(VECTOR.read_text(encoding="utf-8"))
        assert frozen == regenerated, "el vector publicado difiere de la reproducción"
        verify(frozen)
