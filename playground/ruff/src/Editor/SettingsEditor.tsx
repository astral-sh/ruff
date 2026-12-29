import { useCallback } from "react";
import MonacoEditor from "@monaco-editor/react";
import type { Theme } from "shared";
import type { SettingsFormat } from "./api";

export default function SettingsEditor({
  visible,
  source,
  format,
  theme,
  onChange,
}: {
  visible: boolean;
  source: string;
  format: SettingsFormat;
  theme: Theme;
  onChange: (source: string) => void;
}) {
  const handleChange = useCallback(
    (value: string | undefined) => {
      onChange(value ?? "");
    },
    [onChange],
  );

  return (
    <MonacoEditor
      options={{
        readOnly: false,
        minimap: { enabled: false },
        fontSize: 14,
        roundedSelection: false,
        scrollBeyondLastLine: false,
        contextmenu: true,
      }}
      wrapperProps={visible ? {} : { style: { display: "none" } }}
      language={format}
      path={`ruff.${format}`}
      defaultValue={source}
      theme={theme === "light" ? "Ayu-Light" : "Ayu-Dark"}
      onChange={handleChange}
    />
  );
}
