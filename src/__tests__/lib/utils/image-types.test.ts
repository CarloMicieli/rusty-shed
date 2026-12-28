import { describe, expect, it } from 'vitest';
import { IMAGE_EXTENSIONS, imageTypeOf, isImageType, isTooLarge } from '#lib/utils/image-types.ts';

describe('image types', () => {
  it('knows the images that the backend stores', () => {
    expect(IMAGE_EXTENSIONS).toEqual(['jpg', 'jpeg', 'png', 'webp', 'avif']);
    expect(imageTypeOf('/photos/E 656.AVIF')).toBe('image/avif');
    expect(isImageType('image/avif')).toBe(true);
    expect(imageTypeOf('/photos/E 656.gif')).toBeUndefined();
    expect(isImageType('image/gif')).toBe(false);
  });

  it('accepts images of up to 50 MB', () => {
    expect(isTooLarge(50 * 1024 * 1024)).toBe(false);
    expect(isTooLarge(50 * 1024 * 1024 + 1)).toBe(true);
  });
});
