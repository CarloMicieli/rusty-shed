import { goto, type BeforeNavigate } from '$app/navigation';
import { getCurrentWindow } from '@tauri-apps/api/window';
import { mayLackTauriBridge, waitForTauriBridge } from '#lib/tauri-bridge.ts';
import { log } from '#lib/tauri-logger.ts';

/** Something that leaving the page would lose, such as a form being filled in */
export interface NavigationGuard {
  hasChanges: () => boolean;
  /** Asks what to do with the changes. `leave` opens the requested page, or closes the window. */
  ask: (leave: () => void) => void;
}

/** The guards in place, the one on top last */
const guards: NavigationGuard[] = [];

/** Puts a guard in place and returns the function that removes it */
export function guardNavigation(guard: NavigationGuard): () => void {
  guards.push(guard);
  return () => {
    const index = guards.indexOf(guard);
    if (index >= 0) guards.splice(index, 1);
  };
}

function repeat(navigation: BeforeNavigate) {
  if (navigation.type === 'popstate') history.go(navigation.delta);
  else // The target of a navigation is already resolved
  if (navigation.to) void goto(navigation.to.url);
}

/** Asks about the changes that would be lost, if any. Returns whether there are some. */
function askAboutChanges(leave: () => void): boolean {
  const guard = guards.findLast((candidate) => candidate.hasChanges());
  guard?.ask(leave);
  return guard !== undefined;
}

/**
 * Stops a navigation that would lose changes, and asks about them. Going on repeats the
 * navigation, so the changes must be gone by then. Returns whether it was stopped.
 */
export function holdNavigation(navigation: BeforeNavigate): boolean {
  // The page can't ask anything while it is being unloaded
  if (navigation.willUnload) return false;
  if (!askAboutChanges(() => repeat(navigation))) return false;
  navigation.cancel();
  return true;
}

/**
 * Keeps the window open when closing it would lose changes, and asks about them. Going on asks to
 * close it again, so that every guard has its say. Returns the function that stops listening.
 */
export function holdWindowClose(): Promise<() => void> {
  const appWindow = getCurrentWindow();
  return appWindow.onCloseRequested((event) => {
    if (askAboutChanges(() => void appWindow.close())) event.preventDefault();
  });
}

/** Holds the window from now on, also when Tauri isn't ready yet. Returns the function that stops. */
export function guardWindowClose(): () => void {
  let stopped = false;
  let stop: (() => void) | undefined;

  void (async () => {
    try {
      if (mayLackTauriBridge()) await waitForTauriBridge();
      stop = await holdWindowClose();
      if (stopped) stop();
    } catch (error) {
      // Without it, the window closes as usual
      log.warn(`Unsaved changes are not checked when the window closes: ${String(error)}`);
    }
  })();

  return () => {
    stopped = true;
    stop?.();
  };
}
