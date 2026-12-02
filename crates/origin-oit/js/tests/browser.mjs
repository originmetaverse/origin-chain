import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { createServer } from "node:http";
import { readFile } from "node:fs/promises";
import { extname, resolve, sep } from "node:path";
import { pathToFileURL } from "node:url";

const [prototype, installed, playwright, executablePath, blake3Path] = process.argv.slice(2);
assert(blake3Path, "Uso: node browser.mjs <prototipo Irhis> <paquete instalado> <playwright/index.mjs> <navegador> <noble blake3.js>");
const { chromium } = await import(pathToFileURL(playwright));
const { blake3 } = await import(pathToFileURL(blake3Path));
const provenance = JSON.parse(await readFile(new URL("../provenance.json", import.meta.url), "utf8"));
const corpusBytes = await readFile(new URL("../../../../docs/vectores/oit-v1/candidatos.json", import.meta.url));
const digest = (bytes) => createHash("sha256").update(bytes).digest("hex");
assert.equal(digest(corpusBytes), provenance.corpus_sha256);
assert.equal(digest(await readFile(resolve(installed, "origin_oit.wasm"))), provenance.wasm_sha256);
const corpus = JSON.parse(corpusBytes);
const avatarFolder = new URL("../../../../docs/vectores/oit-v1/avatar-autoria-v1/", import.meta.url);
const avatarVector = JSON.parse(await readFile(new URL("avatar-autoria-v1.json", avatarFolder), "utf8"));
const avatarReport = await readFile(new URL("informe-galatea.jcs", avatarFolder));
assert.equal(digest(avatarReport), avatarVector.report_sha256);
const didContext = new TextEncoder().encode("origin/identity/v1");
const fixtures = corpus.cases.map((row) => {
  const value = corpus.value_cases.find((item) => !item.derivation &&
    item.mnemonic_public_test_only === row.mnemonic_public_test_only.trim());
  assert(value, row.id);
  return {
    id: row.id,
    phrase: row.mnemonic_public_test_only,
    portalAddress: row.expected_portal_address,
    birthDid: Buffer.from(blake3(Buffer.from(row.expected_public_key_hex, "hex"), { context: didContext })).toString("hex"),
    valueAccount: value.expected_public_key_hex,
  };
});
const referenceDid = blake3(Buffer.from("d04ab232742bb4ab3a1368bd4615e4e6d0224ab71a016baf8520a332c9778737", "hex"), { context: didContext });
assert.equal(Buffer.from(referenceDid).toString("hex"), "ea484da28858c031dd846d75f443efa429c142466e68df478ec0761dcb1bc544");

const release = resolve(prototype, "release");
const original = await readFile(resolve(prototype, "source/identidad/identidad.js"), "utf8");
const bridgeStart = original.indexOf("function puerta(e)");
const bridgeEnd = original.indexOf("function mostrar(id)", bridgeStart);
assert(bridgeStart >= 0 && bridgeEnd > bridgeStart);
const originalLoader = /    const r = await fetch\(guion\.dataset\.oit\);[\s\S]+?    oit = puerta\(instance\.exports\);/;
assert.match(original, originalLoader);
const patchedLoader = ('import { loadOit, OitError } from "/paquete/index.js";\n' +
  original.slice(0, bridgeStart) + original.slice(bridgeEnd)).replace(originalLoader, `
    const kernel = await loadOit();
    oit = {
      generar() { return kernel.generateMnemonic(); },
      inspeccionar(frase) {
        try {
          const { portalAddress, birthDid, valueAccount } = kernel.inspectMnemonic(frase);
          return { direccion: portalAddress, did: hex(birthDid), valor: hex(valueAccount) };
        } catch (error) {
          if (error instanceof OitError && error.code !== "wasm_abi") return null;
          throw error;
        }
      },
    };`);
const originalGenerate = "if (!frase) { frase = oit.generar(); palabras = frase.split(' '); }";
assert(patchedLoader.includes(originalGenerate));
const patched = patchedLoader.replace(originalGenerate, `
    const banner = $('id-error');
    banner.hidden = true;
    if (!frase) {
      try { frase = oit.generar(); }
      catch (error) {
        if (!(error instanceof OitError) || error.code !== "entropy_unavailable") throw error;
        banner.textContent = 'No pudimos generar tus palabras. Intenta de nuevo.';
        banner.hidden = false;
        return;
      }
      palabras = frase.split(' ');
    }`);
