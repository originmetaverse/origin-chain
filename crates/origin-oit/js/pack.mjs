import { spawnSync } from "node:child_process";
import { createHash } from "node:crypto";
import { mkdir, mkdtemp, readFile, rm, copyFile, writeFile } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";

const [wasmPath, outputPath] = process.argv.slice(2);
if (!wasmPath || !outputPath) throw new Error("Uso: node pack.mjs <oit.wasm> <directorio de salida>");

const root = new URL("./", import.meta.url);
const provenance = JSON.parse(await readFile(new URL("provenance.json", root), "utf8"));
if (!Number.isSafeInteger(provenance.wasm_bytes) || provenance.wasm_bytes < 1 ||
    typeof provenance.wasm_sha256 !== "string" || !/^[0-9a-f]{64}$/.test(provenance.wasm_sha256)) {
  throw new Error("Falta fijar la huella del WASM reproducido desde el repositorio");
}
const wasm = await readFile(wasmPath);
const digest = createHash("sha256").update(wasm).digest("hex");
if (wasm.length !== provenance.wasm_bytes || digest !== provenance.wasm_sha256) {
  throw new Error("El WASM no coincide con la procedencia fijada");
}

const output = resolve(outputPath);
await mkdir(output, { recursive: true });
const stage = await mkdtemp(join(tmpdir(), "origin-oit-pack-"));
try {
  for (const file of ["package.json", "README.md", "index.js", "avatar-authorship.js", "index.d.ts", "provenance.json"]) {
    await copyFile(new URL(file, root), join(stage, file));
  }
  await writeFile(join(stage, "origin_oit.wasm"), wasm);
  const npm = spawnSync("npm", ["pack", "--offline", "--ignore-scripts", "--pack-destination", output], {
    cwd: stage,
    stdio: "inherit",
    env: { ...process.env, npm_config_cache: join(stage, ".npm-cache") },
  });
  if (npm.error) throw npm.error;
  if (npm.status !== 0) throw new Error(`npm pack terminó con estado ${npm.status}`);
} finally {
  await rm(stage, { recursive: true, force: true });
}
