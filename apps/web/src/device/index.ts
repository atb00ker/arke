import { invoke, isTauri } from "@tauri-apps/api/core";
import { EngineError } from "@web/engine";
import type { KeyFile, Protection, Secret } from "@web/engine/worker";

/** Whether the page runs in the desktop or Android app, which reach files and whole folders. */
export const isApp = isTauri();
export const isPhone = isApp && /android/i.test(navigator.userAgent);

/** A folder that results go into. */
export type Place = { id: number; name: string };

/** A file or folder the person chose. The page gets a number for it, never its path. */
export type Chosen = {
  id: number;
  name: string;
  isFolder: boolean;
  files: number;
  size: number;
  place: Place | null;
};

/** What the app made and saved. */
export type Done = {
  made: number;
  name: string;
  place: string;
  isFolder: boolean;
  skipped: string[];
};

/** Calls a command of `packages/native`. */
async function call<Answer>(command: string, input?: Record<string, unknown>): Promise<Answer> {
  try {
    return await invoke<Answer>(`plugin:device|${command}`, input);
  } catch (error) {
    const { code, message } = (error ?? {}) as { code?: string; message?: string };
    throw new EngineError(message ?? "This did not work. Nothing was changed. Try again.", code);
  }
}

/** Nothing comes back when the person closes the dialog of the system. */
export const chooseFile = () => call<Chosen | null>("choose_file");
export const chooseFolder = () => call<Chosen | null>("choose_folder");
export const choosePlace = () => call<Place | null>("choose_place");

export const needsKeyFile = (document: number) => call<boolean>("needs_key_file", { document });

export const lock = (document: number, place: number, protection: Protection) =>
  call<Done>("lock", { document, place, protection });

export const unlock = (document: number, place: number, secret: Secret) =>
  call<Done>("unlock", { document, place, secret });

export const sign = (document: number, place: number, key: KeyFile, note: string) =>
  call<Done>("sign", { document, place, key, note });

export const check = (document: number, signature: string, signer: string) =>
  call<string>("check", { document, signature, signer });

export const saveText = (name: string, text: string) =>
  call<Done | null>("save_text", { name, text });

/** Shows it in the file manager. A phone offers to send it instead. */
export const show = ({ made }: Done) => call<void>("show", { made });
