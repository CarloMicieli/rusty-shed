import { goto } from '$app/navigation';
import type { BeforeNavigate } from '@sveltejs/kit';
import { getCurrentWindow } from '@tauri-apps/api/window';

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
  // The target of a navigation is already resolved
  else if (navigation.to) void goto(navigation.to.url);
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
