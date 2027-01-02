import { describe, expect, it } from 'vitest';
import {
  groupItems,
  matchesQuery,
  shortage,
  trackGroupLabel,
  trackLength,
  trackTitle,
  trackTypeLabel
} from '#lib/features/track-inventory/utils/track-items.ts';
import { purchaseTotals } from '#lib/features/accessories/utils/purchases.ts';
import type { TrackType } from '#lib/bindings.ts';
import { makeTrackItem, makeTrackPurchase } from './fixtures';

describe('track items', () => {
  it('counts only what is missing', () => {
    expect(shortage(makeTrackItem('1', 2, 5))).toBe(3);
    expect(shortage(makeTrackItem('1', 5, 5))).toBe(0);
    expect(shortage(makeTrackItem('1', 5, 0))).toBe(0);
  });

  it('groups by type, with the pieces to buy first and without empty groups', () => {
    const piece = (id: string, required: number, type: TrackType) => {
      const item = makeTrackItem(id, 1, required);
      return { ...item, track_product: { ...item.track_product, track_type: type } };
    };
    const items = [
      piece('crossing', 0, 'CROSSING'),
      piece('turnout', 0, 'TURNOUT'),
      piece('straight', 1, 'STRAIGHT'),
      piece('flex', 2, 'FLEX_TRACK'),
      piece('turnout-missing', 3, 'TURNOUT')
    ];
    const groups = groupItems(items).map(({ id, items }) => [
      trackGroupLabel(id),
      items.map(({ track_product }) => track_product.product_code)
    ]);
    expect(groups).toEqual([
      ['Straight track', ['flex', 'straight']],
      ['Turnouts', ['turnout-missing', 'turnout']],
      ['Crossings', ['crossing']]
    ]);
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
