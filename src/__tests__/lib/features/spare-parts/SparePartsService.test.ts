import { beforeEach, describe, expect, it, vi } from 'vitest';
import type { SpareProductArgs, SparePurchaseArgs } from '#lib/bindings.ts';

const invoke = vi.hoisted(() => vi.fn());
vi.mock('@tauri-apps/api/core', () => ({ invoke }));

import * as service from '#lib/features/spare-parts/services/SparePartsService.ts';
import { stockError } from './fixtures';

const answer = { id: 'answer' };
const refusal = { DatabaseError: { message: 'locked', error_id: 'e-1' } };
const product: SpareProductArgs = {
  name: 'Close couplers',
  manufacturerId: 'roco',
  description: null,
  partType: 'COUPLERS',
  packageSize: 50
};
const purchase: SparePurchaseArgs = {
  sellerId: 'shop',
  quantity: 2,
  unitPrice: { amount: 800, currency: 'EUR' },
  purchaseDate: '2026-01-10'
};

/** The commands that were called, with their arguments */
const calls = () => invoke.mock.calls.map(([command, args]) => [command, args]);

describe('SparePartsService', () => {
  beforeEach(() => {
    invoke.mockReset();
  });

  it.each([
    ['get_spare_products', () => service.getSpareProducts(), undefined],
    ['get_spare_product_history', () => service.getSpareProductHistory('a'), { id: 'a' }],
    ['create_spare_product', () => service.saveSpareProduct(null, product), { input: product }],
    ['delete_spare_product', () => service.deleteSpareProduct('a'), { id: 'a' }],
    [
      'delete_spare_purchase',
      () => service.deleteSparePurchase({ spareProductId: 'a', purchaseId: 'p' }),
      { input: { spareProductId: 'a', purchaseId: 'p' } }
    ],
    ['get_manufacturers', () => service.getSparePartManufacturers(), undefined]
  ])('%s returns the answer, or why it failed', async (command, call, args) => {
    invoke.mockResolvedValueOnce(answer);
    expect(await call()).toEqual({ ok: true, data: answer });
    expect(calls()).toEqual([[command, args]]);

    invoke.mockRejectedValueOnce(refusal);
    expect(await call()).toMatchObject({ ok: false, error: { kind: 'database' } });
  });

  it('returns the id of an updated product', async () => {
    invoke.mockResolvedValue(null);
    expect(await service.saveSpareProduct('a', product)).toEqual({ ok: true, data: 'a' });
    expect(calls()).toEqual([['update_spare_product', { input: { id: 'a', product } }]]);
  });

  it('adds a purchase without an id, and updates one with it', async () => {
    await service.saveSparePurchase('a', null, purchase);
    await service.saveSparePurchase('a', 'p', purchase);
    expect(calls()).toEqual([
      ['add_spare_purchase', { input: { spareProductId: 'a', purchase } }],
      ['update_spare_purchase', { input: { spareProductId: 'a', purchaseId: 'p', purchase } }]
    ]);
  });

  it('keeps the numbers of a stock that is not enough', async () => {
    invoke.mockRejectedValue(stockError('error_pieces_already_used', 3, 47));
    expect(await service.saveSparePurchase('a', 'p', purchase)).toMatchObject({
      ok: false,
      error: {
        kind: 'validation',
        issues: {
          quantity: [{ code: 'error_pieces_already_used', params: { available: 3, missing: 47 } }]
        }
      }
    });
  });

  it('reads the options of the purchase form together, and fails when one does', async () => {
    invoke.mockImplementation(async (command) => command);
    expect(await service.getSparePurchaseOptions()).toEqual({
      ok: true,
      data: { products: 'get_spare_products', sellers: 'get_sellers' }
    });
    invoke.mockImplementation(async (command) => {
      if (command === 'get_sellers') throw refusal;
      return [];
    });
    expect(await service.getSparePurchaseOptions()).toMatchObject({ ok: false });
  });
});
