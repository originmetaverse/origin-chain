import assert from "node:assert/strict";
import { createHash, createPrivateKey, createPublicKey, sign } from "node:crypto";
import { readFile } from "node:fs/promises";
import { pathToFileURL } from "node:url";

const [curvesPath, hashesPath, mode] = process.argv.slice(2);
assert(hashesPath, "Uso: node comprobar.mjs <ed25519.js> <blake3.js> [--generar]");
const { ed25519 } = await import(pathToFileURL(curvesPath));
const { blake3 } = await import(pathToFileURL(hashesPath));

const domain = "origin-oit/avatar-autoria/v1";
const audience = "https://identidad.example.invalid";
const context = Buffer.from("origin/identity/v1");
const issued = 1_796_040_000;
const sha256 = (bytes) => createHash("sha256").update(bytes).digest("hex");
const hex = (bytes) => Buffer.from(bytes).toString("hex");
const avatarHash = (bytes) => hex(blake3(bytes));

function canonical(value) {
  if (Array.isArray(value)) return "[" + value.map(canonical).join(",") + "]";
  if (value !== null && typeof value === "object") {
    return "{" + Object.keys(value).sort().map((key) =>
      JSON.stringify(key) + ":" + canonical(value[key]),
    ).join(",") + "}";
  }
  return JSON.stringify(value);
}

const message = (body, label = domain) => Buffer.from(label + "\0" + canonical(body));
const reportBytes = await readFile(new URL("./informe-galatea.jcs", import.meta.url));
const decode = new TextDecoder("utf-8", { fatal: true });
const report = JSON.parse(decode.decode(reportBytes));
assert.deepEqual(Buffer.from(canonical(report)), reportBytes);
assert.equal(report.formato, 1);
assert.equal(report.cuerpo.format, 5);
assert(reportBytes.length <= 4096);

// Semilla pública de RFC 8032 §7.1, TEST 1. Sólo para este vector.
const seed = "9d61b19deffd5a60ba844af492ec2cc44449c5697b326919703bac031cae7f60";
const key = createPrivateKey({
  key: Buffer.from("302e020100300506032b657004220420" + seed, "hex"),
  format: "der",
  type: "pkcs8",
});
const publicKey = createPublicKey(key).export({ format: "der", type: "spki" }).subarray(-32);
const did = hex(blake3(publicKey, { context }));
const proof = (body, label) => hex(sign(null, message(body, label), key));

const body = {
  v: 1, aud: audience, nonce: sha256("fixture avatar-autoria/v1"),
  iat: issued, exp: issued + 300, did, signer: hex(publicKey), generation: 7,
  avatar_hash: avatarHash(reportBytes), format: report.formato,
};
const regenerated = {
  profile: domain,
  fixture: "sintético y público",
  galatea_commit: "289e590d",
  report_sha256: sha256(reportBytes),
  report_length: reportBytes.length,
  body,
  jcs: canonical(body),
  message_hex: hex(message(body)),
  signature_hex: proof(body),
};

if (mode === "--generar") {
  console.log(JSON.stringify(regenerated, null, 2));
} else {
  const frozen = JSON.parse(await readFile(new URL("./avatar-autoria-v1.json", import.meta.url), "utf8"));
  assert.deepEqual(frozen, regenerated);
  assert.equal(ed25519.Point.fromHex(publicKey).isSmallOrder(), false);
  assert.equal(ed25519.verify(
    Buffer.from(frozen.signature_hex, "hex"), message(frozen.body), publicKey, { zip215: false },
  ), true);

  const defaults = {
    payload: frozen.body, signature: frozen.signature_hex, bytes: reportBytes,
    origin: audience, now: issued, state: { did, signer: body.signer, generation: 7 },
    challenge: message(body), consumed: false,
  };
  // Modelo de decisión para los datos acotados del corpus. El portal resolverá
  // el reto, el origen real y el estado vigente bajo su propia transacción.
  function validate({ payload, signature, bytes, origin, now, state, challenge, consumed }) {
    if (payload.aud !== audience || payload.aud !== origin) return "origen";
    if (!(payload.iat <= now && now < payload.exp &&
        0 < payload.exp - payload.iat && payload.exp - payload.iat <= 300)) return "vigencia";
    const signed = message(payload);
    if (payload.signer !== hex(publicKey) || !ed25519.verify(
      Buffer.from(signature, "hex"), signed, publicKey, { zip215: false },
    )) return "firma";
    if (!state || state.did !== payload.did || state.signer !== payload.signer ||
        state.generation !== payload.generation) return "estado";
    if (!challenge?.equals(signed) || consumed) return "reto";
    if (bytes.length > 4096) return "informe";
    let manifest;
    try { manifest = JSON.parse(decode.decode(bytes)); }
    catch { return "informe"; }
    if (!Buffer.from(canonical(manifest)).equals(bytes)) return "informe";
    if (manifest?.formato !== 1 || payload.format !== manifest.formato) return "formato";
    if (payload.avatar_hash !== avatarHash(bytes)) return "huella";
    return "autoría";
  }

  const changedReport = Buffer.from(canonical({
    ...report, cuerpo: { ...report.cuerpo, gender: 0.75 },
  }));
  const wrongFormat = { ...body, format: report.cuerpo.format };
  const cases = [
    ["informe original", {}, "autoría"],
    ["último segundo válido", { now: body.exp - 1 }, "autoría"],
    ["huella firmada cambiada", { payload: { ...body, avatar_hash: avatarHash(changedReport) } }, "firma"],
    ["dominio de entrada", { signature: proof(body, "origin-oit/entrar/v1") }, "firma"],
    ["cuerpo modificado", { bytes: changedReport }, "huella"],
    ["informe reserializado", { bytes: Buffer.from(JSON.stringify(report, null, 2)) }, "informe"],
    ["versión del cuerpo en el formato del informe", {
      payload: wrongFormat, signature: proof(wrongFormat), challenge: message(wrongFormat),
    }, "formato"],
    ["origen distinto", { origin: "https://otra.example.invalid" }, "origen"],
    ["reto caducado", { now: body.exp }, "vigencia"],
    ["reto ya consumido", { consumed: true }, "reto"],
    ["reto ausente", { challenge: null }, "reto"],
    ["estado no disponible", { state: null }, "estado"],
    ["generación rotada", { state: { ...defaults.state, generation: 8 } }, "estado"],
  ];
  for (const [name, changes, expected] of cases) {
    assert.equal(validate({ ...defaults, ...changes }), expected, name);
    console.log("ok " + name + " · " + expected);
  }
}
