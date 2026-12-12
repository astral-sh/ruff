import { readFileSync } from "node:fs";
import { defineConfig } from "vite";
import tailwindcss from "@tailwindcss/vite";
import react from "@vitejs/plugin-react";
import { dirname, join } from "path";
import { fileURLToPath } from "url";
import { normalizePath } from "vite";
import { viteStaticCopy } from "vite-plugin-static-copy";
import { parseSettings } from "shared/toml.node";

const PYODIDE_EXCLUDE = [
  "!**/*.{md,html}",
  "!**/*.d.ts",
  "!**/*.whl",
  "!**/node_modules",
];

// Without a configuration file, ty needs these options before the first check.
const defaultSettings = readFileSync(
  new URL("./src/defaultSettings.toml", import.meta.url),
  "utf8",
);

// https://vitejs.dev/config/
export default defineConfig({
  define: { TY_DEFAULT_OPTIONS: parseSettings(defaultSettings) },
  plugins: [react(), tailwindcss(), viteStaticCopyPyodide()],
  optimizeDeps: { exclude: ["pyodide", "ty_wasm", "toml_wasm"] },
});

export function viteStaticCopyPyodide() {
  const pyodideDir = normalizePath(
    join(dirname(fileURLToPath(import.meta.resolve("pyodide"))), "*"),
  );
  return viteStaticCopy({
    targets: [
      {
        src: [pyodideDir, ...PYODIDE_EXCLUDE],
        dest: "assets",
        rename: { stripBase: true },
      },
    ],
  });
}
