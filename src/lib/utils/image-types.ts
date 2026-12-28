/** The type of the images that not every web view can show, nor any can write */
export const AVIF_TYPE = 'image/avif';

/** The size of the largest image that the app stores */
export const MAX_IMAGE_SIZE_MB = 50;

const IMAGE_TYPES: Record<string, string> = {
  jpg: 'image/jpeg',
  jpeg: 'image/jpeg',
  png: 'image/png',
  webp: 'image/webp',
  avif: AVIF_TYPE
};

/** The extensions of the images that the app accepts */
export const IMAGE_EXTENSIONS = Object.keys(IMAGE_TYPES);

/** The type of an image by the extension of its file, or undefined when the app doesn't accept it */
export function imageTypeOf(path: string): string | undefined {
  return IMAGE_TYPES[path.split('.').pop()?.toLowerCase() ?? ''];
}

/** Whether an image is larger than the app stores, given its size in bytes */
export function isTooLarge(size: number): boolean {
  return size > MAX_IMAGE_SIZE_MB * 1024 * 1024;
}

export function isImageType(type: string): boolean {
  return Object.values(IMAGE_TYPES).includes(type);
}

/** The last part of a path, on any system */
export function fileNameOf(path: string): string {
  return path.split(/[\\/]/).pop() || 'image';
}
