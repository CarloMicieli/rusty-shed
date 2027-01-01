/**
 * Whether the app runs on a phone or tablet.
 *
 * About the operating system, not the window size: for layout, use the viewport.
 */
export function isMobilePlatform(): boolean {
  return typeof navigator !== 'undefined' && /Android|iPhone|iPad/i.test(navigator.userAgent);
}

export function isAndroid(): boolean {
  return typeof navigator !== 'undefined' && /Android/i.test(navigator.userAgent);
}

/** Whether a key is pressed with `Ctrl` alone, or with `Cmd` alone on a Mac */
export function isShortcut(event: KeyboardEvent, key: string): boolean {
  const isMac = /Macintosh/i.test(navigator.userAgent);
  const [modifier, other] = isMac ? [event.metaKey, event.ctrlKey] : [event.ctrlKey, event.metaKey];
  return modifier && !other && !event.altKey && !event.shiftKey && event.key.toLowerCase() === key;
}
