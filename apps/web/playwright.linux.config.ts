import { defineConfig } from "@playwright/test";

// The desktop app in its own window (`make desktop-test`).
export default defineConfig({
  testDir: "linux",
  forbidOnly: Boolean(process.env.CI),
  reporter: process.env.CI ? [["list"], ["github"]] : "list",
  timeout: 120_000,
  expect: { timeout: 20_000 },
});
