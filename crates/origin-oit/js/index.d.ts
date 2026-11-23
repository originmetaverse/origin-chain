export type OitErrorCode = "invalid_mnemonic" | "invalid_derived_key" | "entropy_unavailable" | "wasm_abi";

export class OitError extends Error {
  constructor(code: OitErrorCode);
  readonly code: OitErrorCode;
}

export interface OitPublic {
  /** Historical portal address (0x followed by 64 lowercase hex digits). */
  readonly portalAddress: string;
  /** Owned copy of the 32-byte birth DID. */
  readonly birthDid: Uint8Array;
  /** Owned copy of the 32-byte base sr25519 account. */
  readonly valueAccount: Uint8Array;
}

export interface Oit {
  /** Generates a 24-word mnemonic using local Web Crypto. The caller owns the returned string. */
  generateMnemonic(): string;
  /** Derives the public identifiers through the historical import gate. */
  inspectMnemonic(mnemonic: string): OitPublic;
}

export interface LoadOitOptions {
  /** Trusted WASM bytes. Omit in browsers to fetch the bundled asset. */
  wasm?: ArrayBuffer | Uint8Array;
}

export function loadOit(options?: LoadOitOptions): Promise<Oit>;
