// Runs the library away from the page, which would freeze while a password is worked on. The page
// starts a worker for each call and ends it afterwards, so that no secret stays in its memory.

import initialize, * as arke from "@wasm/arke_wasm";

export type Effort = "faster" | "balanced" | "stronger";
export type KeyKind = "lock" | "signer";
export type Protection = { password: string; effort: Effort } | { locks: string[] };
export type KeyFile = { text: string; password: string | undefined };
export type Secret = { password: string } | { keyFile: KeyFile };
export type NewKey = { secret: string; publicKey: string; checkCode: string };
export type PublicKey = { kind: KeyKind; checkCode: string };

const EFFORTS: Record<Effort, arke.Effort> = {
  faster: arke.Effort.Faster,
  balanced: arke.Effort.Balanced,
  stronger: arke.Effort.Stronger,
};

/** Enough for the beginning of a protected file with hundreds of locks. */
const START_SIZE = 1024 * 1024;

const actions = {
  generatePassword: () => arke.generatePassword(),

  isStrongPassword: (password: string) => arke.isStrongPassword(password),

  protectText: (text: string, protection: Protection) =>
    "locks" in protection
      ? arke.protectWithLocks(text, protection.locks)
      : arke.protectWithPassword(text, protection.password, EFFORTS[protection.effort]),

  protectFile: async (file: Blob, protection: Protection) => {
    const content = await bytes(file);
    return new Blob([
      "locks" in protection
        ? owned(arke.protectFileWithLocks(content, protection.locks))
        : owned(
            arke.protectFileWithPassword(content, protection.password, EFFORTS[protection.effort])
          ),
    ]);
  },

  textNeedsKeyFile: (text: string) => arke.needsKeyFile(text),

  fileNeedsKeyFile: async (file: Blob) =>
    arke.fileNeedsKeyFile(await bytes(file.slice(0, START_SIZE))),

  openText: (text: string, secret: Secret) =>
    "keyFile" in secret
      ? arke.openWithKeyFile(text, secret.keyFile.text, secret.keyFile.password)
      : arke.openWithPassword(text, secret.password),

  openFile: async (file: Blob, secret: Secret) => {
    const content = await bytes(file);
    return new Blob([
      "keyFile" in secret
        ? owned(arke.openFileWithKeyFile(content, secret.keyFile.text, secret.keyFile.password))
        : owned(arke.openFileWithPassword(content, secret.password)),
    ]);
  },

  /** Whether a key file or signing key was saved with a password. */
  keyNeedsPassword: (text: string) => {
    try {
      arke.needsKeyFile(text);
      return true;
    } catch (error) {
      if (codeOf(error) === "NOT_PROTECTED") return false;
      throw error;
    }
  },

  generateKey: (kind: KeyKind, password: string | undefined): NewKey => {
    const pair =
      kind === "lock" ? arke.generateKeyFile(password) : arke.generateSigningKey(password);
    return { secret: pair.secret, publicKey: pair.public, checkCode: pair.checkCode };
  },

  readPublicKey: (text: string): PublicKey => {
    try {
      return { kind: "lock", checkCode: arke.lockCheckCode(text) };
    } catch {
      try {
        return { kind: "signer", checkCode: arke.signerCheckCode(text) };
      } catch {
        throw Object.assign(
          new Error("This is not a lock or a public signing key. Ask for the file ending in .pub."),
          { code: "NOT_PUBLIC_KEY" }
        );
      }
    }
  },

  sign: async (content: Blob, key: KeyFile, note: string) =>
    arke.sign(await bytes(content), key.text, key.password, note),

  check: async (content: Blob, signature: string, signer: string) =>
    arke.check(await bytes(content), signature, signer),
};

export type Actions = typeof actions;
export type Call = { module: WebAssembly.Module; name: keyof Actions; input: unknown[] };
export type Answer =
  { ok: true; value: unknown } | { ok: false; code: string | undefined; message: string };

async function bytes(blob: Blob): Promise<Uint8Array> {
  return new Uint8Array(await blob.arrayBuffer());
}

/** The library returns its own copy, never shared memory, which its types leave open. */
function owned(content: Uint8Array): Uint8Array<ArrayBuffer> {
  return content as Uint8Array<ArrayBuffer>;
}

function codeOf(error: unknown): string | undefined {
  return error instanceof Error && "code" in error && typeof error.code === "string"
    ? error.code
    : undefined;
}

async function answer({ module, name, input }: Call): Promise<Answer> {
  try {
    await initialize({ module_or_path: module });
    const action = actions[name] as (...input: unknown[]) => unknown;
    return { ok: true, value: await action(...input) };
  } catch (error) {
    return {
      ok: false,
      code: codeOf(error),
      message: error instanceof Error ? error.message : String(error),
    };
  }
}

self.onmessage = async (event: MessageEvent<Call>) => {
  self.postMessage(await answer(event.data));
};
