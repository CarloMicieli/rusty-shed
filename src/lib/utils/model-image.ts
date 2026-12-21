import { readFile } from '@tauri-apps/plugin-fs';
import { commands } from '$lib/bindings';
import type { ProductImageOwner } from '$lib/bindings';
import { getCachedImage, imageVersion, setCachedImage } from '$lib/state/image-cache';
import { log } from '$lib/tauri-logger';

const MIME_TYPES: Record<string, string> = {
  jpg: 'image/jpeg',
  jpeg: 'image/jpeg',
  png: 'image/png',
  webp: 'image/webp'
};

async function loadImage(
  id: string,
  findPath: () => Promise<string | null>
): Promise<string | null> {
  const cached = getCachedImage(id);
  if (cached) return cached;

  const version = imageVersion(id);
  try {
    const path = await findPath();
    if (!path) return null;

    const bytes = await readFile(path);
    const extension = path.split('.').pop()?.toLowerCase() ?? '';
    const type = MIME_TYPES[extension] ?? 'image/jpeg';

    // Another caller may have finished first; keep a single URL per image
    const existing = getCachedImage(id);
    if (existing) return existing;
    const url = URL.createObjectURL(new Blob([bytes], { type }));
    // A photo replaced in the meantime must not come back from the cache
    if (imageVersion(id) === version) setCachedImage(id, url);
    return url;
  } catch (error) {
    log.warn(`Failed to load the image of ${id}: ${String(error)}`);
    return null;
  }
}

/** Returns a blob URL for the model's photo, or null when it has none or it can't be read. */
export function loadModelImage(modelId: string): Promise<string | null> {
  return loadImage(modelId, async () => {
    const image = await commands.getRailwayModelImage(modelId);
    return image?.hasImage ? image.imagePath : null;
  });
}

function loadProductImage(owner: ProductImageOwner): Promise<string | null> {
  return loadImage(owner.id, () => commands.getProductImage(owner));
}

/** Returns a blob URL for the photo of a track product, if it has one. */
export function loadTrackImage(id: string): Promise<string | null> {
  return loadProductImage({ type: 'track', id });
}

/** Returns a blob URL for the photo of a scenery product, if it has one. */
export function loadSceneryImage(id: string): Promise<string | null> {
  return loadProductImage({ type: 'scenery', id });
}

/** Returns a blob URL for the cover of a publication, if it has one. */
export function loadPublicationImage(id: string): Promise<string | null> {
  return loadProductImage({ type: 'publication', id });
}
