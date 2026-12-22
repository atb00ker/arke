import type { KeyKind } from "@web/engine/worker";
import { createStore } from "@web/store";

/**
 * The public half of a key. The secret half is a file the person keeps: Arke never stores it.
 */
export type SavedKey = {
  publicKey: string;
  kind: KeyKind;
  name: string;
  owner: "me" | "other";
  checkCode: string;
  savedOn: string;
  /** When the digits were compared with the owner. */
  confirmedOn: string | null;
};

const TEXTS = ["publicKey", "name", "checkCode", "savedOn"] as const;

function isSavedKey(stored: unknown): stored is SavedKey {
  if (typeof stored !== "object" || stored === null) return false;
  const key = stored as Record<string, unknown>;
  return (
    TEXTS.every((field) => typeof key[field] === "string") &&
    (key.kind === "lock" || key.kind === "signer") &&
    (key.owner === "me" || key.owner === "other") &&
    (key.confirmedOn === null || typeof key.confirmedOn === "string")
  );
}

export const savedKeys = createStore<SavedKey[]>("arke.keys", (stored) =>
  Array.isArray(stored) ? stored.filter(isSavedKey) : []
);

export function findKey(publicKey: string): SavedKey | undefined {
  return savedKeys.get().find((key) => key.publicKey === publicKey);
}

export function saveKey(key: SavedKey): void {
  savedKeys.set([...savedKeys.get().filter((saved) => saved.publicKey !== key.publicKey), key]);
}

export function removeKey(publicKey: string): void {
  savedKeys.set(savedKeys.get().filter((key) => key.publicKey !== publicKey));
}

export function confirmKey(publicKey: string): void {
  savedKeys.set(
    savedKeys
      .get()
      .map((key) =>
        key.publicKey === publicKey ? { ...key, confirmedOn: new Date().toISOString() } : key
      )
  );
}

export function isConfirmed(key: SavedKey): boolean {
  return key.owner === "me" || key.confirmedOn !== null;
}

export function formatDate(date: string | Date): string {
  return new Date(date).toLocaleDateString(undefined, {
    day: "numeric",
    month: "short",
    year: "numeric",
  });
}
