import { describe, expect, it } from 'vitest';
import type { OtherItemCounts } from '#lib/bindings.ts';
import { collectionStats } from '#lib/features/dashboard/utils/collection-stats.ts';

const others: OtherItemCounts = {
  ownedPublications: 120,
  wantedPublications: 12,
  trackPieces: 340,
  sceneryKits: 7
};

const summary = (models: number | null, counts: OtherItemCounts | null) =>
  collectionStats(models, counts).map(({ label, count, note }) => [label, count, note]);

describe('collectionStats', () => {
  it('has a tile for models, publications, track and scenery kits', () => {
    expect(summary(40, others)).toEqual([
      ['Models', 40, 'in your collection'],
      ['Publications', 120, '12 wanted'],
      ['Track', 340, 'pieces in stock'],
      ['Scenery kits', 7, 'in stock']
    ]);
  });

  it('keeps the empty categories, with a zero', () => {
    const none = { ownedPublications: 0, wantedPublications: 0, trackPieces: 0, sceneryKits: 0 };
    expect(collectionStats(0, none).map(({ count }) => count)).toEqual([0, 0, 0, 0]);
  });

  it('does not take what is not loaded yet for a zero', () => {
    expect(collectionStats(null, null).map(({ count }) => count)).toEqual([null, null, null, null]);
    expect(collectionStats(3, null).map(({ count }) => count)).toEqual([3, null, null, null]);
  });
});
