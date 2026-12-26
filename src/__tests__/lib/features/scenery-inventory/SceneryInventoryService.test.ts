import { beforeEach, describe, expect, it, vi } from 'vitest';
import type { SceneryProductArgs } from '#lib/bindings.ts';

const invoke = vi.hoisted(() => vi.fn());
vi.mock('@tauri-apps/api/core', () => ({ invoke }));

import * as service from '#lib/features/scenery-inventory/services/SceneryInventoryService.ts';
import { makeFullProduct } from './fixtures';

const answer = { id: 'answer' };
const refusal = { DatabaseError: { message: 'locked', error_id: 'e-1' } };
const { id: productId, ...fields } = makeFullProduct();
const product: SceneryProductArgs = fields;
const purchase = {
  inventoryId: 'inv-1',
  sceneryId: 's-1',
  quantity: 5,
  price: { amount: 500, currency: 'EUR' as const },
  sellerId: null,
  purchaseDate: '2025-03-08'
};
const stock = { inventoryId: 'inv-1', sceneryId: 's-1', quantity: 0 };

/** The commands that were called, with their arguments */
const calls = () => invoke.mock.calls.map(([command, args]) => [command, args]);

describe('SceneryInventoryService', () => {
  beforeEach(() => {
    invoke.mockReset();
  });

  it.each([
    ['get_scenery_kit_inventories', () => service.getSceneryInventories(), undefined],
    [
      'get_scenery_kit_inventory',
      () => service.getSceneryInventory('inv-1'),
      { id: 'inv-1', lang: 'en' }
    ],
    [
      'create_scenery_kit_inventory',
      () => service.createSceneryInventory({ name: 'New', description: null }),
      { input: { name: 'New', description: null } }
    ],
    [
      'rename_scenery_kit_inventory',
      () => service.renameSceneryInventory({ id: 'inv-1', newName: 'New' }),
      { input: { id: 'inv-1', newName: 'New' } }
    ],
    [
      'delete_scenery_kit_inventory',
      () => service.deleteSceneryInventory('inv-1'),
      { id: 'inv-1' }
    ],
    ['set_scenery_kit_item_quantity', () => service.setSceneryQuantity(stock), { input: stock }],
    ['get_scenery_kit_products', () => service.getSceneryProducts(), { lang: 'en' }],
    [
      'search_scenery_kit_products',
      () => service.searchSceneryProducts('water'),
      { query: 'water', lang: 'en' }
    ],
    [
      'create_scenery_kit_product',
      () => service.saveSceneryProduct(null, product),
      { input: product }
    ],
    [
      'delete_scenery_kit_purchase',
      () => service.deleteSceneryPurchase({ inventoryId: 'inv-1', purchaseId: 'p-1' }),
      { input: { inventoryId: 'inv-1', purchaseId: 'p-1' } }
    ]
  ])('%s returns the answer, or why it failed', async (command, call, args) => {
    invoke.mockResolvedValueOnce(answer);
    expect(await call()).toEqual({ ok: true, data: answer });
    expect(calls()).toEqual([[command, args]]);

    invoke.mockRejectedValueOnce(refusal);
    expect(await call()).toMatchObject({ ok: false, error: { kind: 'database' } });
  });

  it('returns the id of an updated product', async () => {
    invoke.mockResolvedValue(null);
    expect(await service.saveSceneryProduct(productId, product)).toEqual({
      ok: true,
      data: productId
    });
    expect(calls()).toEqual([['update_scenery_kit_product', { id: productId, input: product }]]);
  });

  it('adds a purchase without an id, and updates one with it', async () => {
    await service.saveSceneryPurchase(null, purchase);
    await service.saveSceneryPurchase('p-1', purchase);
    expect(calls()).toEqual([
      ['add_scenery_kit_purchase', { input: purchase }],
      ['update_scenery_kit_purchase', { purchaseId: 'p-1', input: purchase }]
    ]);
  });

  it('reads what each form needs, and fails when one part does', async () => {
    invoke.mockImplementation(async (command) => command);
    expect(await service.getSceneryPurchaseOptions()).toEqual({
      ok: true,
      data: { products: 'get_scenery_kit_products', sellers: 'get_sellers' }
    });
    expect(await service.getSceneryProductForm('s-1')).toEqual({
      ok: true,
      data: { manufacturers: 'get_manufacturers', product: 'get_scenery_kit_product' }
    });
    expect(await service.getSceneryProductForm(null)).toMatchObject({ data: { product: null } });

    invoke.mockImplementation(async (command) => {
      if (command === 'get_sellers' || command === 'get_manufacturers') throw refusal;
      return [];
    });
    expect(await service.getSceneryPurchaseOptions()).toMatchObject({ ok: false });
    expect(await service.getSceneryProductForm(null)).toMatchObject({ ok: false });
  });
});
