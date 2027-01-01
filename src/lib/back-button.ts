import { exit, onBackButtonPress } from '@tauri-apps/api/app';
import { isAndroid } from '#lib/platform.ts';
import { log } from '#lib/tauri-logger.ts';

const LAYERS = '[role="dialog"], [role="alertdialog"], [role="menu"], [role="listbox"]';

/**
 * Closes the dialog, the drawer or the menu that is on top, as Escape does. Returns whether there
 * was one: it may stay open, for example to ask about unsaved changes.
 */
function closeTopLayer(): boolean {
  const top = [...document.querySelectorAll<HTMLElement>(LAYERS)].at(-1);
  if (!top) return false;
  const focused = document.activeElement;
  const target = focused && focused !== document.body ? focused : top;
  target.dispatchEvent(
    new KeyboardEvent('keydown', { key: 'Escape', bubbles: true, cancelable: true })
  );
  return true;
}

/**
 * Makes the Back button of Android close what is open over the page. Otherwise it goes to the page
 * before, or leaves the app. Returns the function that stops it.
 */
export function handleBackButton(): () => void {
  if (!isAndroid()) return () => {};
  const listener = onBackButtonPress(({ canGoBack }) => {
    if (closeTopLayer()) return;
    if (canGoBack) history.back();
    else void exit();
  });
  // Without it, the button goes to the page before in any case
  listener.catch((error) => log.warn(`The Back button is not handled: ${String(error)}`));
  return () => void listener.then((active) => active.unregister()).catch(() => {});
}
