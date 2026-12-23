import { execFileSync } from "node:child_process";
import { mkdirSync, writeFileSync } from "node:fs";
import { _android, type AndroidDevice, expect, type Page } from "@playwright/test";

const APP = "io.github.atb00ker.arke";
const SHOTS = process.env.ARKE_SCREENSHOTS ?? "test-results/android";

/** Everything outside of the page goes through `adb`. */
const adb = (...command: string[]) => execFileSync("adb", command, { timeout: 120_000 });
export const shell = (...command: string[]) => adb("shell", ...command).toString();

export const back = () => shell("input", "keyevent", "KEYCODE_BACK");

export function shot(name: string) {
  mkdirSync(SHOTS, { recursive: true });
  // The screen shows a page a moment after the page is ready.
  shell("sleep", "1");
  writeFileSync(`${SHOTS}/${name}.png`, adb("exec-out", "screencap", "-p"));
}

/** Installs the app and returns how to undo it. */
export function install() {
  shell("settings", "put", "global", "window_animation_scale", "0");
  adb("install", "-r", process.env.ARKE_APK ?? "");
  return () => adb("uninstall", APP);
}

let device: AndroidDevice | undefined;

/** Opens the app and returns its page. */
export async function open(): Promise<Page> {
  shell("am", "start", "-W", "-n", `${APP}/.MainActivity`);
  [device] = await _android.devices();
  if (!device) throw new Error("no emulator");
  const view = await device.webView({ pkg: APP });
  return view.page();
}

/** Taps something outside of the page, once it stands still. */
export async function tap(what: RegExp) {
  let bounds = "";
  await expect(() => {
    const screen = adb("exec-out", "uiautomator", "dump", "/dev/tty").toString();
    const before = bounds;
    const node = screen.match(/<node [^>]*>/g)?.find((node) => what.test(node));
    bounds = node?.match(/bounds="([^"]*)"/)?.[1] ?? "";
    expect(bounds, String(what)).toBeTruthy();
    expect(bounds, String(what)).toBe(before);
  }).toPass({ timeout: 60_000 });
  const [left = 0, top = 0, right = 0, bottom = 0] = (bounds.match(/\d+/g) ?? []).map(Number);
  shell("input", "tap", String((left + right) >> 1), String((top + bottom) >> 1));
}

/**
 * Allows the folder that Android's picker shows. The picker starts where it was last, which the
 * test sets by opening a folder in it once.
 */
export async function allowFolder() {
  await tap(/text="use this folder"/i);
  await tap(/text="allow"/i);
}
