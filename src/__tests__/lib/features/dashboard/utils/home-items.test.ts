import { describe, expect, it } from 'vitest';
import type { CollectionItemView, MaintenanceCardView, PurchaseInfo } from '#lib/bindings.ts';
import {
  attentionItems,
  latestArrivals,
  nextPreorderDate
} from '#lib/features/dashboard/utils/home-items.ts';

const TODAY = new Date(2026, 11, 19);
const eur = (amount: number) => ({ amount, currency: 'EUR' as const });

function makeItem(id: string, overrides: Partial<CollectionItemView> = {}): CollectionItemView {
  return {
    id,
    railwayModel: { railwayModelId: `m-${id}`, description: `Model ${id}` },
    addedDate: '2026-01-01',
    removedDate: null,
    purchaseInfo: null,
    rollingStocks: [{ id: `owned-${id}` }],
    ...overrides
  } as CollectionItemView;
}

const purchased = (purchaseDate: string) =>
  ({ kind: 'purchased', data: { purchaseDate } }) as PurchaseInfo;

const preorder = (expectedDate: string | null, deposit = 3000) =>
  ({
    kind: 'preOrdered',
    data: { expectedDate, deposit: eur(deposit), totalPrice: eur(15000) }
  }) as PurchaseInfo;

const makeCard = (vehicle: string, nextMaintenanceDate: string | null) =>
  ({
    id: `card-${vehicle}`,
    ownedRollingStockId: vehicle,
    nextMaintenanceDate
  }) as MaintenanceCardView;

describe('latestArrivals', () => {
  it('orders by purchase date and leaves out preorders and models no longer owned', () => {
    const items = [
      makeItem('old', { purchaseInfo: purchased('2025-03-01'), addedDate: '2026-12-01' }),
      makeItem('new', { purchaseInfo: purchased('2026-11-01') }),
      makeItem('undated', { addedDate: '2026-06-01' }),
      makeItem('preorder', { purchaseInfo: preorder('2026-12-25') }),
      makeItem('gone', { removedDate: '2026-12-01' })
    ];

    expect(latestArrivals(items, 4).map((item) => item.id)).toEqual(['new', 'undated', 'old']);
    expect(latestArrivals(items, 1)).toHaveLength(1);
    expect(items[0].id).toBe('old');
  });
});

describe('nextPreorderDate', () => {
  it('is the first date from today on, whatever the order of the models', () => {
    const items = [
      makeItem('far', { purchaseInfo: preorder('2027-06-30') }),
      makeItem('next', { purchaseInfo: preorder('2026-12-19') }),
      makeItem('late', { purchaseInfo: preorder('2026-12-18') }),
      makeItem('unknown', { purchaseInfo: preorder(null) })
    ];
    expect(nextPreorderDate(items, TODAY)).toBe('2026-12-19');
  });

  it('is null when no preorder has a date to wait for', () => {
    const items = [
      makeItem('late', { purchaseInfo: preorder('2026-12-18') }),
      makeItem('unknown', { purchaseInfo: preorder(null) }),
      makeItem('gone', { purchaseInfo: preorder('2027-01-01'), removedDate: '2026-12-01' }),
      makeItem('owned', { purchaseInfo: purchased('2026-12-25') })
    ];
    expect(nextPreorderDate(items, TODAY)).toBeNull();
  });
});

describe('attentionItems', () => {
  it('lists services and nearby preorders by date, with undated services last', () => {
    const items = [
      makeItem('1'),
      makeItem('2'),
      makeItem('late', { purchaseInfo: preorder('2026-12-18') }),
      makeItem('edge', { purchaseInfo: preorder('2027-01-18', 15000) }),
      makeItem('far', { purchaseInfo: preorder('2027-01-19') }),
      makeItem('unknown', { purchaseInfo: preorder(null) })
    ];
    const cards = [makeCard('owned-1', null), makeCard('owned-2', '2026-12-12')];

    const result = attentionItems(items, cards, TODAY);

    expect(result.map((entry) => entry.title)).toEqual([
      'Model 2',
      'Model late',
      'Model edge',
      'Model 1'
    ]);
    expect(result[1]).toMatchObject({ isLate: true, balance: eur(12000) });
    expect(result[2]).toMatchObject({ isLate: false, balance: null });
  });

  it('skips services for sold models but keeps cards it cannot match', () => {
    const items = [makeItem('sold', { removedDate: '2026-10-01' })];
    const cards = [makeCard('owned-sold', '2026-12-01'), makeCard('elsewhere', '2026-12-01')];

    expect(attentionItems(items, cards, TODAY).map((entry) => entry.id)).toEqual([
      'card-elsewhere'
    ]);
  });
});
