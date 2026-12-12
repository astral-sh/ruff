const API_URL = import.meta.env.PROD
  ? "https://api.astral-1ad.workers.dev"
  : "http://localhost:8787";

export type SettingsFormat = "toml" | "json";

export type SettingsFile = {
  settingsSource: string;
  settingsFormat: SettingsFormat;
};

export type Playground = SettingsFile & {
  pythonSource: string;
};

/**
 * Fetch a playground by ID.
 */
export async function fetchPlayground(
  id: string,
): Promise<Record<string, unknown> | null> {
  const response = await fetch(`${API_URL}/${encodeURIComponent(id)}`);
  if (response.status === 404) return null;
  if (!response.ok) {
    throw new Error(`Failed to fetch playground ${id}: ${response.status}`);
  }
  return await response.json();
}

/**
 * Save a playground and return its ID.
 */
export async function savePlayground(playground: Playground): Promise<string> {
  const response = await fetch(API_URL, {
    method: "POST",
    body: JSON.stringify(playground),
  });
  if (!response.ok) {
    throw new Error(`Failed to save playground: ${response.status}`);
  }
  return await response.text();
}
