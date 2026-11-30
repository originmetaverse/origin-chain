import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { pathToFileURL } from "node:url";

const [curvesPath, hashesPath] = process.argv.slice(2);
if (!hashesPath) {
  throw new Error("Uso: node comprobar-js.mjs <noble/curves ed25519.js> <noble/hashes blake3.js>");
}
const { ed25519 } = await import(pathToFileURL(curvesPath));
const { blake3 } = await import(pathToFileURL(hashesPath));
const vector = JSON.parse(await readFile(new URL("./entrar-v1.json", import.meta.url), "utf8"));
assert.equal(vector.profile, "origin-oit/entrar/v1");
const encode = (body) => Buffer.from(
  vector.profile + "\0" + JSON.stringify(Object.fromEntries(Object.entries(body).sort())),
);
const context = Buffer.from("origin/identity/v1");
for (const { body, state, jcs, message_hex, signature_hex } of vector.examples) {
  const message = encode(body);
  assert.equal(message.subarray(vector.profile.length + 1).toString("utf8"), jcs);
  assert.equal(message.toString("hex"), message_hex);
  const key = Buffer.from(body.signer, "hex");
  const signature = Buffer.from(signature_hex, "hex");
  assert(!ed25519.Point.fromHex(key).isSmallOrder());
  assert(ed25519.verify(signature, message, key, { zip215: false }));
  assert(!ed25519.verify(signature, encode({
    ...body, generation: body.generation + 1,
  }), key, { zip215: false }));
  assert.equal(Buffer.from(blake3(Buffer.from(state.birth_key, "hex"), { context })).toString("hex"), body.did);
  console.log("ok JCS, DID y firma independiente · " + state.kind);
}
