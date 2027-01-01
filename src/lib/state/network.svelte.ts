import { on } from 'svelte/events';
import { createSubscriber } from 'svelte/reactivity';
import { isAndroid } from '#lib/platform.ts';
import { hasNetworkAccess, openNetworkSettings } from '#lib/services/app-shell.ts';

/** Whether Android blocks the app, which the webview doesn't know: it says that it is online */
let isBlocked = false;
let lastCheck = 0;

const subscribe = createSubscriber((update) => {
  async function check() {
    if (!isAndroid()) return;
    const current = ++lastCheck;
    const access = await hasNetworkAccess();
    if (current !== lastCheck) return;
    isBlocked = access.ok && !access.data;
    update();
  }
  function refresh() {
    update();
    void check();
  }

  void check();
  const stops = [
    on(window, 'online', refresh),
    on(window, 'offline', refresh),
    // The user may be back from the settings of Android
    on(document, 'visibilitychange', refresh)
  ];
  return () => stops.forEach((stop) => stop());
});

/**
 * Whether Android keeps the app off the network: the device is not connected, or the app may not
 * use the connection. Always false on desktop, where the answer of the webview is not reliable.
 */
export function lacksNetworkAccess(): boolean {
  subscribe();
  return isAndroid() && (!navigator.onLine || isBlocked);
}

/** Opens the settings of Android that give the app access. Returns whether they are open. */
export async function openNetworkAccessSettings(): Promise<boolean> {
  return (await openNetworkSettings()).ok;
}
