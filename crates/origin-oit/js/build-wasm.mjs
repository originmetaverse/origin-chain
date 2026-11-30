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

// La biblioteca estándar genérica se instancia dentro de este crate. Con el componente
// rust-src instalado, sus mensajes de pánico llevan la ruta local del toolchain, que
// incluye el directorio personal de quien compila. Se sustituye por la ruta virtual
// que usa el propio rustc (/rustc/<commit>), igual en cualquier máquina.
const rustc = (...args) => {
  const salida = spawnSync("rustc", args, { cwd: repo, encoding: "utf8" });
  if (salida.error) throw salida.error;
  if (salida.status !== 0) throw new Error(`rustc ${args.join(" ")} terminó con estado ${salida.status}`);
  return salida.stdout;
};
const sysroot = rustc("--print", "sysroot").trim();
const commit = /^commit-hash: ([0-9a-f]{40})$/m.exec(rustc("-vV"))?.[1];
if (!sysroot || !commit) throw new Error("No puedo leer el sysroot o el commit de rustc");

const rustflags = [
  `--remap-path-prefix=${repo.replace(/\/$/, "")}=/origin-chain`,
  `--remap-path-prefix=${cargoHome}=/cargo`,
  `--remap-path-prefix=${target}=/target`,
  `--remap-path-prefix=${sysroot}/lib/rustlib/src/rust=/rustc/${commit}`,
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
