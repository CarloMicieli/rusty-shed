import { readFile } from '@tauri-apps/plugin-fs';
import { commands } from '$lib/bindings';
import { getCachedImage, setCachedImage } from '$lib/state/image-cache';
import { log } from '$lib/tauri-logger';

const MIME_TYPES: Record<string, string> = {
  jpg: 'image/jpeg',
  jpeg: 'image/jpeg',
  png: 'image/png',
  webp: 'image/webp'
};

/** Returns a blob URL for the model's photo, or null when it has none or it can't be read. */
export async function loadModelImage(modelId: string): Promise<string | null> {
  const cached = getCachedImage(modelId);
  if (cached) return cached;

  try {
    const image = await commands.getRailwayModelImage(modelId);
    if (!image?.hasImage || !image.imagePath) return null;

    const bytes = await readFile(image.imagePath);
    const extension = image.imagePath.split('.').pop()?.toLowerCase() ?? '';
    const type = MIME_TYPES[extension] ?? 'image/jpeg';

    // Another caller may have finished first; keep a single URL per model
    const existing = getCachedImage(modelId);
    if (existing) return existing;
    const url = URL.createObjectURL(new Blob([bytes], { type }));
    setCachedImage(modelId, url);
    return url;
  } catch (error) {
    log.warn(`Failed to load image for model ${modelId}: ${String(error)}`);
    return null;
  }
}
