import { editor, MarkerSeverity, Range, Uri } from "monaco-editor";
import type { Span } from "toml_wasm";
import type { JSONSchema } from "vscode-json-languageservice";
import type { Request, Result } from "./toml.worker";
import TomlWorker from "./toml.worker?worker";

// Each request has its own reply port, so responses can arrive out of order.
function send<T extends Request>(worker: Worker, request: T) {
  const { port1, port2 } = new MessageChannel();
  return new Promise<Result<T>>((resolve, reject) => {
    // A worker whose script failed to load can't reply on the port.
    worker.addEventListener("error", reject, { once: true });
    port1.addEventListener("message", ({ data }) => {
      worker.removeEventListener("error", reject);
      if ("error" in data) reject(data.error);
      else resolve(data.result);
    });
    port1.start();
    worker.postMessage(request, [port2]);
  }).finally(() => port1.close());
}

async function startWorker(schema: JSONSchema) {
  const worker = new TomlWorker();
  await send(worker, ["configure", schema]);
  return worker;
}

function toRange(model: editor.ITextModel, { start, end }: Span) {
  return Range.fromPositions(
    model.getPositionAt(start),
    model.getPositionAt(end),
  );
}

export function configureToml(file: string, schema: JSONSchema) {
  const uri = Uri.file(file);
  let worker: Promise<Worker> | undefined;

  async function request<T extends Request>(
    model: editor.ITextModel,
    query: T,
  ) {
    const version = model.getVersionId();
    const cancelled = () =>
      model.isDisposed() ||
      model.getLanguageId() !== "toml" ||
      model.getVersionId() !== version;
    try {
      worker ??= startWorker(schema);
      const client = await worker;
      if (cancelled()) return;
      const response = await send(client, query);
      if (!cancelled()) return response;
    } catch (error) {
      // oxlint-disable-next-line no-console
      console.error("TOML worker failed.", error);
    }
  }

  async function validate(model: editor.ITextModel) {
    if (model.getLanguageId() !== "toml") return;
    const diagnostics = await request(model, ["validate", model.getValue()]);
    if (!diagnostics) return;
    const markers = diagnostics.map(({ message, range, warning }) => ({
      ...(range ? toRange(model, range) : model.getFullModelRange()),
      severity: warning ? MarkerSeverity.Warning : MarkerSeverity.Error,
      message,
    }));
    editor.setModelMarkers(model, "toml", markers);
  }

  function onModelCreated(model: editor.ITextModel) {
    if (model.uri.toString() !== uri.toString()) return;

    let timer: number;
    function clear() {
      window.clearTimeout(timer);
      editor.setModelMarkers(model, "toml", []);
    }
    model.onWillDispose(clear);
    model.onDidChangeLanguage(() => {
      clear();
      void validate(model);
    });
    model.onDidChangeContent(() => {
      window.clearTimeout(timer);
      timer = window.setTimeout(() => validate(model), 500);
    });
    void validate(model);
  }

  editor.onDidCreateModel(onModelCreated);
  editor.getModels().forEach(onModelCreated);
}
