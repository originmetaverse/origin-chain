import { loadOit, OitError, type OitErrorCode, type OitPublic, type AvatarAuthorshipChallenge, type AvatarSigningContext } from "@origin/oit";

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

declare const challenge: AvatarAuthorshipChallenge;
declare const context: AvatarSigningContext;
const signature: Uint8Array = oit.signAvatarAuthorship("", challenge, new Uint8Array(), context);
void signature;
// @ts-expect-error The report must retain the original bytes.
oit.signAvatarAuthorship("", challenge, "{ \"formato\": 1 }", context);
