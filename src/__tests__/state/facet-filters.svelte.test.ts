import { describe, expect, it } from 'vitest';
import { FacetFilters, type Facet } from '#lib/state/facet-filters.svelte.ts';

interface Item {
  company: string | null;
  scale: string;
}

const FACETS: Facet<Item>[] = [
  { id: 'companies', title: () => 'Companies', valueOf: (item) => item.company },
  {
    id: 'scales',
    title: () => 'Scales',
    valueOf: (item) => item.scale,
    label: (scale) => `Scale ${scale}`,
    order: ['N', 'H0']
  }
];

const ITEMS: Item[] = [
  { company: 'FS', scale: 'H0' },
  { company: 'DB', scale: 'H0' },
  { company: 'DB', scale: 'N' },
  { company: null, scale: 'N' }
];

function setup() {
  let items = $state.raw(ITEMS);
  const filters = new FacetFilters(() => items, FACETS);
  return {
    filters,
    matching: () => items.filter((item) => filters.matches(item)),
    replace: (next: Item[]) => (items = next)
  };
}

describe('FacetFilters', () => {
  it('offers the values found in the list, in their order', () => {
    const { filters, replace } = setup();
    const options = () => filters.groups.map((group) => group.options.map(({ label }) => label));
    expect(options()).toEqual([
      ['DB', 'FS'],
      ['Scale N', 'Scale H0']
    ]);

    replace([{ company: null, scale: 'H0' }]);
    expect(options()).toEqual([['Scale H0']]);
  });

  it('turns the order of the values around', () => {
    const years = ['1998', '2025', '2007'];
    const filters = new FacetFilters(
      () => years,
      [{ id: 'year', title: () => 'Year', valueOf: (year) => year, descending: true }]
    );
    expect(filters.groups[0].options.map(({ label }) => label)).toEqual(['2025', '2007', '1998']);
  });

  it('shows everything when nothing is selected', () => {
    const { filters, matching } = setup();
    expect(matching()).toEqual(ITEMS);
    expect(filters.isActive).toBe(false);
  });

  it('adds up the values of one filter', () => {
    const { filters, matching } = setup();
    filters.toggle('companies', 'FS');
    expect(matching()).toEqual([ITEMS[0]]);
    filters.toggle('companies', 'DB');
    expect(matching()).toEqual([ITEMS[0], ITEMS[1], ITEMS[2]]);
  });

  it('combines the filters, and removes one without touching the other', () => {
    const { filters, matching } = setup();
    filters.toggle('companies', 'DB');
    filters.toggle('scales', 'N');
    expect(matching()).toEqual([ITEMS[2]]);

    filters.toggle('companies', 'DB');
    expect(matching()).toEqual([ITEMS[2], ITEMS[3]]);

    filters.clear();
    expect(matching()).toEqual(ITEMS);
  });

  it('ignores a selected value that is no longer in the list', () => {
    const { filters, matching, replace } = setup();
    filters.toggle('companies', 'FS');
    replace([ITEMS[1]]);
    expect(filters.isActive).toBe(false);
    expect(matching()).toEqual([ITEMS[1]]);
  });
});
