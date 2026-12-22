import { useSyncExternalStore } from "react";

/** A value this browser remembers, shared by all open tabs. */
export type Store<Value> = {
  use: () => Value;
  get: () => Value;
  set: (value: Value) => void;
};

/** `parse` gets whatever is stored, which an older version or another program may have written. */
export function createStore<Value>(key: string, parse: (stored: unknown) => Value): Store<Value> {
  const listeners = new Set<() => void>();
  let value = read();

  function read(): Value {
    try {
      return parse(JSON.parse(localStorage.getItem(key) ?? "null"));
    } catch {
      return parse(null);
    }
  }

  function notify() {
    for (const listener of listeners) listener();
  }

  window.addEventListener("storage", (event) => {
    if (event.key !== key && event.key !== null) return;
    value = read();
    notify();
  });

  const get = () => value;
  const subscribe = (listener: () => void) => {
    listeners.add(listener);
    return () => listeners.delete(listener);
  };

  return {
    get,
    use: () => useSyncExternalStore(subscribe, get),
    set: (next) => {
      value = next;
      try {
        localStorage.setItem(key, JSON.stringify(next));
      } catch {
        // Storage can be turned off or full. The value then lasts until the page is closed.
      }
      notify();
    },
  };
}
