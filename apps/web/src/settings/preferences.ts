import { isPhone } from "@web/device";
import { paintBars } from "@web/device/phone";
import type { Effort } from "@web/engine/worker";
import { createStore } from "@web/store";

export const THEMES = ["system", "light", "dark"] as const;
export type Theme = (typeof THEMES)[number];

export const EFFORTS = ["faster", "balanced", "stronger"] as const satisfies readonly Effort[];

export type Preferences = { theme: Theme; effort: Effort };

export const preferences = createStore<Preferences>("arke.preferences", (stored) => {
  const saved = (stored ?? {}) as Record<string, unknown>;
  return {
    theme: THEMES.find((theme) => theme === saved.theme) ?? "system",
    effort: EFFORTS.find((effort) => effort === saved.effort) ?? "balanced",
  };
});

export function applyTheme(theme: Theme): void {
  document.documentElement.style.colorScheme = theme === "system" ? "light dark" : theme;
}

export function choosePreferences(changed: Partial<Preferences>): void {
  const next = { ...preferences.get(), ...changed };
  preferences.set(next);
  applyTheme(next.theme);
  if (isPhone) paintBars();
}
