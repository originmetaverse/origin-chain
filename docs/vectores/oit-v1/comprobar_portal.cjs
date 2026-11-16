#!/usr/bin/env node
// Referencia Node del keygen.ts histórico. Sólo lee objetos Git y paquetes ya
// instalados del portal. No modifica su árbol, instala nada ni guarda secretos.
const fs = require('node:fs');
const path = require('node:path');
const cp = require('node:child_process');
const crypto = require('node:crypto');
const vm = require('node:vm');
const { createRequire } = require('node:module');

const args = process.argv.slice(2);
let repo;
let mutant;
for (let i = 0; i < args.length; i++) {
  if (args[i] === '--repo-web') repo = args[++i];
  else if (args[i] === '--mutante') mutant = args[++i];
  else throw new Error(`Argumento desconocido: ${args[i]}`);
}
if (!repo) throw new Error('Falta --repo-web con el checkout de referencia existente');
if (mutant && !['solo-24', 'colapsar-espacios', 'trim-ampliado-nel'].includes(mutant)) {
  throw new Error('Mutante desconocido');
}
const sha256 = (bytes) => crypto.createHash('sha256').update(bytes).digest('hex');
const corpusBytes = fs.readFileSync(path.join(__dirname, 'candidatos.json'));
const corpus = JSON.parse(corpusBytes);
const inventory = JSON.parse(fs.readFileSync(path.join(__dirname, '../../oit/referencias.json')));
const requireWeb = createRequire(path.resolve(repo, 'apps/web/package.json'));

function installedPackage(name, entry) {
  const filename = requireWeb.resolve(entry);
  let directory = path.dirname(filename);
  while (true) {
    const manifest = path.join(directory, 'package.json');
    if (fs.existsSync(manifest)) {
      const metadata = JSON.parse(fs.readFileSync(manifest));
      if (metadata.name === name) {
        return { version: metadata.version, entry_sha256: sha256(fs.readFileSync(filename)) };
      }
    }
    const parent = path.dirname(directory);
    if (parent === directory) throw new Error(`No se identifica ${name}`);
    directory = parent;
  }
}

const packages = {};
for (const [name, entry] of [
  ['@scure/bip39', '@scure/bip39'],
  ['@noble/hashes', '@noble/hashes/hkdf'],
  ['@noble/curves', '@noble/curves/ed25519'],
  ['typescript', 'typescript'],
]) {
  packages[name] = installedPackage(name, entry);
  if (inventory.web_versions[name] && packages[name].version !== inventory.web_versions[name]) {
    throw new Error(`Versión de referencia distinta: ${name}`);
  }
}
const readBlob = (filename) => cp.execFileSync(
  'git', ['show', `${corpus.source_web_commit}:${filename}`], { cwd: repo }
);
const keygenPath = 'apps/web/lib/wallet/keygen.ts';
const sourceBytes = readBlob(keygenPath);
const lockBytes = readBlob('pnpm-lock.yaml');
if (sha256(sourceBytes) !== inventory.web_sources[keygenPath].sha256) {
  throw new Error('Hash de keygen histórico distinto');
}
if (sha256(lockBytes) !== corpus.source_web_lock_sha256) {
  throw new Error('Hash de lockfile histórico distinto');
}
let source = sourceBytes.toString('utf8');
if (mutant === 'solo-24') {
  const before = 'return bip39Validate(mnemonic.trim(), wordlist);';
  if (!source.includes(before)) throw new Error('No se encuentra la guarda histórica');
  source = source.replace(before,
    'return mnemonic.trim().split(" ").length === 24 && bip39Validate(mnemonic.trim(), wordlist);');
}
if (mutant === 'colapsar-espacios') {
  source = source.replaceAll('mnemonic.trim()', 'mnemonic.trim().replace(/\\s+/g, " ")');
}
if (mutant === 'trim-ampliado-nel') {
  source = source.replaceAll('mnemonic.trim()', 'mnemonic.trim().replace(/^\\u0085+|\\u0085+$/g, "")');
}

// Transpilación sólo en memoria: se ejecuta la fuente fijada, no la de HEAD.
const ts = requireWeb('typescript');
const compiled = ts.transpileModule(source, {
  compilerOptions: { module: ts.ModuleKind.CommonJS, target: ts.ScriptTarget.ES2022 },
  reportDiagnostics: true,
});
if ((compiled.diagnostics || []).some((d) => d.category === ts.DiagnosticCategory.Error)) {
  throw new Error('Falló la transpilación de la referencia');
}
const mod = { exports: {} };
vm.compileFunction(compiled.outputText, ['require', 'module', 'exports'], {
  filename: 'historical-keygen-reference.cjs',
})(requireWeb, mod, mod.exports);
const keygen = mod.exports;
const expect = (condition, message) => {
  if (!condition) throw new Error(`AssertionError: ${message}`);
};
const derivations = [];
for (const item of corpus.cases) {
  expect(keygen.isValidMnemonic(item.mnemonic_public_test_only), `${item.id}: entrada válida rechazada`);
  const actual = keygen.publicKeyToAddress(keygen.mnemonicToKeypair(item.mnemonic_public_test_only).publicKey);
  expect(actual === item.expected_portal_address, `${item.id}: dirección histórica distinta`);
  derivations.push({ id: item.id, address: actual });
}
const semantics = [];
for (const item of corpus.import_cases) {
  const valid = keygen.isValidMnemonic(item.mnemonic_public_test_only);
  expect(valid === item.expected_valid, `${item.id}: aceptación distinta`);
  if (valid) {
    const actual = keygen.publicKeyToAddress(keygen.mnemonicToKeypair(item.mnemonic_public_test_only).publicKey);
    expect(actual === item.expected_portal_address, `${item.id}: dirección tras normalizar distinta`);
  } else {
    let rejected = false;
    try { keygen.mnemonicToKeypair(item.mnemonic_public_test_only); } catch { rejected = true; }
    expect(rejected, `${item.id}: derivación pese al rechazo del validador`);
  }
  semantics.push({
    id: item.id,
    accepted: valid,
    canonical_public_test_mnemonic: valid ? item.mnemonic_public_test_only.trim().normalize('NFKD') : null,
  });
}
console.log(JSON.stringify({
  status: 'historical_node_reference_not_real_wrapper_acceptance',
  node: process.version,
  unicode: process.versions.unicode,
  source_commit: corpus.source_web_commit,
  source_sha256: sha256(sourceBytes),
  lock_sha256: sha256(lockBytes),
  packages,
  corpus_sha256: sha256(corpusBytes),
  derivations,
  import_cases: semantics,
}, null, 2));
