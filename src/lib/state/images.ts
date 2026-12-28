import type { ImageKind } from '#lib/bindings.ts';
import * as service from '#lib/services/images.ts';
import type { SafeResult } from '#lib/shared/domain/index.ts';
import { logged } from '#lib/shared/services/index.ts';
export type { ChosenImage } from '#lib/services/images.ts';
import { getCachedImage, imageVersion, setCachedImage } from './image-cache';

/** The path of a stored image. The data is null when there is none. */
export function findImage(image: ImageKind): Promise<SafeResult<string | null>> {
  return logged(`[Images] Failed to find the image of ${image.id}`, service.getImagePath(image));
}

/** Adds an image, or replaces the one there is */
export function saveImage(
  image: ImageKind,
  fileName: string,
  fileData: number[]
): Promise<SafeResult<unknown>> {
  return logged(
    `[Images] Failed to save the image of ${image.id}`,
    service.uploadImage(image, fileName, fileData)
  );
}

/** Deletes an image; does nothing when there is none */
export function deleteImage(image: ImageKind): Promise<SafeResult<unknown>> {
  return logged(`[Images] Failed to delete the image of ${image.id}`, service.deleteImage(image));
}

/** Asks the user for an image. The data is null when they cancel. */
export function chooseImage(filterName: string): Promise<SafeResult<service.ChosenImage | null>> {
  return logged('[Images] Failed to ask for an image', service.chooseImage(filterName));
}

/** The URL that shows an image which is not stored yet. Revoke it when it is a `blob:` one. */
export function showImage(image: Blob): Promise<SafeResult<string>> {
  return logged('[Images] Failed to show an image', service.showImage(image));
}

/** Converts an image to AVIF */
export function encodeAvif(fileData: number[]): Promise<SafeResult<number[]>> {
  return logged('[Images] Failed to convert an image to AVIF', service.encodeAvif(fileData));
}

async function loadImage(image: ImageKind): Promise<string | null> {
  const { id } = image;
  const cached = getCachedImage(id);
  if (cached) return cached;

  const version = imageVersion(id);
  const path = await findImage(image);
  if (!path.ok || !path.data) return null;

  const file = await logged(
    `[Images] Failed to read the image of ${id}`,
    service.readImage(path.data)
  );
  if (!file.ok) return null;

  // Another caller may have finished first; keep a single URL per image
  const existing = getCachedImage(id);
  if (existing) return existing;
  const url = URL.createObjectURL(file.data);
  // A photo replaced in the meantime must not come back from the cache
  if (imageVersion(id) === version) setCachedImage(id, url);
  return url;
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
