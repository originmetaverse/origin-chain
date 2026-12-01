// Prueba de la puerta real del WASM desde Node, sin navegador ni dependencias.
//
//   node crates/origin-oit/js/tests/node.mjs <origin_oit.wasm> [<paquete instalado>]
//
// Con el segundo argumento prueba el paquete tal como lo recibe un consumidor: su
// index.js, su provenance.json y su WASM, que debe ser el mismo del primer argumento.
//
// Qué defiende, que la suite nativa no puede ver (cabi.rs sólo existe en wasm32):
//   1. el módulo no importa nada del host y exporta exactamente la C ABI;
//   2. el binario no lleva rutas de la máquina que lo compiló;
//   3. el corpus histórico sale igual por index.js que por el núcleo nativo;
//   4. los códigos de error de la ABI, llamada sin la envoltura;
//   5. la entropía a cero o ausente no produce palabras;
//   6. después de cada llamada no queda ni la frase ni la entropía en la memoria lineal.
//
// Con OIT_MUTANTE=1 no exige la huella de provenance.json: sirve para comprobar que una
// puerta alterada a propósito hace fallar esta prueba (los contrafactuales del LEEME).
import assert from "node:assert/strict";
import { createHash, createPublicKey, verify } from "node:crypto";
import { readFile } from "node:fs/promises";
import { resolve } from "node:path";
import { pathToFileURL } from "node:url";

const [wasmPath, instalado] = process.argv.slice(2);
assert(wasmPath, "Uso: node node.mjs <origin_oit.wasm> [<paquete instalado>]");

const paquete = instalado ? pathToFileURL(`${resolve(instalado)}/`) : new URL("../", import.meta.url);
const { loadOit, OitError } = await import(new URL("index.js", paquete));
const provenance = JSON.parse(await readFile(new URL("provenance.json", paquete), "utf8"));
const corpusBytes = await readFile(new URL("../../../../docs/vectores/oit-v1/candidatos.json", import.meta.url));
const wasm = await readFile(wasmPath);
const sha256 = (bytes) => createHash("sha256").update(bytes).digest("hex");
const hex = (bytes) => Buffer.from(bytes).toString("hex");
const mutante = process.env.OIT_MUTANTE === "1";

assert.equal(sha256(corpusBytes), provenance.corpus_sha256, "el corpus no es el de provenance.json");
if (mutante) {
  console.log("OIT_MUTANTE=1: no se exige la huella del WASM");
} else {
  assert.equal(wasm.length, provenance.wasm_bytes, "tamaño del WASM");
  assert.equal(sha256(wasm), provenance.wasm_sha256, "huella del WASM");
}
if (instalado) {
  assert(wasm.equals(await readFile(new URL("origin_oit.wasm", paquete))), "el WASM instalado no es el del primer argumento");
}
const corpus = JSON.parse(corpusBytes);

// 1. Ni un import, y la C ABI exacta.
const modulo = await WebAssembly.compile(wasm);
assert.deepEqual(WebAssembly.Module.imports(modulo), [], "el módulo importa del host");
assert.deepEqual(
  WebAssembly.Module.exports(modulo).map((e) => `${e.kind}:${e.name}`).sort(),
  [
    "function:oit_clear", "function:oit_generate", "function:oit_inspect", "function:oit_prepare", "function:oit_sign_avatar",
    "global:__data_end", "global:__heap_base", "memory:memory",
  ],
  "la lista de exports cambió",
);

// 2. Ninguna ruta de la máquina que compiló.
const rutas = wasm.toString("latin1").match(/\/(?:Users|home|Volumes|private|root|tmp)\/[\x21-\x7e]{3,}/g) ?? [];
assert.deepEqual(rutas, [], "el binario lleva rutas de la máquina que lo compiló");

// La envoltura no enseña su instancia: se captura al cargar, sólo para mirar la memoria.
let memoria;
const instanciar = WebAssembly.instantiate;
WebAssembly.instantiate = async (...args) => {
  const resultado = await instanciar(...args);
  memoria = resultado.instance.exports.memory;
  return resultado;
};
const oit = await loadOit({ wasm });
WebAssembly.instantiate = instanciar;
assert(memoria instanceof WebAssembly.Memory);
const queda = (aguja) => Buffer.from(memoria.buffer).includes(Buffer.from(aguja));
const agujasDe = (frase) => {
  const palabras = frase.trim().split(/\s+/u);
  // El texto tal como entró y dos tramos de palabras ya normalizadas.
  return [frase.slice(0, 40), palabras.slice(0, 4).join(" "), palabras.slice(-4).join(" ")];
};

