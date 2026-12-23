import * as device from "@web/device";
import { run } from "@web/engine";
import type { KeyFile, Protection, Secret } from "@web/engine/worker";
import { openedName } from "@web/files";

/** What is worked on: a file in the memory of the browser, or a file or folder of the app. */
export type Subject = File | device.Chosen;

/** What comes out: something to save from the browser, or something the app has saved. */
export type Outcome = { blob: Blob; name: string; isFolder: boolean } | device.Done;

export function isFolder(subject: Subject): boolean {
  return "id" in subject && subject.isFolder;
}

/** Whether there is something to work on, and in the app a place for the result. */
export function isReady(subject: Subject | undefined): boolean {
  return subject !== undefined && !("id" in subject && subject.place === null);
}

export async function lockFile(subject: Subject, protection: Protection): Promise<Outcome> {
  if ("id" in subject) return device.lock(subject.id, placeOf(subject), protection);
  const blob = await run("protectFile", subject, protection);
  return { blob, name: `${subject.name}.age`, isFolder: false };
}

export function fileNeedsKeyFile(subject: Subject): Promise<boolean> {
  return "id" in subject ? device.needsKeyFile(subject.id) : run("fileNeedsKeyFile", subject);
}

export async function unlockFile(subject: Subject, secret: Secret): Promise<Outcome> {
  if ("id" in subject) return device.unlock(subject.id, placeOf(subject), secret);
  const blob = await run("openFile", subject, secret);
  return { blob, ...(await openedName(subject.name, blob)) };
}

/** Gives the signature. The app saves it as a file. */
export function signFile(
  subject: Subject,
  key: KeyFile,
  note: string
): Promise<string | device.Done> {
  return "id" in subject
    ? device.sign(subject.id, placeOf(subject), key, note)
    : run("sign", subject, key, note);
}

export function checkFile(subject: Subject, signature: string, signer: string): Promise<string> {
  return "id" in subject
    ? device.check(subject.id, signature, signer)
    : run("check", subject, signature, signer);
}

function placeOf({ place }: device.Chosen): number {
  if (!place) throw new Error("no place");
  return place.id;
}
