import { execFileSync, spawn } from "node:child_process";
import { mkdirSync, writeFileSync } from "node:fs";
import { expect } from "@playwright/test";

const APP = process.env.ARKE_APP ?? "../../packages/native/target/debug/arke-desktop";
const SHOTS = process.env.ARKE_SCREENSHOTS ?? "test-results/linux";
const DRIVER = "http://127.0.0.1:4455";
/** The name of an element in the answers of a WebDriver. */
const ELEMENT = "element-6066-11e4-a52e-4f735466cecf";

async function ask(method: string, path: string, body?: unknown) {
  const response = await fetch(DRIVER + path, {
    method,
    body: body === undefined ? undefined : JSON.stringify(body),
  });
  const { value } = await response.json();
  if (!response.ok) throw Error(`${path}: ${value.error} ${value.message}`);
  return value;
}

/** WebKitGTK's own way to use an app like a person does. */
export async function startDriver() {
  const driver = spawn("WebKitWebDriver", ["--port=4455"], {
    env: { ...process.env, TAURI_WEBVIEW_AUTOMATION: "true" },
    stdio: "ignore",
  });
  await expect(() => ask("GET", "/status")).toPass({ timeout: 10_000 });
  return () => driver.kill();
}

/** Runs in the page. The last match is the one on top. */
const FIND = `
  const [kind, name] = arguments;
  const named = (element) =>
    [element.ariaLabel, element.innerText, element.labels?.[0]?.innerText]
      .some((text) => text?.trim().split("\\n")[0] === name);
  return [...document.querySelectorAll(kind)]
    .findLast((element) => element.checkVisibility() && !element.disabled && named(element));`;

/** Opens the app. */
export async function open() {
  const options = { "webkitgtk:browserOptions": { binary: APP, args: [] } };
  const { sessionId } = await ask("POST", "/session", { capabilities: { alwaysMatch: options } });
  const session = `/session/${sessionId}`;
  const run = (script: string, ...args: unknown[]) =>
    ask("POST", `${session}/execute/sync`, { script, args });
  async function find(kind: string, name: string): Promise<string> {
    let found: Record<string, string> | undefined;
    await expect(async () => {
      found = await run(FIND, kind, name);
      expect(found, `${kind} ${name}`).toBeTruthy();
    }).toPass({ timeout: 15_000 });
    return `${session}/element/${found?.[ELEMENT]}`;
  }
  const read = (): Promise<string> => run("return document.body.innerText");
  return {
    run,
    read,
    press: async (name: string) => ask("POST", `${await find("button, a", name)}/click`, {}),
    async fill(name: string, text: string) {
      const field = await find("input, textarea", name);
      await ask("POST", `${field}/clear`, {});
      await ask("POST", `${field}/value`, { text });
    },
    /** The driver answers the dialog that WebKit opens for a file, so it never shows. */
    attach: async (name: string, path: string) =>
      ask("POST", `${await find("[type=file]", name)}/value`, { text: path }),
    see: (text: string | RegExp) => expect.poll(read, { timeout: 20_000 }).toMatch(text),
    async shot(name: string) {
      mkdirSync(SHOTS, { recursive: true });
      const picture = await ask("GET", `${session}/screenshot`);
      writeFileSync(`${SHOTS}/${name}.png`, Buffer.from(picture, "base64"));
    },
    close: () => ask("DELETE", session),
  };
}

/** Types a path into the dialog of the system with this title. */
export function answerDialog(title: string, path: string) {
  const type = (...command: string[]) => execFileSync("xdotool", command, { timeout: 15_000 });
  type("search", "--sync", "--onlyvisible", "--name", `^${title}`, "windowfocus", "--sync");
  // A slash opens the field for a path, which loses letters until it is there.
  type("sleep", "0.3", "key", "slash", "sleep", "0.5", "key", "ctrl+a");
  type("type", "--delay", "20", path);
  // It completes the path with what is inside. Delete takes that away again.
  type("sleep", "0.5", "key", "Delete", "Return");
}
