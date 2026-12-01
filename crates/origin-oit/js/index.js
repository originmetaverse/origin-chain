import { avatarInput } from "./avatar-authorship.js";

const phrases = new TextDecoder("utf-8", { fatal: true });
const utf8 = new TextEncoder();
const portalSize = 66;
const keySize = 32;
const publicSize = portalSize + 2 * keySize;

export class OitError extends Error {
  constructor(code) {
    super({
      invalid_mnemonic: "Invalid mnemonic",
      invalid_derived_key: "Invalid derived key",
      entropy_unavailable: "Unable to obtain secure OIT entropy",
      invalid_avatar_request: "Invalid avatar authorship request",
      avatar_audience: "Avatar authorship audience does not match the approved origin",
      avatar_window: "Avatar authorship challenge is outside its validity window",
      avatar_authority: "Avatar authorship requires the current identity authority",
      avatar_report_format: "Invalid canonical avatar report or version",
      avatar_report_hash: "Avatar report does not match the approved challenge",
      wasm_abi: "Unexpected OIT WebAssembly ABI or output",
    }[code]);
    this.name = "OitError";
    this.code = code;
  }
}

export async function loadOit({ wasm } = {}) {
  if (wasm === undefined) {
    const response = await fetch(new URL("./origin_oit.wasm", import.meta.url));
    if (!response.ok) throw new Error(`Unable to load OIT WebAssembly (HTTP ${response.status})`);
    wasm = await response.arrayBuffer();
  }
  const { instance } = await WebAssembly.instantiate(wasm, {});
  const {
    memory, oit_prepare: prepare, oit_clear: clear,
    oit_generate: generate, oit_inspect: inspect, oit_sign_avatar: signAvatar,
  } = instance.exports;
  if (!(memory instanceof WebAssembly.Memory) ||
      [prepare, clear, generate, inspect, signAvatar].some((entry) => typeof entry !== "function")) {
    throw new OitError("wasm_abi");
  }

  let usable = true;
  function discardInstance() {
    usable = false;
    new Uint8Array(memory.buffer).fill(0);
  }

  function withBuffer(input, run, decode) {
    if (!usable) throw new OitError("wasm_abi");
    let pointer;
    try {
      pointer = prepare(input.byteLength);
      if (!pointer) throw new OitError("wasm_abi");
      new Uint8Array(memory.buffer, pointer, input.byteLength).set(input);
      return decode(run(), pointer);
    } catch (error) {
      if (error instanceof WebAssembly.RuntimeError) {
        discardInstance();
        throw new OitError("wasm_abi");
      }
      throw error;
    } finally {
      if (usable && pointer) {
        try {
          clear();
        } catch (error) {
          discardInstance();
          throw new OitError("wasm_abi");
        }
      }
    }
  }

  return Object.freeze({
    generateMnemonic() {
      if (arguments.length !== 0) throw new TypeError("OIT generation takes no arguments");
      const entropy = new Uint8Array(32);
      try {
        try {
          globalThis.crypto.getRandomValues(entropy);
        } catch {
          throw new OitError("entropy_unavailable");
        }
        if (entropy.every((byte) => byte === 0)) throw new OitError("entropy_unavailable");
        return withBuffer(entropy, generate, (length, pointer) => {
          if (length === -3) throw new OitError("entropy_unavailable");
          if (length < 1 || length > 512) throw new OitError("wasm_abi");
          return phrases.decode(new Uint8Array(memory.buffer, pointer, length));
        });
      } finally {
        entropy.fill(0);
      }
    },

    inspectMnemonic(mnemonic) {
      if (typeof mnemonic !== "string") throw new TypeError("OIT mnemonic must be a string");
      if (!mnemonic.length) throw new OitError("invalid_mnemonic");
      const input = utf8.encode(mnemonic);
      try {
        return withBuffer(input, inspect, (length, pointer) => {
          if (length === -1) throw new OitError("invalid_mnemonic");
          if (length === -2) throw new OitError("invalid_derived_key");
          if (length !== publicSize) throw new OitError("wasm_abi");
          const output = new Uint8Array(memory.buffer, pointer, publicSize);
          const portalAddress = phrases.decode(output.subarray(0, portalSize));
          if (!/^0x[0-9a-f]{64}$/.test(portalAddress)) throw new OitError("wasm_abi");
          return {
            portalAddress,
            birthDid: output.slice(portalSize, portalSize + keySize),
            valueAccount: output.slice(portalSize + keySize),
          };
        });
      } finally {
        input.fill(0);
      }
    },

    signAvatarAuthorship(mnemonic, challenge, report, context) {
      const input = avatarInput(mnemonic, challenge, report, context, OitError);
      try {
        return withBuffer(input, signAvatar, (length, pointer) => {
          const error = {
            [-1]: "invalid_mnemonic",
            [-2]: "invalid_derived_key",
            [-4]: "invalid_avatar_request",
            [-5]: "avatar_audience",
            [-6]: "avatar_window",
            [-7]: "avatar_authority",
            [-8]: "avatar_report_format",
            [-9]: "avatar_report_hash",
          }[length];
          if (error) throw new OitError(error);
          if (length !== 64) throw new OitError("wasm_abi");
          return new Uint8Array(memory.buffer, pointer, length).slice();
        });
      } finally {
        input.fill(0);
      }
    },
  });
}
