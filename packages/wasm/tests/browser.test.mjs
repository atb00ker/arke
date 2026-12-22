// Runs the module built by `make wasm` the way a web page does, in Node.js.

import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { before, test } from "node:test";

import initialize, * as arke from "../pkg/arke_wasm.js";

const TEXT = "Meet me at noon 🗝";
const PASSWORD = "ocean-lamp-seven-gravel-tulip";

before(async () => {
  const module = await readFile(new URL("../pkg/arke_wasm_bg.wasm", import.meta.url));
  await initialize({ module_or_path: module });
});

const fails = (action, code) =>
  assert.throws(action, (error) => error instanceof Error && error.code === code);

test("protects and opens a text with a password", () => {
  const shared = arke.protectWithPassword(TEXT, PASSWORD, arke.Effort.Faster);
  assert.ok(!shared.includes("noon"));
  assert.equal(arke.needsKeyFile(shared), false);
  assert.equal(arke.openWithPassword(shared, PASSWORD), TEXT);
  fails(() => arke.openWithPassword(shared, `${PASSWORD}s`), "WRONG_PASSWORD");
  fails(() => arke.protectWithPassword(TEXT, "password"), "WEAK_PASSWORD");
  fails(() => arke.openWithPassword("hello", PASSWORD), "NOT_PROTECTED");
});

test("suggests strong passwords", () => {
  const password = arke.generatePassword();
  assert.equal(password.split("-").length, 7);
  assert.notEqual(password, arke.generatePassword());
  assert.equal(arke.isStrongPassword(password), true);
  assert.equal(arke.isStrongPassword("password1"), false);
});

test("protects and opens a text with a key file", () => {
  const sam = arke.generateKeyFile(PASSWORD);
  const eve = arke.generateKeyFile();
  const shared = arke.protectWithLocks(TEXT, [sam.public]);
  assert.equal(arke.needsKeyFile(shared), true);
  assert.equal(arke.openWithKeyFile(shared, sam.secret, PASSWORD), TEXT);
  assert.equal(arke.lockCheckCode(sam.public), sam.checkCode);
  fails(() => arke.openWithKeyFile(shared, sam.secret), "PASSWORD_NEEDED");
  fails(() => arke.openWithKeyFile(shared, eve.secret), "WRONG_KEY_FILE");
  fails(() => arke.protectWithLocks(TEXT, []), "LOCK_NEEDED");
});

test("signs and checks a text", () => {
  const sam = arke.generateSigningKey();
  const signature = arke.signText(TEXT, sam.secret, undefined, "2026-12-22");
  assert.equal(arke.checkText(TEXT, signature, sam.public), "2026-12-22");
  assert.equal(arke.signerCheckCode(sam.public), sam.checkCode);
  fails(() => arke.checkText("Meet me at one", signature, sam.public), "CHANGED");
  fails(
    () => arke.checkText(TEXT, signature, arke.generateSigningKey().public),
    "WRONG_SIGNER"
  );
});
