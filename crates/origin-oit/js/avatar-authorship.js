const encoder = new TextEncoder();
const decoder = new TextDecoder("utf-8", { fatal: true, ignoreBOM: true });

function canonical(value) {
  if (typeof value === "string" && /\p{Surrogate}/u.test(value)) {
    throw new TypeError("Invalid Unicode");
  }
  if (Array.isArray(value)) return "[" + value.map(canonical).join(",") + "]";
  if (value !== null && typeof value === "object") {
    return "{" + Object.keys(value).sort().map((key) =>
      canonical(key) + ":" + canonical(value[key]),
    ).join(",") + "}";
  }
  return JSON.stringify(value);
}

function reportIsCanonical(report) {
  try {
    const text = decoder.decode(report);
    const value = JSON.parse(text);
    return value?.formato === 1 &&
      value.cuerpo !== null && typeof value.cuerpo === "object" && !Array.isArray(value.cuerpo) &&
      canonical(value) === text;
  } catch {
    return false;
  }
}

function hex32(value) {
  if (typeof value !== "string" || !/^[0-9a-f]{64}$/.test(value)) throw new TypeError("Expected 32 bytes in lowercase hex");
  return Array.from({ length: 32 }, (_, i) => Number.parseInt(value.slice(2 * i, 2 * i + 2), 16));
}

function seconds(value) {
  if (!Number.isSafeInteger(value) || value < 0) throw new TypeError("Expected an unsigned safe integer");
  return value;
}

function origin(value) {
  if (typeof value !== "string" || !value.startsWith("https://") || new URL(value).origin !== value) {
    throw new TypeError("Expected a serialized HTTPS origin");
  }
  return value;
}

const authority = (value) => [hex32(value.did), hex32(value.signer), seconds(value.generation)];

export function avatarInput(mnemonic, challenge, report, context, ErrorType) {
  if (typeof mnemonic !== "string") throw new TypeError("OIT mnemonic must be a string");
  if (!(report instanceof Uint8Array) || !report.byteLength || report.byteLength > 4096) {
    throw new ErrorType("avatar_report_format");
  }
  const reportSnapshot = new Uint8Array(report);
  if (!reportIsCanonical(reportSnapshot)) throw new ErrorType("avatar_report_format");
  if (challenge?.v !== 1 || challenge.format !== 1) throw new ErrorType("avatar_report_format");
  let metadata;
  try {
    metadata = encoder.encode(JSON.stringify([
      [origin(challenge.aud), hex32(challenge.nonce), seconds(challenge.iat), seconds(challenge.exp),
        authority(challenge), hex32(challenge.avatar_hash), challenge.format],
      [origin(context.approvedOrigin), seconds(context.now), authority(context.authority)],
    ]));
  } catch {
    throw new ErrorType("invalid_avatar_request");
  }
  if (metadata.byteLength > 2048 || mnemonic.length > 1024) throw new ErrorType("invalid_avatar_request");

  const phrase = encoder.encode(mnemonic);
  try {
    if (phrase.byteLength > 1024) throw new ErrorType("invalid_avatar_request");
    const input = new Uint8Array(4 + metadata.length + phrase.length + reportSnapshot.length);
    const view = new DataView(input.buffer);
    view.setUint16(0, metadata.length, true);
    view.setUint16(2, phrase.length, true);
    input.set(metadata, 4);
    input.set(phrase, 4 + metadata.length);
    input.set(reportSnapshot, 4 + metadata.length + phrase.length);
    return input;
  } finally {
    phrase.fill(0);
  }
}
