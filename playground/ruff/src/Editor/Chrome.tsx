import { editor, Uri } from "monaco-editor";
import ruffSchema from "../../../../ruff.schema.json";
import { useCallback, useMemo, useRef, useState, useEffect } from "react";
import { Header, useTheme, setupMonaco, downloadZip } from "shared";
import { configureToml } from "shared/tomlEditor";
import type { SettingsFile, SettingsFormat } from "./api";
import {
  copyAsMarkdown,
  copyAsMarkdownLink,
  persist,
  persistLocal,
  restore,
} from "./settings";
import { default as Editor, Source } from "./Editor";
import { loader } from "@monaco-editor/react";
import { DEFAULT_PYTHON_SOURCE } from "../constants";
import { default as initRuff, LogLevel, Workspace } from "ruff_wasm";

const DEFAULT_SETTINGS_FORMAT: SettingsFormat = "toml";
declare const RUFF_DEFAULT_SETTINGS: Record<SettingsFormat, string>;

function defaultSettings(settingsFormat: SettingsFormat): SettingsFile {
  return {
    settingsFormat,
    settingsSource: RUFF_DEFAULT_SETTINGS[settingsFormat],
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
  const [pythonSource, setPythonSource] = useState<null | string>(null);
  const [settings, setSettings] = useState<null | SettingsFile>(null);
  const settingsFormat = settings?.settingsFormat ?? DEFAULT_SETTINGS_FORMAT;
  const [revision, setRevision] = useState(0);
  const [ruffVersion, setRuffVersion] = useState<string | null>(null);

  const [theme, setTheme] = useTheme();

  const handleShare = useCallback(async () => {
    if (settings == null || pythonSource == null) {
      return;
    }
    await persist(settings, pythonSource);
  }, [pythonSource, settings]);

  const handleCopyMarkdownLink = useCallback(async () => {
    if (settings == null || pythonSource == null) {
      return;
    }
    await copyAsMarkdownLink(settings, pythonSource);
  }, [pythonSource, settings]);

  const handleCopyMarkdown = useCallback(async () => {
    if (settings == null || pythonSource == null) {
      return;
    }
    await copyAsMarkdown(settings, pythonSource);
  }, [pythonSource, settings]);

  const handleDownload = useCallback(async () => {
    if (settings == null || pythonSource == null) {
      return;
    }

    const file = settings.settingsFormat === "toml" ? "ruff.toml" : "ruff.json";
    await downloadZip(
      { "main.py": pythonSource, [file]: settings.settingsSource },
      "ruff-playground",
    );
  }, [pythonSource, settings]);

  if (initPromise.current == null) {
    initPromise.current = startPlayground()
      .then(({ sourceCode, settings, ruffVersion }) => {
        setPythonSource((current) => current ?? sourceCode);
        setSettings((current) => current ?? settings);
        setRuffVersion(ruffVersion);
        setRevision(1);
      })
      .catch((error) => {
        // oxlint-disable-next-line no-console
        console.error("Failed to initialize playground.", error);
      });
  }

  const handleSourceChanged = useCallback(
    (source: string) => {
      setPythonSource(source);
      setRevision((revision) => revision + 1);

      if (settings != null) {
        persistLocal({ pythonSource: source, ...settings });
      }
    },
    [settings],
  );

  const handleSettingsChanged = useCallback(
    (settingsSource: string) => {
      const settings = { settingsSource, settingsFormat };
      setSettings(settings);
      setRevision((revision) => revision + 1);

      if (pythonSource != null) {
        persistLocal({ pythonSource, ...settings });
      }
    },
    [pythonSource, settingsFormat],
  );

  const handleResetClicked = useCallback(() => {
    const pythonSource = DEFAULT_PYTHON_SOURCE;
    const settings = defaultSettings(settingsFormat);

    resetModel("main.py", pythonSource);
    resetModel(`ruff.${settingsFormat}`, settings.settingsSource);
    persistLocal({ pythonSource, ...settings });
    setPythonSource(pythonSource);
    setSettings(settings);
  }, [settingsFormat]);

  const source: Source | null = useMemo(() => {
    if (pythonSource == null || settings == null) {
      return null;
    }

    return { pythonSource, ...settings };
  }, [settings, pythonSource]);

  const handleKeyPress = (event: KeyboardEvent) => {
    // Swallow command-s or ctrl-s to prevent browser save.
    if (event.key === "s" && (event.ctrlKey || event.metaKey)) {
      event.preventDefault();
      event.stopPropagation();
    }
  };

  useEffect(() => {
    window.addEventListener("keydown", handleKeyPress);

    return () => window.removeEventListener("keydown", handleKeyPress);
  }, []);

  return (
    <main className="flex flex-col h-full bg-white dark:bg-ayu-background-dark">
      <Header
        theme={theme}
        tool="ruff"
        version={`v${ruffVersion}`}
        onChangeTheme={setTheme}
        edit={revision}
        onShare={handleShare}
        onCopyMarkdownLink={handleCopyMarkdownLink}
        onCopyMarkdown={handleCopyMarkdown}
        onDownload={handleDownload}
        onReset={handleResetClicked}
      />

      <div className="flex grow">
        {source != null && (
          <Editor
            theme={theme}
            source={source}
            onSettingsChanged={handleSettingsChanged}
            onSourceChanged={handleSourceChanged}
          />
        )}
      </div>
    </main>
  );
}

// Run once during startup. Initializes monaco, loads the wasm file, and restores the previous editor state.
async function startPlayground(): Promise<{
  sourceCode: string;
  settings: SettingsFile;
  ruffVersion: string;
}> {
  const ruff = await initRuff();

  if (import.meta.env.DEV) {
    ruff.initLogging(LogLevel.Debug);
  } else {
    ruff.initLogging(LogLevel.Info);
  }

  const monaco = await loader.init();

  setupMonaco(monaco, {
    uri: "https://raw.githubusercontent.com/astral-sh/ruff/main/ruff.schema.json",
    fileMatch: ["ruff.json"],
    schema: ruffSchema,
  });
  configureToml("ruff.toml", ruffSchema);

  const response = await restore();
  const [settings, pythonSource] = response ?? [
    defaultSettings(DEFAULT_SETTINGS_FORMAT),
    DEFAULT_PYTHON_SOURCE,
  ];

  return {
    sourceCode: pythonSource,
    settings,
    ruffVersion: Workspace.version(),
  };
}
