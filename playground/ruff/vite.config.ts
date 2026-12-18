import { readFileSync } from "node:fs";
import { defineConfig } from "vite";
import tailwindcss from "@tailwindcss/vite";
import react from "@vitejs/plugin-react";
import { parseSettings } from "shared/toml.node";

const defaultSettings = readFileSync(
  new URL("./src/defaultSettings.toml", import.meta.url),
  "utf8",
);

// https://vitejs.dev/config/
export default defineConfig({
  // Reset keeps the settings format of saved playgrounds.
  define: {
    RUFF_DEFAULT_SETTINGS: {
      toml: defaultSettings,
      json: JSON.stringify(parseSettings(defaultSettings), null, 2),
    },
  },
  plugins: [react(), tailwindcss()],
  optimizeDeps: { exclude: ["ruff_wasm", "toml_wasm"] },
});
