import type { JSONSchema } from "vscode-json-languageservice";
import * as toml from "./toml";

/**
 * Each call to `send` in `tomlEditor.ts` creates a new `MessageChannel`.
 * The editor keeps `port1` and transfers `port2` to the worker, which replies
 * on `event.ports[0]`. Separate channels let the editor match replies to
 * requests without IDs, even when hover (B) finishes before validation (A).
 *
 * ```text
 * Editor                                             Worker
 *   │                                                   │
 *   ├── ["validate", text] + A.port2 ──────────────────►│
 *   ├── ["hover", text, 42] + B.port2 ─────────────────►│
 *   │                                                   │
 *   │ B.port1 ◄─────── { result: hover } ────── B.port2 │
 *   │ A.port1 ◄──── { result: diagnostics } ─── A.port2 │
 * ```
 */
export type Request =
  | ["configure", schema: JSONSchema]
  | ["validate", text: string]
  | ["complete" | "hover", text: string, offset: number];
export type Result<T extends Request> = Awaited<
  ReturnType<(typeof toml)[T[0]]>
>;

function run([method, input, offset]: Request) {
  if (method === "configure") return toml.configure(input);
  if (method === "validate") return toml.validate(input);
  return toml[method](input, offset);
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
