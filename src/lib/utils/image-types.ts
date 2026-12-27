const IMAGE_TYPES: Record<string, string> = {
  jpg: 'image/jpeg',
  jpeg: 'image/jpeg',
  png: 'image/png',
  webp: 'image/webp'
};

/** The extensions of the images that the app accepts */
export const IMAGE_EXTENSIONS = Object.keys(IMAGE_TYPES);

/** The type of an image by the extension of its file, or undefined when the app doesn't accept it */
export function imageTypeOf(path: string): string | undefined {
  return IMAGE_TYPES[path.split('.').pop()?.toLowerCase() ?? ''];
}

export function isImageType(type: string): boolean {
  return Object.values(IMAGE_TYPES).includes(type);
}

/** The last part of a path, on any system */
export function fileNameOf(path: string): string {
  return path.split(/[\\/]/).pop() || 'image';
}
