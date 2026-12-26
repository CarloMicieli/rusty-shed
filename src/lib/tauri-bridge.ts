type TauriAwareWindow = Window & { __TAURI_INTERNALS__?: unknown };

const hasBridge = () => (window as TauriAwareWindow).__TAURI_INTERNALS__ != null;

/** On Android the page can start before the bridge that carries the calls to Tauri */
export function mayLackTauriBridge(): boolean {
  return window.location.host === 'tauri.localhost' && !hasBridge();
}

/** Waits for the bridge, and tells whether it came in time */
export async function waitForTauriBridge(timeoutMs = 4_000, pollMs = 50): Promise<boolean> {
  const startedAt = Date.now();
  while (!hasBridge() && Date.now() - startedAt < timeoutMs) {
    await new Promise((resolve) => setTimeout(resolve, pollMs));
  }
  return hasBridge();
}
