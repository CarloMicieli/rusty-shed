import { beforeEach, describe, expect, it, vi } from 'vitest';
import type { CreateTrackProductArgs } from '#lib/bindings.ts';

const invoke = vi.hoisted(() => vi.fn());
vi.mock('@tauri-apps/api/core', () => ({ invoke }));

import * as service from '#lib/features/track-inventory/services/TrackInventoryService.ts';

const answer = { id: 'answer' };
const refusal = { DatabaseError: { message: 'locked', error_id: 'e-1' } };
const price = { amount: 500, currency: 'EUR' as const };
const purchase = {
  trackId: 'track-1',
  quantity: 5,
  sellerId: null,
  purchaseDate: '2025-03-08'
};
const product: CreateTrackProductArgs = {
  lang: 'en',
  manufacturerId: 'mfg-1',
  productCode: 'T-100',
  description: 'New Track',
  details: null,
  trackType: 'STRAIGHT',
  trackCode: 'CODE_83',
  withRoadbed: false,
  length: null,
  radius: null
};
const none = { inventoryId: 'inv-1', trackId: 'track-1', quantity: 0 };

/** The commands that were called, with their arguments */
const calls = () => invoke.mock.calls.map(([command, args]) => [command, args]);

describe('TrackInventoryService', () => {
  beforeEach(() => {
    invoke.mockReset();
  });

  it.each([
    ['get_railway_track_inventories', () => service.getTrackInventories(), undefined],
    [
      'get_railway_track_inventory',
      () => service.getTrackInventory('inv-1'),
      { id: 'inv-1', lang: 'en' }
    ],
    ['get_railway_track_products', () => service.getTrackProducts(), { lang: 'en' }],
    [
      'create_railway_track_inventory',
      () => service.createTrackInventory({ name: 'New', description: null }),
      { input: { name: 'New', description: null } }
    ],
    [
      'rename_railway_track_inventory',
      () => service.renameTrackInventory({ id: 'inv-1', newName: 'New' }),
      { input: { id: 'inv-1', newName: 'New' } }
    ],
    [
      'delete_railway_track_inventory',
      () => service.deleteTrackInventory('inv-1'),
      { id: 'inv-1' }
    ],
    ['create_railway_track_product', () => service.createTrackProduct(product), { input: product }],
    [
      'add_railway_track_purchase',
      () => service.addTrackPurchase({ id: 'inv-1', unitPrice: price, ...purchase }),
      { input: { id: 'inv-1', unitPrice: price, ...purchase } }
    ],
    [
      'update_railway_track_purchase',
      () =>
        service.updateTrackPurchase({
          inventoryId: 'inv-1',
          purchaseId: 'p-1',
          price,
          ...purchase
        }),
      { input: { inventoryId: 'inv-1', purchaseId: 'p-1', price, ...purchase } }
    ],
    [
      'delete_railway_track_purchase',
      () => service.deleteTrackPurchase({ inventoryId: 'inv-1', purchaseId: 'p-1' }),
      { input: { inventoryId: 'inv-1', purchaseId: 'p-1' } }
    ],
    [
      'set_railway_track_item_quantities',
      () => service.removeTrack('inv-1', 'track-1'),
      { input: none }
    ]
  ])('%s returns the answer, or why it failed', async (command, call, args) => {
    invoke.mockResolvedValueOnce(answer);
    expect(await call()).toEqual({ ok: true, data: answer });
    expect(calls()).toEqual([[command, args]]);

    invoke.mockRejectedValueOnce(refusal);
    expect(await call()).toMatchObject({ ok: false, error: { kind: 'database' } });
  });

  it('saves both quantities with one command, also when they are zero', async () => {
    const args = { inventoryId: 'inv-1', trackId: 'track-1', quantity: 5, required: 0 };
    invoke.mockResolvedValueOnce(null);
    expect(await service.setTrackQuantities(args)).toEqual({ ok: true, data: null });
    expect(calls()).toEqual([['set_railway_track_item_quantities', { input: args }]]);

    invoke.mockRejectedValueOnce(refusal);
    expect(await service.setTrackQuantities(args)).toMatchObject({ ok: false });
  });

  it('reads the options of the purchase form together, and fails when one does', async () => {
    invoke.mockImplementation(async (command) => [command]);
    expect(await service.getTrackPurchaseOptions()).toEqual({
      ok: true,
      data: {
        products: ['get_railway_track_products'],
        sellers: ['get_sellers'],
        manufacturers: ['get_manufacturers']
      }
    });
    invoke.mockImplementation(async (command) => {
      if (command === 'get_sellers') throw refusal;
      return [];
    });
    expect(await service.getTrackPurchaseOptions()).toMatchObject({ ok: false });
  });
});
