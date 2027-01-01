import { isContentAddress } from './content-address.ts';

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

const EXTENSIONS: Record<string, string> = {
  'image/jpeg': 'jpg',
  'image/png': 'png',
  'image/webp': 'webp',
  [AVIF_TYPE]: 'avif'
};

/** What phones save photos as when they save space. No web view of the app can show it. */
const HEIC_TYPE = 'image/heic';
const HEIC_BRANDS = ['heic', 'heix', 'heim', 'heis', 'hevc', 'hevx', 'mif1', 'msf1'];

/**
 * The type of an image by its content, or undefined when it is not one that the app knows. The
 * photos of the Android gallery have no extension to tell it.
 */
export function detectImageType(bytes: Uint8Array): string | undefined {
  const text = (start: number, end: number) => String.fromCharCode(...bytes.subarray(start, end));
  if (bytes[0] === 0xff && bytes[1] === 0xd8 && bytes[2] === 0xff) return 'image/jpeg';
  if (bytes[0] === 0x89 && text(1, 4) === 'PNG') return 'image/png';
  if (text(0, 4) === 'RIFF' && text(8, 12) === 'WEBP') return 'image/webp';
  if (text(4, 8) !== 'ftyp') return undefined;
  // After the main brand come a version of 4 bytes and the compatible brands. An AVIF may have the
  // general brand mif1 first.
  const end = Math.min(new DataView(bytes.buffer, bytes.byteOffset).getUint32(0), 256);
  const brands = [text(8, 12)];
  for (let at = 16; at + 4 <= end; at += 4) brands.push(text(at, at + 4));
  if (brands.some((brand) => brand === 'avif' || brand === 'avis')) return AVIF_TYPE;
  return brands.some((brand) => HEIC_BRANDS.includes(brand)) ? HEIC_TYPE : undefined;
}

export const isHeic = (type: string | undefined): boolean => type === HEIC_TYPE;

/** The name of a chosen file, with the extension of its type. A photo of the gallery has none. */
export function imageFileName(path: string, type: string): string {
  if (isContentAddress(path)) return `photo.${EXTENSIONS[type]}`;
  const name = fileNameOf(path);
  return imageTypeOf(name) === type ? name : `${name.replace(/\.[^.]+$/, '')}.${EXTENSIONS[type]}`;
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