const mime = {
  ".html": "text/html; charset=utf-8", ".js": "text/javascript; charset=utf-8",
  ".css": "text/css", ".wasm": "application/wasm", ".json": "application/json",
  ".webp": "image/webp", ".png": "image/png", ".svg": "image/svg+xml",
};
const server = createServer(async (request, response) => {
  try {
    assert.equal(request.method, "GET");
    let pathname = new URL(request.url, "http://localhost").pathname;
    if (pathname.endsWith("/")) pathname += "index.html";
    const isPackage = pathname.startsWith("/paquete/");
    const root = isPackage ? resolve(installed) : release;
    const file = resolve(root, "." + (isPackage ? pathname.slice("/paquete".length) : pathname));
    assert(file.startsWith(root + sep));
    let body = await readFile(file);
    if (pathname === "/conocer/identidad/index.html") {
      const pattern = /(<script type="module" src=")\/assets\/identidad-[a-f0-9]+\.js(" data-oit=)/;
      assert.match(body.toString(), pattern);
      body = body.toString().replace(pattern, "$1/identidad-con-paquete.js$2");
    }
    if (pathname === "/paquete/index.js" && process.env.OIT_MUTATE_PORTAL === "1") {
      const source = body.toString();
      assert(source.includes("phrases.decode(output.subarray(0, portalSize))"));
      body = source.replace("phrases.decode(output.subarray(0, portalSize))", '"0x" + "f".repeat(64)');
    }
    if (pathname === "/paquete/index.js" && process.env.OIT_MUTATE_AVATAR === "1") {
      const source = body.toString();
      const copySignature = "return new Uint8Array(memory.buffer, pointer, length).slice();";
      assert(source.includes(copySignature));
      body = source.replace(copySignature,
        "const sig = new Uint8Array(memory.buffer, pointer, length).slice(); sig[0] ^= 1; return sig;");
    }
    response.writeHead(200, { "Content-Type": mime[extname(file)] || "application/octet-stream" });
    response.end(body);
  } catch {
    if (request.method === "GET" && request.url === "/identidad-con-paquete.js") {
      response.writeHead(200, { "Content-Type": "text/javascript" }).end(patched);
    } else {
      response.writeHead(404).end();
    }
  }
});

await new Promise((ready, reject) => {
  server.once("error", reject);
  server.listen(0, "127.0.0.1", ready);
});
const origin = `http://127.0.0.1:${server.address().port}`;
let browser;
const failures = [];
const forbidden = [];
const assetResponses = [];
async function isolatedContext() {
  const context = await browser.newContext({ reducedMotion: "reduce" });
  await context.route("**/*", (route) => {
    const request = route.request();
    if (!request.url().startsWith(origin + "/")) {
      if (["fetch", "xhr", "websocket", "document"].includes(request.resourceType())) {
        forbidden.push(request.resourceType());
      }
      return route.abort();
    }
    if (request.method() !== "GET" || request.postData()) {
      forbidden.push(request.method());
      return route.abort();
    }
    return route.continue();
  });
  const page = await context.newPage();
  page.on("pageerror", (error) => failures.push(error.name));
  page.on("response", (response) => {
    if (response.url() === origin + "/paquete/origin_oit.wasm") assetResponses.push(response.status());
  });
  return { context, page };
}

