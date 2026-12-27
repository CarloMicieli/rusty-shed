import { convertFileSrc } from '@tauri-apps/api/core';
import { readFile } from '@tauri-apps/plugin-fs';
import { commands, type ImageKind } from '#lib/bindings.ts';
import type { SafeResult } from '#lib/shared/domain/index.ts';
import { safeCmd } from '#lib/shared/services/index.ts';
import { fileNameOf, IMAGE_EXTENSIONS, imageTypeOf } from '#lib/utils/image-types.ts';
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

/** Reads a file, as the web view would show an old version of one that was replaced */
export function readImage(path: string): Promise<SafeResult<Blob>> {
  return safeCmd(
    async () => new Blob([await readFile(path)], { type: imageTypeOf(path) ?? 'image/jpeg' })
  );
}

/** An image of the user that is not stored yet, with the URL that shows it */
export interface ChosenImage {
  src: string;
  fileName: string;
}

/** Asks for an image. The data is null when the user cancels. */
export async function chooseImage(filterName: string): Promise<SafeResult<ChosenImage | null>> {
  const chosen = await chooseFile(filterName, IMAGE_EXTENSIONS);
  if (!chosen.ok || chosen.data === null) return chosen as SafeResult<null>;
  return {
    ok: true,
    data: { src: convertFileSrc(chosen.data), fileName: fileNameOf(chosen.data) }
  };
}
