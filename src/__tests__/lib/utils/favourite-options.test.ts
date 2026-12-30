import { describe, expect, it } from 'vitest';
import {
  manufacturerOptions,
  railwayCompanyOptions,
  sellerOptions
} from '#lib/utils/favourite-options.ts';

describe('sellerOptions', () => {
  it('puts the favourites first, and sorts both parts by name', () => {
    const options = sellerOptions([
      { id: '1', name: 'aimx' },
      { id: '2', name: 'Zeta', isFavourite: true },
      { id: '3', name: 'Action', isFavourite: false },
      { id: '4', name: 'ago', isFavourite: true }
    ]);

    expect(options).toEqual([
      { value: '4', label: 'ago', isFavourite: true, group: 'Favourite sellers' },
      { value: '2', label: 'Zeta', isFavourite: true, group: 'Favourite sellers' },
      { value: '3', label: 'Action', group: 'All other sellers' },
      { value: '1', label: 'aimx', group: 'All other sellers' }
    ]);
  });

  it('has no headings without favourites', () => {
    const options = sellerOptions([
      { id: '1', name: 'Beta', isFavourite: false },
      { id: '2', name: 'Alpha' }
    ]);

    expect(options).toEqual([
      { value: '2', label: 'Alpha' },
      { value: '1', label: 'Beta' }
    ]);
  });
});

describe('manufacturerOptions', () => {
  it('puts the favourites first, under their own heading', () => {
    const options = manufacturerOptions([
      { id: '1', name: 'ACME', isFavourite: false },
      { id: '2', name: 'Roco', isFavourite: true }
    ]);

    expect(options).toEqual([
      { value: '2', label: 'Roco', isFavourite: true, group: 'Favourite manufacturers' },
      { value: '1', label: 'ACME', group: 'All other manufacturers' }
    ]);
  });
});

describe('railwayCompanyOptions', () => {
  it('puts the favourites first, and keeps the countries', () => {
    const company = (id: string, name: string, countryCode: string, isFavourite: boolean) => ({
      id,
      name,
      countryCode,
      isFavourite,
      registeredCompanyName: null,
      periodOfActivity: null,
      isCustom: false,
      usageCount: 0
    });
    const options = railwayCompanyOptions([
      company('1', 'DB', 'DE', false),
      company('2', 'FS', 'IT', true)
    ]);

    expect(options).toEqual([
      {
        value: '2',
        label: 'FS',
        countryCode: 'IT',
        isFavourite: true,
        group: 'Favourite railway companies'
      },
      { value: '1', label: 'DB', countryCode: 'DE', group: 'All other railway companies' }
    ]);
  });
});
