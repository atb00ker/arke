import { defineConfig } from "@playwright/test";

// The system's Google Chrome, so that nobody downloads a browser. CHROME_PATH names another one.
const browser = process.env.CHROME_PATH
  ? { launchOptions: { executablePath: process.env.CHROME_PATH } }
  : { channel: "chrome" };

export default defineConfig({
  testDir: "e2e",
  fullyParallel: true,
  forbidOnly: Boolean(process.env.CI),
  reporter: process.env.CI ? [["list"], ["github"]] : "list",
  // Every step of a test may work on a password, which takes seconds on a slow machine.
  timeout: 90_000,
  expect: { timeout: 20_000 },
  webServer: { command: "node e2e/server.mjs", port: 4173, reuseExistingServer: false },
  use: {
    baseURL: "http://127.0.0.1:4173",
    permissions: ["clipboard-read", "clipboard-write"],
    trace: "retain-on-failure",
    ...browser,
  },
});
