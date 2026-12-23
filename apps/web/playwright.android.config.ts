import { defineConfig } from "@playwright/test";

// The Android app on an emulator (apps/apk/README.md).
export default defineConfig({
  testDir: "android",
  forbidOnly: Boolean(process.env.CI),
  reporter: process.env.CI ? [["list"], ["github"]] : "list",
  timeout: 420_000,
  expect: { timeout: 30_000 },
});
