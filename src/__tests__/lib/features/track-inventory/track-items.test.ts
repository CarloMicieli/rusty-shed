import { describe, expect, it } from 'vitest';
import {
  groupItems,
  matchesQuery,
  shortage,
  trackLength,
  trackTitle,
  trackTypeLabel
} from '#lib/features/track-inventory/utils/track-items.ts';
import { purchaseTotals } from '#lib/features/accessories/utils/purchases.ts';
import { makeTrackItem, makeTrackPurchase } from './fixtures';

describe('track items', () => {
  it('counts only what is missing', () => {
    expect(shortage(makeTrackItem('1', 2, 5))).toBe(3);
    expect(shortage(makeTrackItem('1', 5, 5))).toBe(0);
    expect(shortage(makeTrackItem('1', 5, 0))).toBe(0);
  });

  it('puts the pieces to buy first and leaves out empty groups', () => {
    const items = [makeTrackItem('1', 5, 0), makeTrackItem('2', 1, 2)];
    expect(groupItems(items).map(({ id, items }) => [id, items.length])).toEqual([
      ['missing', 1],
      ['inStock', 1]
    ]);
    expect(groupItems([items[0]]).map((group) => group.id)).toEqual(['inStock']);
  });

  it('names a piece without a description after its code', () => {
    expect(trackTitle(makeTrackItem('42410', 1, 0, '').track_product)).toBe('Roco 42410');
  });

  it.each(['', 'ROCO 424', 'curve 10', 'straight'])('finds "%s"', (query) => {
    expect(matchesQuery(makeTrackItem('42410', 1, 0, 'Curve 10'), query)).toBe(true);
  });

  it('finds a crossing by its type', () => {
    const item = makeTrackItem('42493', 1, 0);
    item.track_product.track_type = 'CROSSING';
    expect(trackTypeLabel('CROSSING')).toBe('Crossing');
    expect(matchesQuery(item, 'crossing')).toBe(true);
  });

  it('does not find anything else', () => {
    expect(matchesQuery(makeTrackItem('42410', 1, 0), 'turnout')).toBe(false);
  });

  it('adds up the purchases of each currency', () => {
    const purchases = [
      makeTrackPurchase('1', '2026-01-01', 1000),
      makeTrackPurchase('2', '2026-01-02', 500),
      makeTrackPurchase('3', '2026-01-03', 700, 'USD')
    ];
    expect(purchaseTotals(purchases)).toEqual([
      { currency: 'EUR', amount: 1500 },
      { currency: 'USD', amount: 700 }
    ]);
  });
});

describe('trackLength', () => {
  it('converts every unit to the one on display', () => {
    expect(trackLength({ Millimeters: '188.3' })).toBe('188.3 mm');
    expect(trackLength({ Millimeters: '111.06' })).toBe('111.06 mm');
    expect(trackLength({ Inches: '10' })).toBe('254 mm');
    expect(trackLength(null)).toBeNull();
  });
});
