import lzstring from "lz-string";
import {
  fetchPlayground,
  savePlayground,
  type Playground,
  type SettingsFile,
} from "./api";

/**
 * Save the configuration and return a shareable URL.
 */
async function shareUrl(
  settings: SettingsFile,
  pythonSource: string,
): Promise<string> {
  const id = await savePlayground({ ...settings, pythonSource });
  return `${window.location.origin}/${encodeURIComponent(id)}`;
}

/**
 * Persist the configuration and copy a shareable URL to clipboard.
 */
export async function persist(
  settings: SettingsFile,
  pythonSource: string,
): Promise<void> {
  const url = await shareUrl(settings, pythonSource);
  await navigator.clipboard.writeText(url);
}

/**
 * Persist the configuration and copy a markdown link to clipboard.
 */
export async function copyAsMarkdownLink(
  settings: SettingsFile,
  pythonSource: string,
): Promise<void> {
  const url = await shareUrl(settings, pythonSource);
  await navigator.clipboard.writeText(`[Playground](${url})`);
}

/**
 * Persist the configuration and copy markdown with code to clipboard.
 */
export async function copyAsMarkdown(
  settings: SettingsFile,
  pythonSource: string,
): Promise<void> {
  const url = await shareUrl(settings, pythonSource);
  await navigator.clipboard.writeText(
    `\`\`\`py
${pythonSource}
\`\`\`

\`\`\`${settings.settingsFormat}
${settings.settingsSource}
\`\`\`

[Playground](${url})
`,
  );
}

/**
 * Restore the configuration from a URL or local storage.
 */
export async function restore(): Promise<[SettingsFile, string] | null> {
  // Legacy URLs, stored as encoded strings in the hash, like:
  //     https://play.ruff.rs/#eyJzZXR0aW5nc1NvdXJjZ...
  const hash = window.location.hash.slice(1);
  if (hash) {
    const value = lzstring.decompressFromEncodedURIComponent(hash)!;
    const [settingsSource, pythonSource] = value.split("$$$");
    return [
      {
        settingsSource: settingsSource.replaceAll("$$$$$$", "$$$"),
        settingsFormat: "json",
      },
      pythonSource,
    ];
  }

  // URLs stored in the database, like:
  //     https://play.ruff.rs/1b9d6bcd-bbfd-4b2d-9b5d-ab8dfbbd4bed
  const id = window.location.pathname.slice(1);
  const saved = id ? await fetchPlayground(id) : restoreLocal();

  // Ruff and ty share a storage API. Only keep the files Ruff displays.
  if (
    typeof saved?.pythonSource !== "string" ||
    typeof saved.settingsSource !== "string"
  ) {
    return null;
  }

  // Older playgrounds contain JSON and omit the format.
  return [
    {
      settingsSource: saved.settingsSource,
      settingsFormat: saved.settingsFormat === "toml" ? "toml" : "json",
    },
    saved.pythonSource,
  ];
}

function restoreLocal(): Record<string, unknown> | null {
  const source = localStorage.getItem("source");
  if (source == null) return null;

  const saved = JSON.parse(source);
  // Older versions stored a tuple of JSON settings and Python source.
  if (Array.isArray(saved)) {
    const [settingsSource, pythonSource] = saved;
    return { settingsSource, pythonSource };
  }
  return saved;
}

export function persistLocal(playground: Playground) {
  const { settingsSource, pythonSource } = playground;
  const totalLength = settingsSource.length + pythonSource.length;

  // Don't persist large files to local storage because they can exceed the local storage quota
  // The number here is picked rarely arbitrarily. Also note, JS uses UTF 16:
  // that means the limit here is strings larger than 1MB (because UTf 16 uses 2 bytes per character)
  if (totalLength > 500_000) {
    return;
  }

  localStorage.setItem("source", JSON.stringify(playground));
}
