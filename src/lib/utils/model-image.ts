import { readFile } from '@tauri-apps/plugin-fs';
import { commands } from '#lib/bindings.ts';
import type { ImageKind } from '#lib/bindings.ts';
import { getCachedImage, imageVersion, setCachedImage } from '#lib/state/image-cache.ts';
import { log } from '#lib/tauri-logger.ts';

const MIME_TYPES: Record<string, string> = {
  jpg: 'image/jpeg',
  jpeg: 'image/jpeg',
  png: 'image/png',
  webp: 'image/webp'
};

/** Returns the path of an image, or null when there is none. */
export function getImage(image: ImageKind): Promise<string | null> {
  return commands.getImage(image);
}

/** Adds an image, or replaces the one there is. */
export async function uploadImage(
  image: ImageKind,
  fileName: string,
  fileData: number[]
): Promise<void> {
  await commands.uploadImageBytes({ image, fileName, fileData });
}

/** Deletes an image; does nothing when there is none. */
export async function deleteImage(image: ImageKind): Promise<void> {
  await commands.deleteImage(image);
}

async function loadImage(image: ImageKind): Promise<string | null> {
  const { id } = image;
  const cached = getCachedImage(id);
  if (cached) return cached;

  const version = imageVersion(id);
  try {
    const path = await getImage(image);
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
export function loadModelImage(id: string): Promise<string | null> {
  return loadImage({ kind: 'railwayModel', id });
}

/** Returns a blob URL for the photo of a track product, if it has one. */
export function loadTrackImage(id: string): Promise<string | null> {
  return loadImage({ kind: 'track', id });
}

/** Returns a blob URL for the photo of a scenery product, if it has one. */
export function loadSceneryImage(id: string): Promise<string | null> {
  return loadImage({ kind: 'accessory', id });
}

/** Returns a blob URL for the cover of a publication, if it has one. */
export function loadPublicationImage(id: string): Promise<string | null> {
  return loadImage({ kind: 'publication', id });
}