// 3. El corpus histórico por el canal del consumidor.
const canonico = oit.inspectMnemonic(corpus.cases[0].mnemonic_public_test_only);
for (const caso of corpus.cases) {
  const frase = caso.mnemonic_public_test_only;
  const valor = corpus.value_cases.find((v) => !v.derivation && v.mnemonic_public_test_only === frase.trim());
  assert(valor, caso.id);
  const publico = oit.inspectMnemonic(frase);
  assert.equal(publico.portalAddress, caso.expected_portal_address, `${caso.id}: portal`);
  assert.equal(publico.portalAddress, `0x${caso.expected_public_key_hex}`, `${caso.id}: llave`);
  assert.equal(hex(publico.valueAccount), valor.expected_public_key_hex, `${caso.id}: valor`);
  assert.equal(publico.birthDid.length, 32, `${caso.id}: DID`);
  assert.notEqual(hex(publico.birthDid), hex(publico.valueAccount), caso.id);
  for (const aguja of agujasDe(frase)) assert(!queda(aguja), `${caso.id}: la frase queda en la memoria`);
}
let aceptadas = 0, rechazadas = 0;
for (const caso of corpus.import_cases) {
  const frase = caso.mnemonic_public_test_only;
  if (caso.expected_valid) {
    assert.deepEqual(oit.inspectMnemonic(frase), canonico, caso.id);
    aceptadas += 1;
  } else {
    assert.throws(() => oit.inspectMnemonic(frase),
      (error) => error instanceof OitError && error.code === "invalid_mnemonic", caso.id);
    rechazadas += 1;
  }
  if (frase.trim().split(/\s+/u).length >= 12) {
    for (const aguja of agujasDe(frase)) assert(!queda(aguja), `${caso.id}: la frase queda en la memoria`);
  }
}
assert(aceptadas > 0 && rechazadas > 0, "el corpus de importación no ejercita los dos lados");
assert.throws(() => oit.inspectMnemonic(42), TypeError);
assert.throws(() => oit.inspectMnemonic(""), (error) => error instanceof OitError && error.code === "invalid_mnemonic");

// 4. La ABI sin la envoltura, en una instancia aparte.
const { instance } = await instanciar(wasm, {});
const abi = instance.exports;
const escribir = (bytes) => {
  const puntero = abi.oit_prepare(bytes.length);
  assert.notEqual(puntero, 0, "oit_prepare devolvió nulo");
  new Uint8Array(abi.memory.buffer, puntero, bytes.length).set(bytes);
  return puntero;
};
const patron = Uint8Array.from({ length: 32 }, (_, i) => 0xa5 ^ (i * 7 + 1));
escribir(new Uint8Array(32));
assert.equal(abi.oit_generate(), -3, "entropía a cero aceptada por la puerta");
escribir(patron.subarray(0, 31));
assert.equal(abi.oit_generate(), -3, "31 bytes de entropía aceptados");
escribir(new Uint8Array(33).fill(9));
assert.equal(abi.oit_generate(), -3, "33 bytes de entropía aceptados");
escribir(Uint8Array.of(0xff, 0xfe));
assert.equal(abi.oit_inspect(), -1, "UTF-8 inválido");
escribir(new TextEncoder().encode("abandon abandon abandon"));
assert.equal(abi.oit_inspect(), -1, "frase inválida");
const puntero = escribir(patron);
const largo = abi.oit_generate();
assert(largo > 0 && largo <= 512, "la generación no devolvió una frase");
const fraseAbi = Buffer.from(new Uint8Array(abi.memory.buffer, puntero, largo)).toString("utf8");
assert.equal(fraseAbi.split(" ").length, 24);
assert(!Buffer.from(abi.memory.buffer).includes(Buffer.from(patron)), "la entropía queda en la memoria tras generar");
abi.oit_clear();
assert(new Uint8Array(abi.memory.buffer, puntero, 512).every((byte) => byte === 0), "oit_clear no limpia el búfer");
for (const aguja of agujasDe(fraseAbi)) {
  assert(!Buffer.from(abi.memory.buffer).includes(Buffer.from(aguja)), "la frase generada queda en la memoria tras oit_clear");
}
escribir(new TextEncoder().encode(fraseAbi));
assert.equal(abi.oit_inspect(), 66 + 32 + 32, "la frase generada no se puede importar");
// La puerta borra la frase antes de escribir lo público, sin esperar a oit_clear.
assert(fraseAbi.length > 66 + 32 + 32 + 20, "la frase de prueba no sobresale de la respuesta pública");
for (const aguja of agujasDe(fraseAbi)) {
  assert(!Buffer.from(abi.memory.buffer).includes(Buffer.from(aguja)), "oit_inspect deja la frase en la memoria");
}

