import { SvelteMap } from 'svelte/reactivity';

/**
 * Image Blob URL Cache
 *
 * Module-level singleton that survives component unmount/remount cycles.
 * Avoids redundant Tauri IPC calls and file-system reads when a virtual-scrolled
 * card or a table row scrolls back into view.
 *
 * Keys are the ids of railway models, tracks, scenery products or publications; values are
 * blob: URLs created via URL.createObjectURL().
 * Entries are dropped when a photo is replaced or deleted. URLs are never revoked — the collection is bounded in size and the app
 * session is short-lived (Tauri desktop), so the memory trade-off is fine.
 */
const blobCache = new Map<string, string>();

/** How many times each photo has changed, so that what shows it can load it again */
const versions = new SvelteMap<string, number>();

export function getCachedImage(id: string): string | undefined {
  return blobCache.get(id);
}

export function setCachedImage(id: string, url: string): void {
  blobCache.set(id, url);
}

export function clearCachedImage(id: string): void {
  blobCache.delete(id);
  versions.set(id, imageVersion(id) + 1);
}

/** Reactive: changes whenever the photo is replaced or deleted. */
export function imageVersion(id: string): number {
  return versions.get(id) ?? 0;
}
