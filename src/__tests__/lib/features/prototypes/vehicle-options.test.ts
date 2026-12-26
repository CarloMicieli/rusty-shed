import { afterEach, describe, expect, it } from 'vitest';
import { overwriteGetLocale } from '#lib/paraglide/runtime.js';
import {
  getCategoryOptions,
  getServiceLevelOptions,
  getSubcategoryOptions
} from '#lib/features/prototypes/utils/vehicle-options.ts';

let locale: 'en' | 'it' = 'en';
overwriteGetLocale(() => locale);

const labelOf = (options: { id: string; label: string }[], id: string) =>
  options.find((option) => option.id === id)?.label;

describe('rolling stock option labels', () => {
  afterEach(() => {
    locale = 'en';
  });

  it('follows the current language', () => {
    expect(labelOf(getSubcategoryOptions('LOCOMOTIVE'), 'ELECTRIC_LOCOMOTIVE')).toBe(
      'Electric locomotive'
    );
    expect(labelOf(getCategoryOptions(), 'LOCOMOTIVE')).toBe('Locomotive');

    locale = 'it';

    expect(labelOf(getSubcategoryOptions('LOCOMOTIVE'), 'ELECTRIC_LOCOMOTIVE')).toBe(
      'Locomotiva elettrica'
    );
    expect(labelOf(getCategoryOptions(), 'LOCOMOTIVE')).toBe('Locomotiva');
    expect(labelOf(getServiceLevelOptions(), 'FIRST')).toBe('1ª classe');
  });

  it.each(['en', 'it'] as const)('gives every option its own label in %s', (language) => {
    locale = language;
    const lists = [
      getCategoryOptions(),
      getServiceLevelOptions(),
      ...getCategoryOptions().map((c) =>
        getSubcategoryOptions(c.id as Parameters<typeof getSubcategoryOptions>[0])
      )
    ];
    for (const options of lists) {
      const labels = options.map((option) => option.label);
      expect(labels.length).toBeGreaterThan(0);
      expect(new Set(labels).size).toBe(labels.length);
      expect(labels.filter((label) => !label || label.startsWith('constants_'))).toEqual([]);
    }
  });
});
