import type { JSONSchema } from "vscode-json-languageservice";
import * as toml from "./toml";

export type Request =
  | ["configure", schema: JSONSchema]
  | ["validate", text: string]
  | ["complete", text: string, offset: number];
export type Result<T extends Request> = Awaited<
  ReturnType<(typeof toml)[T[0]]>
>;

function run([method, input, offset]: Request) {
  if (method === "configure") return toml.configure(input);
  if (method === "validate") return toml.validate(input);
  return toml.complete(input, offset);
}

self.addEventListener(
  "message",
  async ({ data, ports: [port] }: MessageEvent<Request>) => {
    try {
      port.postMessage({ result: await run(data) });
    } catch (error) {
      port.postMessage({ error });
    }
  },
);
