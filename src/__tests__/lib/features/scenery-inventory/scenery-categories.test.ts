import { afterEach, describe, expect, it } from 'vitest';
import {
  groupSceneryItems,
  SCENERY_FACETS,
  sceneryCategoryOptions
} from '#lib/features/scenery-inventory/utils/scenery-categories.ts';
import { baseLocale, overwriteGetLocale, type Locale } from '#lib/paraglide/runtime.js';
import { FacetFilters } from '#lib/state/facet-filters.svelte.ts';
import { makeItem } from './fixtures';

describe('scenery categories', () => {
  afterEach(() => overwriteGetLocale(() => baseLocale));

  it('offers every category once, with those of a group next to each other', () => {
    const options = sceneryCategoryOptions();
    expect(options).toContainEqual({ value: 'BUSES', label: 'Buses', group: 'Road vehicles' });
    expect(new Set(options.map(({ value }) => value)).size).toBe(options.length);

    const headings = options
      .map(({ group }) => group)
      .filter((group, index, all) => group !== all[index - 1]);
    expect(new Set(headings).size).toBe(headings.length);
  });

  it('offers paints and glues in a group of their own', () => {
    const group = 'Paints & glues';
    expect(sceneryCategoryOptions().filter((option) => option.group === group)).toEqual([
      { value: 'GLUES', label: 'Glues', group },
      { value: 'PAINTS', label: 'Paints', group }
    ]);
  });

  it.each<[Locale, string[], string[]]>([
    [
      'en',
      ['Ballast & trackbed', 'Bridges & infrastructure', 'Building components'],
      ['Castle', 'Farm', 'Houses', 'Trade & industry']
    ],
    [
      'it',
      ['Accessori, carichi e scenette', 'Colori e colle', 'Componenti per edifici'],
      ['Case', 'Castello', 'Commercio e industria', 'Fattoria']
    ],
    // Accented letters sort next to the plain ones, not after Z
    [
      'fr',
      [
        'Accessoires, chargements et saynètes',
        'Ballast et plateforme',
        'Bâtiments et architecture'
      ],
      ['Château', 'Commerce et industrie', 'Ferme', 'Maisons']
    ]
  ])('sorts the groups and their categories in the form (%s)', (locale, groups, buildings) => {
    overwriteGetLocale(() => locale);
    const options = sceneryCategoryOptions();
    expect([...new Set(options.map(({ group }) => group))].slice(0, 3)).toEqual(groups);
    const { group } = options.find(({ value }) => value === 'CASTLE')!;
    expect(options.filter((option) => option.group === group).map(({ label }) => label)).toEqual(
      buildings
    );
  });

  it.each<[Locale, string[], string[]]>([
    [
      'en',
      ['Bridges & infrastructure', 'Flora', 'Road vehicles'],
      ['Buses', 'Trees', 'Walls', 'No category']
    ],
    [
      'it',
      ['Ponti e infrastrutture', 'Vegetazione', 'Veicoli stradali'],
      ['Alberi', 'Autobus', 'Muri', 'Nessuna categoria']
    ],
    [
      'de',
      ['Brücken & Infrastruktur', 'Straßenfahrzeuge', 'Vegetation'],
      ['Bäume', 'Busse', 'Mauern', 'Keine Kategorie']
    ]
  ])('sorts the filters, with no category last (%s)', (locale, groups, categories) => {
    overwriteGetLocale(() => locale);
    const items = [
      makeItem('1', 1),
      makeItem('2', 1, { category: 'WALLS' }),
      makeItem('3', 1, { category: 'BUSES' }),
      makeItem('4', 1, { category: 'TREES' })
    ];
    const labels = new FacetFilters(() => items, SCENERY_FACETS).groups.map(({ options }) =>
      options.map(({ label }) => label)
    );
    expect(labels).toEqual([groups, categories]);
  });

  it.each<[Locale, string[]]>([
    ['en', ['Flora', 'Road vehicles', 'No category']],
    ['it', ['Vegetazione', 'Veicoli stradali', 'Nessuna categoria']],
    ['de', ['Straßenfahrzeuge', 'Vegetation', 'Keine Kategorie']]
  ])('splits the products by group, with no category last (%s)', (locale, labels) => {
    overwriteGetLocale(() => locale);
    const groups = groupSceneryItems([
      makeItem('1', 1),
      makeItem('2', 1, { category: 'BUSES' }),
      makeItem('3', 1, { category: 'TREES' }),
      makeItem('4', 1, { category: 'CARS' })
    ]);
    expect(groups.map(({ label }) => label)).toEqual(labels);
    const codes = groups
      .find(({ id }) => id === 'ROAD_VEHICLES')
      ?.items.map(({ product }) => product.productCode);
    expect(codes).toEqual(['2', '4']);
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
