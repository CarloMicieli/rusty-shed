import { describe, expect, it } from 'vitest';
import type { CollectionItemView, MaintenanceCardView, PurchaseInfo } from '#lib/bindings.ts';
import {
  findVehicleItem,
  groupMaintenance,
  toMaintenanceEntry
} from '#lib/features/maintenance/utils/maintenance-entries.ts';

const TODAY = new Date(2026, 11, 20);

const makeCard = (vehicle: string, nextMaintenanceDate: string | null, displayInfo = {}) =>
  ({
    id: `card-${vehicle}`,
    ownedRollingStockId: vehicle,
    nextMaintenanceDate,
    displayInfo
  }) as MaintenanceCardView;

const makeItem = (vehicle: string, overrides: Partial<CollectionItemView> = {}) =>
  ({
    id: `item-${vehicle}`,
    railwayModel: { description: `Model ${vehicle}` },
    removedDate: null,
    purchaseInfo: null,
    rollingStocks: [{ id: vehicle }],
    ...overrides
  }) as CollectionItemView;

const ids = (entries: { card: MaintenanceCardView }[]) =>
  entries.map((e) => e.card.ownedRollingStockId);

describe('groupMaintenance', () => {
  it('splits the cards by date, counting today as due, earliest first', () => {
    const groups = groupMaintenance(
      [
        makeCard('later', '2027-06-01'),
        makeCard('today', '2026-12-20'),
        makeCard('none', null),
        makeCard('soon', '2026-12-21'),
        makeCard('late', '2026-01-01')
      ],
      [],
      TODAY
    );

    expect(ids(groups.due)).toEqual(['late', 'today']);
    expect(ids(groups.upcoming)).toEqual(['soon', 'later']);
    expect(ids(groups.unscheduled)).toEqual(['none']);
  });

  it('leaves out models that were sold or deleted', () => {
    const groups = groupMaintenance(
      [
        makeCard('sold', '2026-01-01'),
        makeCard('deleted', '2026-01-01'),
        makeCard('kept', '2026-01-01')
      ],
      [
        makeItem('sold', { purchaseInfo: { kind: 'sold' } as PurchaseInfo }),
        makeItem('deleted', { removedDate: '2026-01-01' }),
        makeItem('kept')
      ],
      TODAY
    );

    expect(ids(groups.due)).toEqual(['kept']);
  });
});

describe('toMaintenanceEntry', () => {
  const info = { seriesCode: 'E.444', roadNumber: 'E.444.005', manufacturerName: 'ACME' };

  it('uses the model description and shows the vehicle without repeating the series', () => {
    const entry = toMaintenanceEntry(makeCard('a', null, info), makeItem('a'));
    expect(entry).toMatchObject({ title: 'Model a', vehicle: 'E.444.005' });
  });

  it('falls back to the vehicle when the model is not in the collection', () => {
    const entry = toMaintenanceEntry(makeCard('a', null, info), null);
    expect(entry).toMatchObject({ title: 'E.444 E.444.005', vehicle: null });
  });
});

describe('findVehicleItem', () => {
  it('finds the model a vehicle belongs to', () => {
    const items = [makeItem('a'), makeItem('b')];
    expect(findVehicleItem(items, 'b')).toBe(items[1]);
    expect(findVehicleItem(items, 'c')).toBeNull();
  });
});
