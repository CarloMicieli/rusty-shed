/**
 * Whether the app runs on a phone or tablet.
 *
 * About the operating system, not the window size: for layout, use the viewport.
 */
export function isMobilePlatform(): boolean {
  return typeof navigator !== 'undefined' && /Android|iPhone|iPad/i.test(navigator.userAgent);
}
