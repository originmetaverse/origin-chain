export type OitErrorCode =
  | "invalid_mnemonic" | "invalid_derived_key" | "entropy_unavailable" | "wasm_abi"
  | "invalid_avatar_request" | "avatar_audience" | "avatar_window" | "avatar_authority"
  | "avatar_report_format" | "avatar_report_hash";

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

/** DID and Ed25519 signer encoded as 32 bytes in lowercase hex. */
export interface AvatarAuthority {
  readonly did: string;
  readonly signer: string;
  readonly generation: number;
}

export interface AvatarAuthorshipChallenge extends AvatarAuthority {
  readonly v: 1;
  readonly aud: string;
  readonly nonce: string;
  readonly iat: number;
  readonly exp: number;
  readonly avatar_hash: string;
  readonly format: 1;
}

export interface AvatarSigningContext {
  /** Verified requesting origin, obtained independently of the challenge body. */
  readonly approvedOrigin: string;
  /** Current time in seconds, checked against the issuer's challenge window. */
  readonly now: number;
  /** Authority resolved from the current OIT state. */
  readonly authority: AvatarAuthority;
}

export interface Oit {
  /** Generates a 24-word mnemonic using local Web Crypto. The caller owns the returned string. */
  generateMnemonic(): string;
  /** Derives the public identifiers through the historical import gate. */
  inspectMnemonic(mnemonic: string): OitPublic;
  /** Sign an approved author declaration over the exact canonical report from Galatea. */
  signAvatarAuthorship(
    mnemonic: string,
    challenge: AvatarAuthorshipChallenge,
    report: Uint8Array,
    context: AvatarSigningContext,
  ): Uint8Array;
}

export interface LoadOitOptions {
  /** Trusted WASM bytes. Omit in browsers to fetch the bundled asset. */
  wasm?: ArrayBuffer | Uint8Array;
}

export function loadOit(options?: LoadOitOptions): Promise<Oit>;
