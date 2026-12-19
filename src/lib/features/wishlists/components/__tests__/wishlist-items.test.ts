import { describe, expect, it } from 'vitest';
import type { WishlistItem } from '$lib/bindings';
import { groupWishlistItems, sumTargetPrices } from '../../utils/wishlist-items';

function makeItem(
  id: string,
  priority: string,
  status: string,
  price: { amount: number; currency: string } | null = null
): WishlistItem {
  return { id, priority, status, desiredPrice: price } as unknown as WishlistItem;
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
