import { goto } from '$app/navigation';

/**
 * Whether the user came from another page. The window only ever shows the app, so an earlier entry
 * of its history is always one of our pages.
 */
export function canGoBack(): boolean {
  return history.length > 1;
}

/** Returns to the page the user came from, or opens the already resolved `fallback` without one */
export async function goBack(fallback: string): Promise<void> {
  if (canGoBack()) history.back();
  else await goto(fallback, { replace: true });
}
