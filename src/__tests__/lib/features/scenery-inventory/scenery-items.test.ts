import { describe, expect, it } from 'vitest';
import {
  sceneryDimensions,
  sceneryScaleLabel,
  sceneryScaleOptions,
  sceneryTitle
} from '#lib/features/scenery-inventory/utils/scenery-items.ts';
import { makeProduct } from './fixtures';

describe('scenery items', () => {
  it('names a product without a description after its code', () => {
    expect(sceneryTitle(makeProduct('110'))).toBe('Station 110');
    expect(sceneryTitle(makeProduct('110', { description: '' }))).toBe('Faller 110');
  });

  it('offers neutral before the scales', () => {
    expect(sceneryScaleOptions()[0]).toEqual({ value: 'NEUTRAL', label: 'Neutral (no scale)' });
    expect(sceneryScaleOptions().length).toBeGreaterThan(1);
    expect(sceneryScaleLabel('H0')).toContain('H0');
    expect(sceneryScaleLabel('H0', true)).toBe('H0');
    expect(sceneryScaleLabel('NEUTRAL', true)).toBe('Neutral (no scale)');
  });

  it('shows the known dimensions only', () => {
    expect(sceneryDimensions(makeProduct('110'))).toBeNull();
    expect(sceneryDimensions(makeProduct('110', { lengthMm: 300, heightMm: 120 }))).toBe(
      '300 mm × — × 120 mm'
    );
  });
});
