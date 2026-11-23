import { spawnSync } from "node:child_process";
import { stat } from "node:fs/promises";
import { resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { homedir } from "node:os";

const [targetDirectory] = process.argv.slice(2);
if (!targetDirectory) throw new Error("Uso: node build-wasm.mjs <directorio de compilación>");

const repo = fileURLToPath(new URL("../../../", import.meta.url));
const target = resolve(targetDirectory);
const cargoHome = resolve(process.env.CARGO_HOME ?? resolve(homedir(), ".cargo"));
const rustflags = [
  `--remap-path-prefix=${repo.replace(/\/$/, "")}=/origin-chain`,
  `--remap-path-prefix=${cargoHome}=/cargo`,
  `--remap-path-prefix=${target}=/target`,
  "-Cstrip=debuginfo",
];

const result = spawnSync("cargo", [
  "build", "--locked", "--offline", "--release", "--lib",
  "--target", "wasm32-unknown-unknown", "-p", "origin-oit", "--features", "cabi",
  "--target-dir", target,
], {
  cwd: repo,
  env: { ...process.env, CARGO_ENCODED_RUSTFLAGS: rustflags.join("\x1f") },
  stdio: "inherit",
});
if (result.error) throw result.error;
if (result.status !== 0) throw new Error(`Cargo terminó con estado ${result.status}`);
const binary = resolve(target, "wasm32-unknown-unknown/release/origin_oit.wasm");
if (!(await stat(binary)).isFile()) throw new Error("Falta el WASM de origin-oit");
console.log(binary);
