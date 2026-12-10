import { editor, Uri } from "monaco-editor";
import { loader } from "@monaco-editor/react";
import { useRef, useState } from "react";
import { default as initRuff, LogLevel, Workspace } from "ruff_wasm";
import { Header, useTheme, setupMonaco } from "shared";
import { DEFAULT_PYTHON_SOURCE } from "../constants";
import ruffSchema from "../../../../ruff.schema.json";
import type { Playground } from "./api";
import Editor from "./Editor";
import {
  copyAsMarkdown,
  copyAsMarkdownLink,
  download,
  persist,
  persistLocal,
  restore,
  stringify,
} from "./settings";

function defaultPlayground(): Playground {
  return {
    pythonSource: DEFAULT_PYTHON_SOURCE,
    settingsSource: stringify(Workspace.defaultSettings()),
  };
}

// Apply Reset as a single undoable edit to each open model.
function resetModel(path: string, text: string) {
  const model = editor.getModel(Uri.parse(path));
  if (!model || model.getValue() === text) return;
  model.pushStackElement();
  model.pushEditOperations(
    null,
    [{ range: model.getFullModelRange(), text }],
    () => null,
  );
  model.pushStackElement();
}

export default function Chrome() {
  const initPromise = useRef<null | Promise<void>>(null);
  const [source, setSource] = useState<Playground | null>(null);
  const [ruffVersion, setRuffVersion] = useState<string | null>(null);
  const [revision, setRevision] = useState(0);
  const [theme, setTheme] = useTheme();

  if (initPromise.current == null) {
    initPromise.current = startPlayground()
      .then(async (version) => {
        setRuffVersion(version);
        const saved = await restore();
        // Reset may have initialized the editors while the shared link was loading.
        setSource((current) => current ?? saved ?? defaultPlayground());
        setRevision(1);
      })
      .catch((error) => {
        // oxlint-disable-next-line no-console
        console.error("Failed to initialize playground.", error);
      });
  }

  function handleChange(source: Playground) {
    setSource(source);
    setRevision((revision) => revision + 1);
    persistLocal(source);
  }

  function handleReset() {
    const starter = defaultPlayground();
    resetModel("main.py", starter.pythonSource);
    resetModel("ruff.json", starter.settingsSource);
    handleChange(starter);
  }

  function withSource(action: (source: Playground) => Promise<void>) {
    return async () => {
      if (source) await action(source);
    };
  }

  return (
    <main className="flex flex-col h-full bg-white dark:bg-ayu-background-dark">
      <Header
        theme={theme}
        tool="ruff"
        version={ruffVersion && `v${ruffVersion}`}
        onChangeTheme={setTheme}
        edit={revision}
        onShare={withSource(persist)}
        onCopyMarkdownLink={withSource(copyAsMarkdownLink)}
        onCopyMarkdown={withSource(copyAsMarkdown)}
        onDownload={withSource(download)}
        onReset={ruffVersion ? handleReset : undefined}
      />

      <div className="flex grow">
        {source != null && (
          <Editor
            theme={theme}
            source={source}
            onSourceChanged={(pythonSource) =>
              handleChange({ ...source, pythonSource })
            }
            onSettingsChanged={(settingsSource) =>
              handleChange({ ...source, settingsSource })
            }
          />
        )}
      </div>
    </main>
  );
}

async function startPlayground(): Promise<string> {
  const ruff = await initRuff();
  ruff.initLogging(import.meta.env.DEV ? LogLevel.Debug : LogLevel.Info);

  const monaco = await loader.init();
  setupMonaco(monaco, {
    uri: "https://raw.githubusercontent.com/astral-sh/ruff/main/ruff.schema.json",
    fileMatch: ["ruff.json"],
    schema: ruffSchema,
  });

  return Workspace.version();
}
