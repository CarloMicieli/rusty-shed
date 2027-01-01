import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';

const service = vi.hoisted(() => ({
  getSceneryInventories: vi.fn(),
  getSceneryInventory: vi.fn(),
  createSceneryInventory: vi.fn(),
  renameSceneryInventory: vi.fn(),
  deleteSceneryInventory: vi.fn(),
  setSceneryQuantity: vi.fn(),
  searchSceneryProducts: vi.fn(),
  saveSceneryPurchase: vi.fn(),
  deleteSceneryPurchase: vi.fn(),
  getSceneryProductForm: vi.fn()
}));
vi.mock('#lib/features/scenery-inventory/services/SceneryInventoryService.ts', () => service);

import { SceneryProductEditor } from '#lib/features/scenery-inventory/components/SceneryFormStates.svelte.ts';
import { SceneryInventoryState } from '#lib/features/scenery-inventory/SceneryInventoryState.svelte.ts';
import { makeItem, makePurchase } from './fixtures';

const ok = <T>(data: T) => ({ ok: true, data });
const failure = { ok: false, error: { kind: 'database', message: 'locked', retryable: true } };
const kit = makeItem('110', 5);
const paint = makeItem('paint', 2);

/** Holds back one answer until the test gives it */
function later() {
  let give = (_: unknown) => {};
  const answer = new Promise((resolve) => (give = resolve));
  return { answer, give };
}

describe('SceneryInventoryState', () => {
  let state: SceneryInventoryState;

  beforeEach(() => {
    vi.useFakeTimers();
    vi.resetAllMocks();
    service.getSceneryInventories.mockResolvedValue(ok([{ id: 'main' }, { id: 'box' }]));
    service.getSceneryInventory.mockImplementation(async (id: string) =>
      ok({ id, items: [kit, paint], purchases: [makePurchase('p', 'sold-out', '2026-01-31')] })
    );
    service.searchSceneryProducts.mockResolvedValue(ok([paint.product.id]));
    state = new SceneryInventoryState();
  });
  afterEach(() => {
    vi.useRealTimers();
  });

  it('shows the last answer when an inventory is selected again before its first one', async () => {
    await state.load();
    const answers = [later(), later(), later()];
    for (const { answer } of answers) service.getSceneryInventory.mockReturnValueOnce(answer);
    const selections = ['box', 'main', 'box'].map((id) => state.select(id));
    answers[2].give(ok({ id: 'box', name: 'new', items: [], purchases: [] }));
    answers[0].give(ok({ id: 'box', name: 'old', items: [], purchases: [] }));
    answers[1].give(failure);
    await Promise.all(selections);
    expect(state.inventory?.name).toBe('new');
    expect(state.error).toBeNull();
  });

  it('searches once typing stops', async () => {
    await state.load();
    state.query = 'pai';
    await vi.advanceTimersByTimeAsync(100);
    state.query = 'paint';
    await vi.advanceTimersByTimeAsync(199);
    expect(service.searchSceneryProducts).not.toHaveBeenCalled();
    await vi.advanceTimersByTimeAsync(1);
    expect(service.searchSceneryProducts).toHaveBeenCalledExactlyOnceWith('paint');
    expect(state.items).toEqual([paint]);

    state.query = '';
    expect(state.items).toEqual([kit, paint]);
  });

  it('searches again after a load, and forgets the search in another inventory', async () => {
    await state.load();
    state.query = 'paint';
    await vi.advanceTimersByTimeAsync(200);
    service.searchSceneryProducts.mockResolvedValue(ok([kit.product.id]));
    await state.load();
    await vi.advanceTimersByTimeAsync(0);
    expect(state.items).toEqual([kit]);

    state.shownProductId = kit.product.id;
    state.filters.toggle('category', 'NONE');
    expect(state.hasActiveFilters).toBe(true);
    await state.select('box');
    expect(state.hasActiveFilters).toBe(false);
    expect(state.query).toBe('');
    expect(state.shownProductId).toBeNull();
    expect(state.items).toEqual([kit, paint]);
  });

  it('keeps the products when a search fails, and tells why until the next one', async () => {
    await state.load();
    service.searchSceneryProducts.mockResolvedValueOnce(failure);
    state.query = 'paint';
    await vi.advanceTimersByTimeAsync(200);
    expect(state.searchError).toEqual(failure.error);
    expect(state.items).toHaveLength(2);
    expect(state.error).toBeNull();
    state.query = 'paints';
    expect(state.searchError).toBeNull();
  });

  it('ignores the answer of a search once the page is closed', async () => {
    await state.load();
    const { answer, give } = later();
    service.searchSceneryProducts.mockReturnValueOnce(answer);
    state.query = 'paint';
    await vi.advanceTimersByTimeAsync(200);
    state.cancelSearch();
    give(failure);
    await vi.advanceTimersByTimeAsync(0);
    expect(state.searchError).toBeNull();
  });

  it('still knows a product that has only purchases left', async () => {
    await state.load();
    state.shownProductId = makeItem('sold-out', 0).product.id;
    expect(state.shownItem).toBeUndefined();
    expect(state.shownProduct?.productCode).toBe('sold-out');
  });

  it('opens the inventory that was just created', async () => {
    service.createSceneryInventory.mockResolvedValue(ok('box'));
    expect(await state.create('Box', '')).toEqual(ok('box'));
    expect(service.createSceneryInventory).toHaveBeenCalledWith({ name: 'Box', description: null });
    expect(state.activeId).toBe('box');
  });

  const purchase = {
    inventoryId: 'main',
    sceneryId: 's',
    quantity: 1,
    price: { amount: 1, currency: 'EUR' as const },
    sellerId: null,
    purchaseDate: '2026-01-01'
  };
  const changes: [keyof typeof service, () => Promise<{ ok: boolean }>][] = [
    ['createSceneryInventory', () => state.create('A', '')],
    ['renameSceneryInventory', () => state.rename('main', 'A')],
    ['deleteSceneryInventory', () => state.delete('main')],
    ['setSceneryQuantity', () => state.setQuantity('main', 's', 3)],
    ['saveSceneryPurchase', () => state.savePurchase(null, purchase)],
    ['deleteSceneryPurchase', () => state.deletePurchase('main', 'p')]
  ];

  it.each(changes)('%s loads again once saved, and returns a failure', async (name, change) => {
    service[name].mockResolvedValueOnce(ok('main'));
    expect((await change()).ok).toBe(true);
    expect(service.getSceneryInventories).toHaveBeenCalledOnce();

    service[name].mockResolvedValueOnce(failure);
    expect(await change()).toEqual(failure);
    expect(service.getSceneryInventories).toHaveBeenCalledOnce();
    expect(state.error).toBeNull();
  });
});

describe('SceneryProductEditor', () => {
  it('gives the form only the product that was asked for last', async () => {
    vi.spyOn(console, 'error').mockImplementation(() => {});
    const editor = new SceneryProductEditor();
    const show = vi.fn();
    const { answer, give } = later();
    service.getSceneryProductForm.mockReturnValueOnce(answer);
    const old = editor.load('a', show);
    service.getSceneryProductForm.mockResolvedValueOnce(ok({ manufacturers: [], product: 'b' }));
    await editor.load('b', show);
    give(ok({ manufacturers: [], product: 'a' }));
    await old;
    expect(show).toHaveBeenCalledExactlyOnceWith('b');

    service.getSceneryProductForm.mockResolvedValueOnce(failure);
    await editor.load('c', show);
    expect(editor.hasFailed).toBe(true);
    expect(editor.isLoading).toBe(false);
    expect(show).toHaveBeenCalledOnce();
  });
});