const avatarPath = "/conocer/avatar-creator/";
const receiptKey = "origin.identidad.recibo.v1";
function expectPublic(receipt, expected, mode) {
  assert.deepEqual(Object.keys(receipt).sort(), [
    "como", "did", "direccion", "fecha", "formato", "licencia", "palabrasComprobadas", "prueba", "valor",
  ]);
  assert.equal(receipt.formato, 1);
  assert.equal(receipt.como, mode);
  assert.equal(receipt.prueba, true);
  assert.equal(receipt.palabrasComprobadas, mode === "nacida" ? true : null);
  assert.equal(receipt.licencia, null);
  assert(Number.isFinite(Date.parse(receipt.fecha)));
  assert.equal(receipt.direccion, expected.portalAddress);
  assert.equal(receipt.did, expected.birthDid);
  assert.equal(receipt.valor, expected.valueAccount);
}
async function fromAvatar(page, mode) {
  await page.goto(origin + avatarPath);
  await page.locator('body[data-cuerpo="listo"]').waitFor();
  await page.locator("#ac-guardar").click();
  await page.locator("#ac-ir-" + mode).click();
  await page.locator('body[data-identidad="lista"]').waitFor();
}
async function backToAvatar(page, address) {
  await page.locator("#id-a-tu-cuerpo").click();
  await page.locator('body[data-cuerpo="listo"] #ac-nacida:not([hidden])').waitFor();
  assert((await page.locator("#ac-nacida").textContent()).includes(address.slice(0, 6) + "…" + address.slice(-4)));
  assert(await page.locator(".ac-actos li").nth(1).evaluate((li) => li.classList.contains("ac-hecho")));
}
const localData = (page) => page.evaluate((key) => ({
  receipt: JSON.parse(localStorage.getItem(key)),
  storage: JSON.stringify([Object.entries(localStorage), Object.entries(sessionStorage)]),
}), receiptKey);

