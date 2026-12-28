import { convertFileSrc } from '@tauri-apps/api/core';
import { readFile } from '@tauri-apps/plugin-fs';
import {
  commands,
  type ImageKind,
  type RailwayModelImageId,
  type RailwayModelImageView
} from '#lib/bindings.ts';
import type { SafeResult } from '#lib/shared/domain/index.ts';
import { safeCmd } from '#lib/shared/services/index.ts';
import { AVIF_TYPE, fileNameOf, IMAGE_EXTENSIONS, imageTypeOf } from '#lib/utils/image-types.ts';
import { chooseFile } from './files';

/** The path of a stored image. The data is null when there is none. */
export function getImagePath(image: ImageKind): Promise<SafeResult<string | null>> {
  return safeCmd(() => commands.getImage(image));
}

/** Adds an image, or replaces the one there is */
export function uploadImage(
  image: ImageKind,
  fileName: string,
  fileData: number[]
): Promise<SafeResult<unknown>> {
  return safeCmd(() => commands.uploadImageBytes({ image, fileName, fileData }));
}

/** Deletes an image; does nothing when there is none */
export function deleteImage(image: ImageKind): Promise<SafeResult<unknown>> {
  return safeCmd(() => commands.deleteImage(image));
}

/** The images of a railway model, in order */
export function getModelImages(modelId: string): Promise<SafeResult<RailwayModelImageView[]>> {
  return safeCmd(() => commands.getRailwayModelImages(modelId));
}

/** The path of the image that stands for a railway model. The data is null when it has none. */
export function getModelImagePath(modelId: string): Promise<SafeResult<string | null>> {
  return safeCmd(() => commands.getRailwayModelImage(modelId));
}

/** Adds an image to a railway model, after those it has */
export function addModelImage(
  modelId: string,
  fileName: string,
  fileData: number[]
): Promise<SafeResult<RailwayModelImageId>> {
  return safeCmd(() => commands.addRailwayModelImage({ modelId, fileName, fileData }));
}

/** Chooses the image that stands for a railway model */
export function setPreferredModelImage(
  modelId: string,
  imageId: RailwayModelImageId
): Promise<SafeResult<unknown>> {
  return safeCmd(() => commands.setPreferredRailwayModelImage({ modelId, imageId }));
}

export function deleteModelImage(
  modelId: string,
  imageId: RailwayModelImageId
): Promise<SafeResult<unknown>> {
  return safeCmd(() => commands.deleteRailwayModelImage({ modelId, imageId }));
}

/** Reads a file as it is */
export function readOriginal(path: string): Promise<SafeResult<Blob>> {
  return safeCmd(() => readBlob(path));
}

/**
 * Reads an image to show it, as the web view would show an old version of one that was replaced.
 * An AVIF becomes a PNG where the web view needs it.
 */
export function readImage(path: string): Promise<SafeResult<Blob>> {
  return safeCmd(async () => readBlob(await showablePath(path)));
}

/** The URL that shows an image which is not in a file. Revoke it when it is a `blob:` one. */
export function showImage(image: Blob): Promise<SafeResult<string>> {
  return safeCmd(async () => {
    const value = Array.from(new Uint8Array(await image.arrayBuffer()));
    const preview = await commands.previewImage({ kind: 'bytes', value });
    return preview ? convertFileSrc(preview) : URL.createObjectURL(image);
  });
}

/** Converts an image to AVIF, which a canvas cannot do */
export function encodeAvif(fileData: number[]): Promise<SafeResult<number[]>> {
  return safeCmd(() => commands.encodeAvif({ fileData }));
}

async function readBlob(path: string): Promise<Blob> {
  return new Blob([await readFile(path)], { type: imageTypeOf(path) ?? 'image/jpeg' });
}

/** The path of a copy that the web view can show, or the same one when it needs no copy */
async function showablePath(path: string): Promise<string> {
  if (imageTypeOf(path) !== AVIF_TYPE) return path;
  return (await commands.previewImage({ kind: 'path', value: path })) ?? path;
}

/** An image of the user that is not stored yet, with the URL that shows it */
export interface ChosenImage {
  src: string;
  fileName: string;
  /** Reads the file of the user, without any conversion */
  readOriginal: () => Promise<SafeResult<Blob>>;
}

/** Asks for an image. The data is null when the user cancels. */
export async function chooseImage(filterName: string): Promise<SafeResult<ChosenImage | null>> {
  const chosen = await chooseFile(filterName, IMAGE_EXTENSIONS);
  if (!chosen.ok || chosen.data === null) return chosen as SafeResult<null>;
  const path = chosen.data;
  return safeCmd(async () => ({
    src: convertFileSrc(await showablePath(path)),
    fileName: fileNameOf(path),
    readOriginal: () => readOriginal(path)
  }));
}
