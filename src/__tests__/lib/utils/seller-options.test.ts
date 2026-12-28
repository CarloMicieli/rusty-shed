import { describe, expect, it } from 'vitest';
import { sellerOptions } from '#lib/utils/seller-options.ts';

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