try {
  browser = await chromium.launch({ executablePath, args: ["--disable-component-update"] });
  const vectorContext = await isolatedContext();
  await vectorContext.page.goto(origin + "/conocer/identidad/");
  const vectorResult = await vectorContext.page.evaluate(async ({ fixtures, imports }) => {
    const { loadOit, OitError } = await import("/paquete/index.js");
    const oit = await loadOit();
    const hex = (bytes) => Array.from(bytes, (b) => b.toString(16).padStart(2, "0")).join("");
    const compare = (got, want, id) => {
      if (got.portalAddress !== want.portalAddress) throw new Error(id + ": portal");
      if (hex(got.birthDid) !== want.birthDid) throw new Error(id + ": DID");
      if (hex(got.valueAccount) !== want.valueAccount) throw new Error(id + ": cuenta");
    };
    for (const row of fixtures) compare(oit.inspectMnemonic(row.phrase), row, row.id);
    let accepted = 0, rejected = 0;
    for (const row of imports) {
      let identity;
      try { identity = oit.inspectMnemonic(row.mnemonic_public_test_only); }
      catch (error) {
        if (!(error instanceof OitError) || error.code !== "invalid_mnemonic" || row.expected_valid) throw error;
        rejected++;
        continue;
      }
      if (!row.expected_valid) throw new Error(row.id + ": importación indebida");
      compare(identity, fixtures[0], row.id);
      accepted++;
    }
    const phrase = oit.generateMnemonic();
    if (phrase === fixtures[0].phrase || phrase.split(" ").length !== 24) throw new Error("Generación");
    const publicCopy = oit.inspectMnemonic(fixtures[0].phrase);
    publicCopy.birthDid.fill(0);
    publicCopy.valueAccount.fill(0);
    compare(oit.inspectMnemonic(fixtures[0].phrase), fixtures[0], "copia de los bytes");
    try {
      oit.generateMnemonic(new Uint8Array(32));
      throw new Error("La API no rechazó los argumentos de alfa.1");
    } catch (error) {
      if (!(error instanceof TypeError)) throw error;
    }

    const raw = (await WebAssembly.instantiateStreaming(fetch("/paquete/origin_oit.wasm"), {})).instance.exports;
    const pointer = raw.oit_prepare(32);
    if (!pointer || raw.oit_generate() !== -3) throw new Error("ABI: entropía cero");
    if (new Uint8Array(raw.memory.buffer, pointer, 32).some((byte) => byte !== 0)) {
      throw new Error("ABI: el búfer conserva bytes");
    }
    return { derivations: fixtures.length, accepted, rejected, generation: true };
  }, { fixtures, imports: corpus.import_cases });
  const avatarResult = await vectorContext.page.evaluate(async ({ vector, report, signerFixture, wrongPhrase }) => {
    const { loadOit, OitError } = await import("/paquete/index.js");
    const oit = await loadOit();
    const bytes = Uint8Array.from(report);
    const authority = { did: signerFixture.birthDid, signer: signerFixture.portalAddress.slice(2), generation: 7 };
    const challenge = { ...vector.body, ...authority };
    const context = { approvedOrigin: challenge.aud, now: challenge.iat, authority };
    const signature = oit.signAvatarAuthorship(signerFixture.phrase, challenge, bytes, context);
    const keyBytes = Uint8Array.from(authority.signer.match(/../g), (part) => Number.parseInt(part, 16));
    const key = await crypto.subtle.importKey("raw", keyBytes, "Ed25519", false, ["verify"]);
    const signingBytes = (body) => new TextEncoder().encode(
      vector.profile + String.fromCharCode(0) + JSON.stringify(Object.fromEntries(Object.entries(body).sort())),
    );
    if (signature.length !== 64 || !await crypto.subtle.verify("Ed25519", key, signature, signingBytes(challenge))) {
      throw new Error("autoría: firma no verifica en Web Crypto");
    }
    if (await crypto.subtle.verify("Ed25519", key, signature, signingBytes({ ...challenge, generation: 8 }))) {
      throw new Error("autoría: la firma sobrevivió al cambio de generación");
    }
    const rejected = [
      [signerFixture.phrase, challenge, bytes, { ...context, now: challenge.exp }, "avatar_window"],
      [signerFixture.phrase, challenge, bytes, { ...context, approvedOrigin: "https://otro.example.invalid" }, "avatar_audience"],
      [signerFixture.phrase, challenge, bytes, { ...context, authority: { ...authority, generation: 8 } }, "avatar_authority"],
      [wrongPhrase, challenge, bytes, context, "avatar_authority"],
      [signerFixture.phrase, { ...challenge, avatar_hash: "00".repeat(32) }, bytes, context, "avatar_report_hash"],
      [signerFixture.phrase, challenge, Uint8Array.of(...bytes, 32), context, "avatar_report_format"],
    ];
    for (const [phrase, body, reportBytes, ctx, expected] of rejected) {
      try { oit.signAvatarAuthorship(phrase, body, reportBytes, ctx); }
      catch (error) {
        if (error instanceof OitError && error.code === expected) continue;
        throw error;
      }
      throw new Error("autoría: faltó rechazo " + expected);
    }
    return { signature_bytes: 64, verified_by: "Web Crypto Ed25519", rejects: rejected.length };
  }, {
    vector: avatarVector, report: Array.from(avatarReport),
    signerFixture: fixtures[0], wrongPhrase: fixtures[1].phrase,
  });
  assert.equal((await localData(vectorContext.page)).receipt, null);
  await vectorContext.context.close();

  const imported = await isolatedContext();
  await fromAvatar(imported.page, "traer");
  await imported.page.locator("#id-traer-palabras").fill("palabras sintéticas inválidas");
  await imported.page.locator("#id-traer").click();
  await imported.page.locator("#id-traer-error:not([hidden])").waitFor();
  assert.equal((await localData(imported.page)).receipt, null);
  assert.equal((await imported.page.locator("#id-traer-palabras").inputValue()).length, 0);
  await imported.page.locator("#id-traer-palabras").fill(fixtures[0].phrase);
  await imported.page.locator("#id-traer").click();
  await imported.page.locator("#id-paso-listo:not([hidden])").waitFor();
  const importedData = await localData(imported.page);
  expectPublic(importedData.receipt, fixtures[0], "traida");
  assert(!importedData.storage.includes(fixtures[0].phrase));
  assert.equal((await imported.page.locator("#id-traer-palabras").inputValue()).length, 0);
  await backToAvatar(imported.page, fixtures[0].portalAddress);
  await imported.context.close();

  async function startBirth(page) {
    await fromAvatar(page, "nacer");
    await page.locator("#id-empezar").click();
    assert(await page.locator("#id-edad-seguir").isDisabled());
    await page.locator("#id-edad").check();
    await page.locator("#id-edad-seguir").click();
  }

  for (const fault of ["zero", "exception"]) {
    const failed = await isolatedContext();
    await failed.context.addInitScript((mode) => {
      const real = crypto.getRandomValues.bind(crypto);
      crypto.getRandomValues = (buffer) => {
        if (!(buffer instanceof Uint8Array) || buffer.length !== 32) return real(buffer);
        if (mode === "zero") return buffer;
        buffer[0] = 42;
        throw new Error("Fallo sintético de Web Crypto");
      };
      globalThis.restoreOitTestEntropy = () => { crypto.getRandomValues = real; };
    }, fault);
    await startBirth(failed.page);
    await failed.page.locator("#id-ver").click();
    await failed.page.locator("#id-error:not([hidden])").waitFor();
    assert.equal(await failed.page.locator("#id-palabras .id-w").count(), 0);
    const data = await localData(failed.page);
    assert.equal(data.receipt, null);
    assert(!data.storage.includes("origin.identidad.cofre.v1"));
    await failed.page.evaluate(() => globalThis.restoreOitTestEntropy());
    await failed.page.locator("#id-ver").click();
    assert.equal(await failed.page.locator("#id-palabras .id-w").count(), 24);
    assert.equal((await localData(failed.page)).receipt, null);
    await failed.context.close();
  }

  const generated = await isolatedContext();
  await startBirth(generated.page);
  await generated.page.locator("#id-ver").click();
  const words = await generated.page.locator("#id-palabras .id-w").allTextContents();
  assert.equal(words.length, 24);
  const publicFromGenerated = await generated.page.evaluate(async (mnemonic) => {
    const { loadOit } = await import("/paquete/index.js");
    const data = (await loadOit()).inspectMnemonic(mnemonic);
    const hex = (bytes) => Array.from(bytes, (b) => b.toString(16).padStart(2, "0")).join("");
    return { portalAddress: data.portalAddress, birthDid: hex(data.birthDid), valueAccount: hex(data.valueAccount) };
  }, words.join(" "));
  assert.equal((await localData(generated.page)).receipt, null);
  await generated.page.locator("#id-escritas").click();
  const fields = generated.page.locator(".id-comprobar input");
  await fields.first().fill("incorrecta");
  await generated.page.locator("#id-comprobar").click();
  await generated.page.locator("#id-comprobar-error:not([hidden])").waitFor();
  assert.equal((await localData(generated.page)).receipt, null);
  const labels = await generated.page.locator(".id-comprobar label span").allTextContents();
  assert.equal(new Set(labels).size, 3);
  for (const [index, label] of labels.entries()) await fields.nth(index).fill(words[Number(label) - 1]);
  await generated.page.locator("#id-comprobar").click();
  await generated.page.locator("#id-licencia-seguir").click();
  await generated.page.locator("#id-paso-listo:not([hidden])").waitFor();
  const generatedData = await localData(generated.page);
  expectPublic(generatedData.receipt, publicFromGenerated, "nacida");
  assert(!generatedData.storage.includes(words.join(" ")));
  assert.equal(await generated.page.locator("#id-palabras .id-w").count(), 0);
  assert((await fields.evaluateAll((elements) => elements.map((field) => field.value.length))).every((length) => length === 0));
  await backToAvatar(generated.page, generatedData.receipt.direccion);
  await generated.context.close();
  assert.deepEqual(failures, []);
  assert.deepEqual(forbidden, []);
  assert(assetResponses.length >= 3 && assetResponses.every((status) => status === 200));
  console.log(JSON.stringify({
    browser: `Brave Chromium ${browser.version()}`,
    corpus_sha256: provenance.corpus_sha256,
    wasm_sha256: provenance.wasm_sha256,
    ...vectorResult,
    avatar_authorship: avatarResult,
    imported: "rechazo sin recibo, importación pública y regreso",
    generated: "24 palabras, desafío de tres, recibo público y regreso",
    storage: "sin la frase; campos y lista vaciados",
    entropyFailures: "ceros y excepción, sin palabras, cofre ni recibo; reintento permitido",
    external_application_requests: forbidden.length,
    wasm_http_200: assetResponses.length,
  }, null, 2));
} finally {
  await browser?.close();
  server.closeAllConnections();
  server.close();
}
