import type { ImageKind, RailwayModelImageId, RailwayModelImageView } from '#lib/bindings.ts';
import * as service from '#lib/services/images.ts';
import type { SafeResult } from '#lib/shared/domain/index.ts';
import { logged } from '#lib/shared/services/index.ts';
export type { ChosenImage } from '#lib/services/images.ts';
import { clearCachedImage, getCachedImage, imageVersion, setCachedImage } from './image-cache';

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

/** The images of a railway model, in order */
export function findModelImages(modelId: string): Promise<SafeResult<RailwayModelImageView[]>> {
  return logged(
    `[Images] Failed to find the images of ${modelId}`,
    service.getModelImages(modelId)
  );
}

/** Adds an image to a railway model, and returns its id */
export async function addModelImage(
  modelId: string,
  fileName: string,
  fileData: number[]
): Promise<SafeResult<RailwayModelImageId>> {
  const added = await logged(
    `[Images] Failed to add an image to ${modelId}`,
    service.addModelImage(modelId, fileName, fileData)
  );
  if (added.ok) clearCachedImage(modelId);
  return added;
}

/** Chooses the image that stands for a railway model, wherever one is shown */
export async function preferModelImage(
  modelId: string,
  imageId: RailwayModelImageId
): Promise<SafeResult<unknown>> {
  const preferred = await logged(
    `[Images] Failed to change the preferred image of ${modelId}`,
    service.setPreferredModelImage(modelId, imageId)
  );
  if (preferred.ok) clearCachedImage(modelId);
  return preferred;
}

export async function deleteModelImage(
  modelId: string,
  imageId: RailwayModelImageId
): Promise<SafeResult<unknown>> {
  const deleted = await logged(
    `[Images] Failed to delete an image of ${modelId}`,
    service.deleteModelImage(modelId, imageId)
  );
  if (deleted.ok) clearCachedImage(modelId);
  return deleted;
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

/** `id` is what the image is cached by */
async function loadImage(
  id: string,
  find: () => Promise<SafeResult<string | null>>
): Promise<string | null> {
  const cached = getCachedImage(id);
  if (cached) return cached;

  const version = imageVersion(id);
  const path = await find();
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

function loadSingleImage(image: ImageKind): Promise<string | null> {
  return loadImage(image.id, () => findImage(image));
}

/** Returns a blob URL for the model's preferred photo, or null without one or if unreadable. */
export function loadModelImage(id: string): Promise<string | null> {
  return loadImage(id, () =>
    logged(`[Images] Failed to find the image of ${id}`, service.getModelImagePath(id))
  );
}

/** Returns a blob URL for one of the photos of a model, or null when it can't be read. */
export function loadModelGalleryImage(image: RailwayModelImageView): Promise<string | null> {
  return loadImage(image.id, () => Promise.resolve({ ok: true, data: image.path }));
}

/** Returns a blob URL for the photo of a track product, if it has one. */
export function loadTrackImage(id: string): Promise<string | null> {
  return loadSingleImage({ kind: 'track', id });
}

/** Returns a blob URL for the photo of a scenery product, if it has one. */
export function loadSceneryImage(id: string): Promise<string | null> {
  return loadSingleImage({ kind: 'accessory', id });
}

/** Returns a blob URL for the cover of a publication, if it has one. */
export function loadPublicationImage(id: string): Promise<string | null> {
  return loadSingleImage({ kind: 'publication', id });
}
