import { describe, expect, it } from 'vitest';
import { sceneryCategoryOptions } from '#lib/features/scenery-inventory/utils/scenery-categories.ts';

describe('scenery categories', () => {
  it('offers every category once, with those of a group next to each other', () => {
    const options = sceneryCategoryOptions();
    expect(options[2]).toEqual({ value: 'BUSES', label: 'Buses', group: 'Road vehicles' });
    expect(new Set(options.map(({ value }) => value)).size).toBe(options.length);

    const headings = options
      .map(({ group }) => group)
      .filter((group, index, all) => group !== all[index - 1]);
    expect(new Set(headings).size).toBe(headings.length);
  });
});
