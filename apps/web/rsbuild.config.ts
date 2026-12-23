import path from "node:path";
import { defineConfig } from "@rsbuild/core";
import { pluginReact } from "@rsbuild/plugin-react";
import { pluginPwa } from "#pwa";

export default defineConfig({
  plugins: [pluginReact(), pluginPwa({ serverPaths: ["/api", "/health", "/.well-known", "/v1"] })],
  html: {
    template: "./src/index.html",
    title: "Arke",
    favicon: "./src/assets/logo.svg",
    tags: [{ tag: "link", attrs: { rel: "manifest", href: "/manifest.webmanifest" } }],
    meta: {
      "theme-color-light": {
        name: "theme-color",
        content: "#f4f6f5",
        media: "(prefers-color-scheme: light)",
      },
      "theme-color-dark": {
        name: "theme-color",
        content: "#16181d",
        media: "(prefers-color-scheme: dark)",
      },
      description: "Protect and sign messages and files. Everything stays on your device.",
      referrer: "no-referrer",
    },
  },
  output: {
    // The page's content security policy allows files of this site only.
    dataUriLimit: 0,
  },
  server: {
    port: 4000,
  },
  resolve: {
    alias: {
      "@web": path.join(import.meta.dirname, "src"),
      "@wasm": path.join(import.meta.dirname, "../../packages/wasm/pkg"),
    },
  },
});
