import { readFileSync } from "node:fs";
import { initSync, parse, type TomlNode } from "toml_wasm";

// Node can't fetch a file: URL. Load the same WASM as the editor worker.
initSync({
  module: readFileSync(
    new URL("../toml_wasm/toml_wasm_bg.wasm", import.meta.url),
  ),
});

// The build and tests need plain settings, without the editor's source ranges.
export function parseSettings(text: string) {
  const { root, errors } = parse(text);
  if (errors.length) throw new Error(errors[0].message);
  return unpack(root);
}

function unpack({ value }: TomlNode): unknown {
  if (Array.isArray(value)) return value.map(unpack);
  if (typeof value === "bigint") return Number(value);
  if (typeof value !== "object") return value;
  if ("error" in value) throw new Error(value.error);
  if ("datetime" in value) {
    throw new Error(`Unexpected TOML ${value.datetime} in default settings.`);
  }
  return Object.fromEntries(
    value.entries.map(([key, , child]) => [key, unpack(child)]),
  );
}
