import { describe, expect, it, vi } from 'vitest';
import type { WishlistItemView } from '#lib/bindings.ts';
import {
  formatItemPrice,
  groupWishlistItems,
  priceRanges,
  sumTargetPrices
} from '../../utils/wishlist-items';

vi.mock('#lib/state/regional.svelte.ts', () => ({
  regionalManager: {
    formatCurrencyWith: (cents: number, currency: string) => `${currency} ${cents / 100}`
  }
}));

function makeItem(
  id: string,
  priority: string,
  status: string,
  price: { amount: number; currency: string } | null = null,
  tracked: { amount: number; currency: string }[] = [],
  [manufacturer, productCode] = ['Roco', '1']
): WishlistItemView {
  return {
    id,
    priority,
    status,
    railwayModel: { manufacturer, productCode },
    desiredPrice: price,
    trackedPrices: tracked.map((entry) => ({ price: entry }))
  } as unknown as WishlistItemView;
}

describe('groupWishlistItems', () => {
  it('puts the highest priority first and keeps the list order within a priority', () => {
    const { open } = groupWishlistItems([
      makeItem('low', 'LOW', 'WANTED'),
      makeItem('normal-1', 'NORMAL', 'WANTED'),
      makeItem('high', 'HIGH', 'ON_ORDER'),
      makeItem('normal-2', 'NORMAL', 'WANTED')
    ]);
    expect(open.map((item) => item.id)).toEqual(['high', 'normal-1', 'normal-2', 'low']);
  });

  it('sorts a priority by manufacturer, and then by product code', () => {
    const model = (id: string, manufacturer: string, productCode: string) =>
      makeItem(id, 'NORMAL', 'WANTED', null, [], [manufacturer, productCode]);
    const { open } = groupWishlistItems([
      model('roco-10', 'Roco', '73010'),
      model('roco-9', 'Roco', '9001'),
      model('acme', 'ACME', '99999'),
      { ...model('high', 'Trix', '1'), priority: 'HIGH' }
    ]);
    expect(open.map((item) => item.id)).toEqual(['high', 'acme', 'roco-9', 'roco-10']);
  });

  it('separates bought and ignored models', () => {
    const { open, closed } = groupWishlistItems([
      makeItem('bought', 'HIGH', 'PURCHASED'),
      makeItem('wanted', 'LOW', 'WANTED'),
      makeItem('ignored', 'LOW', 'IGNORED')
    ]);
    expect(open.map((item) => item.id)).toEqual(['wanted']);
    expect(closed.map((item) => item.id)).toEqual(['bought', 'ignored']);
  });
});

describe('sumTargetPrices', () => {
  it('counts models without a price and never adds up different currencies', () => {
    const result = sumTargetPrices([
      makeItem('a', 'HIGH', 'WANTED', { amount: 25000, currency: 'EUR' }),
      makeItem('b', 'LOW', 'WANTED', { amount: 5000, currency: 'EUR' }),
      makeItem('c', 'LOW', 'WANTED', { amount: 7000, currency: 'CHF' }),
      makeItem('d', 'LOW', 'WANTED')
    ]);
    expect(result).toEqual({
      totals: [
        { amount: 30000, currency: 'EUR' },
        { amount: 7000, currency: 'CHF' }
      ],
      unpricedCount: 1
    });
  });
});

describe('prices of an item', () => {
  const eur = (amount: number) => ({ amount, currency: 'EUR' });
  const item = (tracked: { amount: number; currency: string }[], estimate = true) =>
    makeItem('a', 'NORMAL', 'WANTED', estimate ? eur(25000) : null, tracked);

  it.each([
    ['the estimate without tracked prices', item([]), 'EUR 250'],
    ['nothing without any price', item([], false), null],
    ['the only tracked price', item([eur(23500)]), 'EUR 235'],
    ['the range', item([eur(23500), eur(26000), eur(22000)]), 'EUR 220 – EUR 260'],
    ['equal prices once', item([eur(22000), eur(22000)]), 'EUR 220'],
    [
      'one range per currency',
      item([eur(22000), { amount: 20000, currency: 'GBP' }, eur(23500)]),
      'EUR 220 – EUR 235 / GBP 200'
    ]
  ])('shows %s', (_, wishlistItem, text) => {
    expect(formatItemPrice(wishlistItem)).toBe(text);
  });

  it('leaves the estimate out once a price is tracked', () => {
    expect(priceRanges(item([eur(26000)]))).toEqual([{ min: 26000, max: 26000, currency: 'EUR' }]);
  });

  it('keeps adding up the estimates', () => {
    expect(sumTargetPrices([item([eur(22000)])]).totals).toEqual([eur(25000)]);
  });
});