// 5. La generación por la envoltura y sus fallos de entropía.
const real = globalThis.crypto.getRandomValues;
const conEntropia = (sustituta, cuerpo) => {
  Object.defineProperty(globalThis.crypto, "getRandomValues", { value: sustituta, configurable: true, writable: true });
  try {
    return cuerpo();
  } finally {
    Object.defineProperty(globalThis.crypto, "getRandomValues", { value: real, configurable: true, writable: true });
  }
};
const sinEntropia = (error) => error instanceof OitError && error.code === "entropy_unavailable";
conEntropia((destino) => destino.fill(0), () => assert.throws(() => oit.generateMnemonic(), sinEntropia, "ceros"));
conEntropia(() => { throw new Error("sin CSPRNG"); }, () => assert.throws(() => oit.generateMnemonic(), sinEntropia, "excepción"));
assert.throws(() => oit.generateMnemonic(new Uint8Array(32).fill(1)), TypeError, "la entropía no la elige el llamador");
const generada = conEntropia((destino) => { destino.set(patron); return destino; }, () => oit.generateMnemonic());
assert.equal(generada, fraseAbi, "la envoltura y la ABI dan frases distintas para la misma entropía");
assert(!queda(patron), "la entropía queda en la memoria tras generateMnemonic");
for (const aguja of agujasDe(generada)) assert(!queda(aguja), "la frase generada queda en la memoria");
const a = oit.generateMnemonic(), b = oit.generateMnemonic();
assert.equal(a.split(" ").length, 24);
assert.notEqual(a, b, "dos generaciones iguales");
assert.equal(oit.inspectMnemonic(a).portalAddress.length, 66);

// Autoría desde la entrada normal del paquete con una frase pública del corpus.
const avatarRoot = new URL("../../../../docs/vectores/oit-v1/avatar-autoria-v1/", import.meta.url);
const avatarVector = JSON.parse(await readFile(new URL("avatar-autoria-v1.json", avatarRoot), "utf8"));
const report = await readFile(new URL("informe-galatea.jcs", avatarRoot));
const avatarPhrase = corpus.cases[0].mnemonic_public_test_only;
const current = { did: hex(canonico.birthDid), signer: canonico.portalAddress.slice(2), generation: 7 };
const challenge = { ...avatarVector.body, ...current };
const signingContext = { approvedOrigin: challenge.aud, now: challenge.iat, authority: current };
const signature = oit.signAvatarAuthorship(avatarPhrase, challenge, report, signingContext);
const jcs = JSON.stringify(Object.fromEntries(Object.entries(challenge).sort()));
const signedBytes = Buffer.concat([Buffer.from("origin-oit/avatar-autoria/v1"), Buffer.from([0]), Buffer.from(jcs)]);
const signer = createPublicKey({
  key: Buffer.from("302a300506032b6570032100" + current.signer, "hex"),
  format: "der",
  type: "spki",
});
assert.equal(signature.length, 64);
assert(verify(null, signedBytes, signer, signature), "la firma no cubre los bytes del perfil");
for (const [patch, bytes, context, code] of [
  [{}, report, { ...signingContext, now: challenge.exp }, "avatar_window"],
  [{}, report, { ...signingContext, approvedOrigin: "https://otro.example.invalid" }, "avatar_audience"],
  [{}, report, { ...signingContext, authority: { ...current, generation: 8 } }, "avatar_authority"],
  [{ avatar_hash: "00".repeat(32) }, report, signingContext, "avatar_report_hash"],
  [{}, Buffer.concat([report, Buffer.from(" ")]), signingContext, "avatar_report_format"],
]) {
  assert.throws(() => oit.signAvatarAuthorship(avatarPhrase, { ...challenge, ...patch }, bytes, context),
    (error) => error instanceof OitError && error.code === code, code);
  for (const aguja of agujasDe(avatarPhrase)) assert(!queda(aguja), "la frase queda tras autoría");
}
escribir(Uint8Array.of(0xff));
assert.equal(abi.oit_sign_avatar(), -4, "la puerta aceptó una solicitud truncada");

// Simula un trap mientras el manejador contiene una frase. La envoltura
// debe limpiar la memoria lineal y dejar de usar esa instancia.
let memoriaRota;
WebAssembly.instantiate = async (...args) => {
  const { instance } = await instanciar(...args);
  memoriaRota = instance.exports.memory;
  return { instance: { exports: {
    ...instance.exports,
    oit_sign_avatar() { throw new WebAssembly.RuntimeError("trap de prueba"); },
  } } };
};
let roto;
try {
  roto = await loadOit({ wasm });
} finally {
  WebAssembly.instantiate = instanciar;
}
const trapError = (error) => error instanceof OitError && error.code === "wasm_abi";
assert.throws(() => roto.signAvatarAuthorship(avatarPhrase, challenge, report, signingContext), trapError);
assert(new Uint8Array(memoriaRota.buffer).every((byte) => byte === 0));
assert.throws(() => roto.inspectMnemonic(avatarPhrase), trapError);

console.log(JSON.stringify({
  wasm_sha256: sha256(wasm), wasm_bytes: wasm.length, imports: 0,
  derivaciones: corpus.cases.length, aceptadas, rechazadas,
  abi: "códigos -1 y -3, generación, limpieza", memoria: "sin frase ni entropía tras cada llamada",
  paquete: instalado ? "instalado" : "fuentes del repositorio",
}));
