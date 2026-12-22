import path from "node:path";
import { defineConfig } from "@rsbuild/core";
import { pluginReact } from "@rsbuild/plugin-react";

export default defineConfig({
  plugins: [pluginReact()],
  html: {
    template: "./src/index.html",
    title: "Arke",
    favicon: "./src/assets/logo.svg",
    meta: {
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
