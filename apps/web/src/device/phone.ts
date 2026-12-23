import { invoke } from "@tauri-apps/api/core";

declare global {
  interface Window {
    /** The phone's back button. Answers false when the app is at its start. */
    arkeBack?: () => boolean;
  }
}

/** Connects the page with what only a phone has: a back button, and bars around the page. */
export function startPhone(): void {
  window.arkeBack = () => {
    const dialog = document.querySelector<HTMLDialogElement>("dialog[open]");
    if (dialog) dialog.close();
    else if (window.location.pathname !== "/") window.history.back();
    else return false;
    return true;
  };
  window.matchMedia("(prefers-color-scheme: dark)").addEventListener("change", paintBars);
  paintBars();
}

/** Gives the bars of the phone the color of the page. */
export function paintBars(): void {
  const [red = 0, green = 0, blue = 0] = (
    getComputedStyle(document.body).backgroundColor.match(/\d+/g) ?? []
  ).map(Number);
  const color = `#${[red, green, blue].map((part) => part.toString(16).padStart(2, "0")).join("")}`;
  // A phone that does not do it shows bars in another color, which needs no message.
  invoke("plugin:device|paint", { color, dark: red + green + blue < 384 }).catch(() => {});
}
