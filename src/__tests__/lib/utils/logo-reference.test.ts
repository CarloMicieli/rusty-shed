import { describe, expect, it } from 'vitest';
import { logoHeight } from '#lib/utils/logo-reference.ts';

const logo = (width: number, height: number) => ({ symbolId: 'logo', width, height });

describe('logoHeight', () => {
  it.each([
    [72, 100],
    [100, 100],
    [200, 100]
  ])('gives the full height to a compact logo of %d x %d', (width, height) => {
    expect(logoHeight(logo(width, height))).toBe(100);
  });

  it.each([
    [1272, 288],
    [757, 100],
    [1154, 100]
  ])('gives a wide logo of %d x %d the area of one with the ratio 2', (width, height) => {
    const shown = logoHeight(logo(width, height));
    expect(shown).toBeLessThan(100);
    expect(shown * shown * (width / height)).toBeCloseTo(100 * 200);
  });
});
