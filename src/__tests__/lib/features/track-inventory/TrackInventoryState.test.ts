import { beforeEach, describe, expect, it, vi } from 'vitest';

const service = vi.hoisted(() => ({
  getTrackInventories: vi.fn(),
  getTrackInventory: vi.fn(),
  createTrackInventory: vi.fn(),
  renameTrackInventory: vi.fn(),
  deleteTrackInventory: vi.fn(),
  setTrackQuantities: vi.fn(),
  removeTrack: vi.fn(),
  addTrackPurchase: vi.fn(),
  updateTrackPurchase: vi.fn(),
  deleteTrackPurchase: vi.fn()
}));
vi.mock('#lib/features/track-inventory/services/TrackInventoryService.ts', () => service);

import { TrackInventoryState } from '#lib/features/track-inventory/TrackInventoryState.svelte.ts';
import { makeTrackItem, makeTrackPurchase } from './fixtures';

const ok = <T>(data: T) => ({ ok: true, data });
const failure = { ok: false, error: { kind: 'database', message: 'locked', retryable: true } };
const list = (...ids: string[]) => ok(ids.map((id) => ({ id, name: id })));
const item = makeTrackItem('42410', 5, 1);

/** Holds back one answer until the test gives it */
function later() {
  let give = (_: unknown) => {};
  const answer = new Promise((resolve) => (give = resolve));
  return { answer, give };
}

describe('TrackInventoryState', () => {
  let state: TrackInventoryState;

  beforeEach(() => {
    vi.resetAllMocks();
    service.getTrackInventories.mockResolvedValue(list('main', 'yard'));
    service.getTrackInventory.mockImplementation(async (id: string) =>
      ok({ id, items: [item], purchases: [makeTrackPurchase('sold-out', '2026-01-31', 100)] })
    );
    state = new TrackInventoryState();
  });

  it('opens the first inventory, or none when there is none', async () => {
    expect(state.inventories).toBeNull();
    await state.load();
    expect(state.inventory?.id).toBe('main');

    service.getTrackInventories.mockResolvedValue(list());
    await state.load();
    expect(state.activeId).toBeNull();
    expect(state.inventory).toBeNull();
    expect(state.inventories).toEqual([]);
  });

  it('forgets the search and the open details in another inventory, but not after a load', async () => {
    await state.load();
    state.query = '42410';
    state.shownTrackId = item.track_id;
    await state.load();
    expect(state.query).toBe('42410');
    expect(state.shownItem).toEqual(item);

    await state.select('yard');
    expect(state.query).toBe('');
    expect(state.shownTrackId).toBeNull();
  });

  it('shows only the missing pieces, together with the search', async () => {
    const items = [item, makeTrackItem('1', 2, 5), makeTrackItem('2', 0, 1)];
    service.getTrackInventory.mockImplementation(async (id: string) =>
      ok({ id, items, purchases: [] })
    );
    const codes = () =>
      state.groups.flatMap((group) => group.items.map((found) => found.track_product.product_code));
    await state.load();
    expect(codes()).toEqual(['1', '2', '42410']);
    expect(state.filter.options[0]).toMatchObject({ count: 2, selected: false });

    state.filter.options[0].onSelect();
    expect(codes()).toEqual(['1', '2']);
    state.query = 'Straight 1';
    expect(codes()).toEqual(['1']);
    expect(state.filter.options[0]).toMatchObject({ count: 1, selected: true });

    state.query = 'Straight 42410';
    expect(state.groups).toEqual([]);
    state.clearFilters();
    expect(state.hasActiveFilters).toBe(false);
    expect(codes()).toHaveLength(3);

    state.missingOnly = true;
    await state.select('yard');
    expect(state.missingOnly).toBe(false);
  });

  it('still knows a product that has only purchases left', async () => {
    await state.load();
    state.shownTrackId = 'trn:track:sold-out';
    expect(state.shownItem).toBeUndefined();
    expect(state.shownProduct?.product_code).toBe('sold-out');
  });

  it('stays at the inventory chosen while the list was loading', async () => {
    await state.load();
    const { answer, give } = later();
    service.getTrackInventories.mockReturnValueOnce(answer);
    const loading = state.load();
    await state.select('yard');
    give(list('main', 'yard', 'attic'));
    await loading;
    expect(state.activeId).toBe('yard');
    expect(state.inventories).toHaveLength(3);
  });

  it('ignores a list that answers after a newer one', async () => {
    const { answer, give } = later();
    service.getTrackInventories.mockReturnValueOnce(answer);
    const old = state.load();
    await state.load();
    give(list('gone'));
    await old;
    expect(state.inventories).toHaveLength(2);
    expect(state.activeId).toBe('main');
  });

  it('tells why a load failed, until the next one', async () => {
    service.getTrackInventories.mockResolvedValueOnce(failure);
    await state.load();
    expect(state.error).toEqual(failure.error);
    await state.load();
    expect(state.error).toBeNull();
  });

  it('opens the inventory that was just created', async () => {
    service.createTrackInventory.mockResolvedValue(ok('yard'));
    expect(await state.create('Yard', '')).toMatchObject({ ok: true });
    expect(state.activeId).toBe('yard');
  });

  const purchase = { trackId: 't', quantity: 1, purchaseDate: '2026-01-01' };
  const price = { amount: 1, currency: 'EUR' as const };
  const changes: [keyof typeof service, () => Promise<{ ok: boolean }>][] = [
    ['createTrackInventory', () => state.create('A', '')],
    ['renameTrackInventory', () => state.rename('main', 'A')],
    ['deleteTrackInventory', () => state.delete('main')],
    ['removeTrack', () => state.removeTrack('main', 't')],
    ['addTrackPurchase', () => state.addPurchase({ id: 'main', unitPrice: price, ...purchase })],
    [
      'updateTrackPurchase',
      () => state.updatePurchase({ inventoryId: 'main', purchaseId: 'p', price, ...purchase })
    ],
    ['deleteTrackPurchase', () => state.deletePurchase('main', 'p')]
  ];

  it.each(changes)('%s loads again once saved, and returns a failure', async (name, change) => {
    service[name].mockResolvedValueOnce(ok('main'));
    expect((await change()).ok).toBe(true);
    expect(service.getTrackInventories).toHaveBeenCalledOnce();

    service[name].mockResolvedValueOnce(failure);
    expect(await change()).toEqual(failure);
    expect(service.getTrackInventories).toHaveBeenCalledOnce();
    expect(state.error).toBeNull();
  });

  it('saves only the quantities that changed, and loads again once saved', async () => {
    service.setTrackQuantities.mockResolvedValue(failure);
    expect(await state.setQuantities('main', item, 5, 3)).toEqual(failure);
    expect(service.setTrackQuantities).toHaveBeenCalledExactlyOnceWith({
      inventoryId: 'main',
      trackId: item.track_id,
      quantity: undefined,
      required: 3
    });
    expect(service.getTrackInventories).not.toHaveBeenCalled();

    service.setTrackQuantities.mockResolvedValue(ok(null));
    expect((await state.setQuantities('main', item, 5, 3)).ok).toBe(true);
    expect(service.getTrackInventories).toHaveBeenCalledOnce();
  });
});
