import lzstring from "lz-string";
import { downloadZip } from "shared";
import { fetchPlayground, savePlayground, type Playground } from "./api";

export type Settings = { [K: string]: any };

/**
 * Stringify a settings object to JSON.
 */
export function stringify(settings: Settings): string {
  return JSON.stringify(
    settings,
    (k, v) => {
      if (v instanceof Map) {
        return Object.fromEntries(v.entries());
      } else {
        return v;
      }
    },
    2,
  );
}

/**
 * Save the configuration and return a shareable URL.
 */
async function shareUrl(playground: Playground): Promise<string> {
  const id = await savePlayground(playground);
  return `${window.location.origin}/${encodeURIComponent(id)}`;
}

/**
 * Persist the configuration and copy a shareable URL to clipboard.
 */
export async function persist(playground: Playground): Promise<void> {
  const url = await shareUrl(playground);
  await navigator.clipboard.writeText(url);
}

/**
 * Persist the configuration and copy a markdown link to clipboard.
 */
export async function copyAsMarkdownLink(
  playground: Playground,
): Promise<void> {
  const url = await shareUrl(playground);
  await navigator.clipboard.writeText(`[Playground](${url})`);
}

/**
 * Persist the configuration and copy markdown with code to clipboard.
 */
export async function copyAsMarkdown(playground: Playground): Promise<void> {
  const { settingsSource, pythonSource } = playground;
  const [url, toml] = await Promise.all([
    shareUrl(playground),
    import("smol-toml"),
  ]);

  let settingsBlock: string;
  try {
    settingsBlock = `\`\`\`toml\n${toml.stringify(JSON.parse(settingsSource))}\n\`\`\``;
  } catch {
    settingsBlock = `\`\`\`json\n${settingsSource}\n\`\`\``;
  }

  await navigator.clipboard.writeText(
    `\`\`\`py
${pythonSource}
\`\`\`

${settingsBlock}

[Playground](${url})
`,
  );
}

export async function download({ pythonSource, settingsSource }: Playground) {
  const toml = await import("smol-toml");
  const files: Record<string, string> = { "main.py": pythonSource };
  try {
    files["ruff.toml"] = toml.stringify(JSON.parse(settingsSource));
  } catch {
    files["ruff.json"] = settingsSource;
  }
  await downloadZip(files, "ruff-playground");
}

/** Restore the configuration from a URL or local storage. */
export async function restore(): Promise<Playground | null> {
  // Legacy URLs, stored as encoded strings in the hash, like:
  //     https://play.ruff.rs/#eyJzZXR0aW5nc1NvdXJjZ...
  const hash = window.location.hash.slice(1);
  if (hash) {
    const value = lzstring.decompressFromEncodedURIComponent(hash)!;
    const [settingsSource, pythonSource] = value.split("$$$");
    return {
      settingsSource: settingsSource.replaceAll("$$$$$$", "$$$"),
      pythonSource,
    };
  }

  // URLs stored in the database, like:
  //     https://play.ruff.rs/1b9d6bcd-bbfd-4b2d-9b5d-ab8dfbbd4bed
  const id = window.location.pathname.slice(1);
  if (id) {
    const saved = await fetchPlayground(id);
    // Ruff and ty share a storage API. Only keep the files Ruff displays.
    if (
      typeof saved?.pythonSource !== "string" ||
      typeof saved.settingsSource !== "string"
    ) {
      return null;
    }
    return {
      pythonSource: saved.pythonSource,
      settingsSource: saved.settingsSource,
    };
  }

  const source = localStorage.getItem("source");
  if (source == null) return null;
  const [settingsSource, pythonSource] = JSON.parse(source);
  return { settingsSource, pythonSource };
}

export function persistLocal({ settingsSource, pythonSource }: Playground) {
  const totalLength = settingsSource.length + pythonSource.length;

  // Don't persist large files to local storage because they can exceed the local storage quota
  // The number here is picked rarely arbitrarily. Also note, JS uses UTF 16:
  // that means the limit here is strings larger than 1MB (because UTf 16 uses 2 bytes per character)
  if (totalLength > 500_000) {
    return;
  }

  localStorage.setItem(
    "source",
    JSON.stringify([settingsSource, pythonSource]),
  );
}
