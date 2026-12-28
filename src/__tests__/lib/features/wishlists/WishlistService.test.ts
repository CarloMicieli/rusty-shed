import { beforeEach, describe, expect, it, vi } from 'vitest';

const invoke = vi.hoisted(() => vi.fn());
vi.mock('@tauri-apps/api/core', () => ({ invoke }));

import * as service from '#lib/features/wishlists/services/WishlistService.ts';

const price = { wishlistId: 'w', itemId: 'i', priceId: 'p' };
const tracked = {
  wishlistId: 'w',
  itemId: 'i',
  sellerId: 's',
  priceAmount: 100,
  priceCurrency: 'EUR',
  observedOn: '2026-01-01'
} as const;
const move = { itemId: 'i', wishlistId: 'w', destinationWishlistId: 'x' };
const model = { id: 'm' };

describe('WishlistService', () => {
  beforeEach(() => invoke.mockReset());

  it.each([
    ['get_wishlists', () => service.getWishlists(), undefined],
    ['get_wishlist_by_id', () => service.getWishlist('w'), { id: 'w', lang: 'en' }],
    ['get_railway_model_by_id', () => service.getModel('m'), { railwayModelId: 'm', lang: 'en' }],
    ['create_wishlist', () => service.createWishlist({ name: 'A' }), { input: { name: 'A' } }],
    [
      'rename_wishlist',
      () => service.renameWishlist({ wishlistId: 'w', name: 'A' }),
      { input: { wishlistId: 'w', name: 'A' } }
    ],
    ['delete_wishlist', () => service.deleteWishlist('w'), { id: 'w' }],
    ['set_default_wishlist', () => service.setDefaultWishlist('w'), { id: 'w' }],
    ['remove_from_wishlist', () => service.removeItem('i'), { itemId: 'i' }],
    ['move_item_to_list', () => service.moveItem(move), { input: move }],
    ['track_wishlist_price', () => service.trackPrice(tracked), { args: tracked }],
    ['remove_wishlist_price', () => service.removePrice(price), { args: price }],
    ['get_sellers', () => service.getSellers(), undefined],
    ['get_manufacturers', () => service.getManufacturers(), undefined]
  ])('%s returns the answer, or why it failed', async (command, call, args) => {
    invoke.mockResolvedValueOnce(model);
    expect(await call()).toEqual({ ok: true, data: model });
    expect(invoke.mock.calls[0].slice(0, 2)).toEqual([command, args]);

    invoke.mockRejectedValueOnce({ DatabaseError: { message: 'locked', error_id: 'e-1' } });
    expect(await call()).toMatchObject({ ok: false, error: { kind: 'database' } });
  });
});
