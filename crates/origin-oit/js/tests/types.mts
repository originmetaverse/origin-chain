import { loadOit, OitError, type OitErrorCode, type OitPublic } from "@origin/oit";

const oit = await loadOit({ wasm: new Uint8Array() });
const result: OitPublic = oit.inspectMnemonic(oit.generateMnemonic());
const code: OitErrorCode = new OitError("invalid_mnemonic").code;
const bytes: Uint8Array[] = [result.birthDid, result.valueAccount];
const address: string = result.portalAddress;
void [code, bytes, address];

// @ts-expect-error The public API obtains its own entropy.
oit.generateMnemonic(new Uint8Array(32));
// @ts-expect-error A public result never exposes the mnemonic.
result.mnemonic;
