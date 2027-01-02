import { describe, expect, it } from 'vitest';
import {
  SCENERY_FACETS,
  sceneryCategoryOptions
} from '#lib/features/scenery-inventory/utils/scenery-categories.ts';
import { makeItem } from './fixtures';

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

  it('offers paints and glues in a group of their own', () => {
    const group = 'Paints & glues';
    expect(sceneryCategoryOptions().filter((option) => option.group === group)).toEqual([
      { value: 'PAINTS', label: 'Paints', group },
      { value: 'GLUES', label: 'Glues', group }
    ]);
  });

  it.each([
    ['category', 'PAINTS', ['paint']],
    ['category', 'GLUES', ['glue']],
    ['group', 'PAINTS_AND_GLUES', ['paint', 'glue']]
  ])('filters paints and glues by %s %s', (id, value, expected) => {
    const facet = SCENERY_FACETS.find((candidate) => candidate.id === id);
    const items = [
      makeItem('paint', 1, { category: 'PAINTS' }),
      makeItem('glue', 1, { category: 'GLUES' }),
      makeItem('tree', 1, { category: 'TREES' })
    ];
    const found = items.filter((item) => facet?.valueOf(item) === value);
    expect(found.map(({ product }) => product.productCode)).toEqual(expected);
  });
});
