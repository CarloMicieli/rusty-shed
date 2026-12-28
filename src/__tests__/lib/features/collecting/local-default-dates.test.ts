import { render, screen, waitFor } from '@testing-library/svelte';
import { fireEvent } from '@testing-library/svelte';
import { afterEach, expect, it, vi } from 'vitest';
const { commands, invoke } = vi.hoisted(() => ({
  invoke: vi.fn(),
  commands: {
    getSellers: vi.fn().mockResolvedValue([]),
    getCollection: vi.fn().mockResolvedValue({ items: [] }),
    removeCollectionItem: vi.fn().mockResolvedValue('i'),
    getSettings: vi.fn().mockResolvedValue({ currency: 'EUR' }),
    purchaseWishlistItem: vi.fn().mockResolvedValue(null),
    sellCollectionItem: vi.fn().mockResolvedValue(null),
    addToWishlist: vi.fn(),
    getWishlists: vi.fn().mockResolvedValue([])
  }
}));
vi.mock('#lib/features/collecting/CollectionState.svelte.ts', async (importOriginal) =>
  (await import('../../../mocks/collection-context')).withCollectionContext(importOriginal)
);
vi.mock('#lib/bindings.ts', () => ({ commands }));
vi.mock('#lib/features/wishlists/WishlistState.svelte.ts', async (importOriginal) =>
  (await import('../../../mocks/wishlist-context')).withWishlistContext(importOriginal)
);
vi.mock('@tauri-apps/api/core', () => ({ invoke }));
import PurchaseDialog from '#lib/features/wishlists/components/PurchaseDialog.svelte';
import CollectionItemDetails from '#lib/features/collecting/components/CollectionItemDetails.svelte';
import SellCollectionItemDialog from '#lib/features/collecting/components/SellCollectionItemDialog.svelte';
import {
  createCollectionState,
  getCollectionContext
} from '#lib/features/collecting/CollectionState.svelte.ts';
import { createWishlistState } from '#lib/features/wishlists/WishlistState.svelte.ts';
import type { CollectionItemView } from '#lib/bindings.ts';
import * as m from '#lib/paraglide/messages.js';
afterEach(() => {
  vi.useRealTimers();
  vi.unstubAllEnvs();
});
const freeze = () => {
  vi.stubEnv('TZ', 'Europe/Rome');
  vi.useFakeTimers({ toFake: ['Date'] });
  vi.setSystemTime(new Date(2026, 5, 16, 0, 30));
};
it('proposes the local date for a purchase', async () => {
  freeze();
  render(PurchaseDialog, {
    open: true,
    wishlistId: 'w',
    wishlistItemId: 'i',
    itemName: 'X',
    initialPriceAmount: 100,
    onClose: vi.fn(),
    onSuccess: vi.fn()
  });
  await waitFor(() => expect(document.querySelector('form')).not.toBeNull());
  await fireEvent.submit(document.querySelector('form')!);
  await waitFor(() => expect(commands.purchaseWishlistItem).toHaveBeenCalled());
  expect(commands.purchaseWishlistItem.mock.calls[0][0].purchaseDate).toBe('2026-06-16');
});
it('removes an item on the local date', async () => {
  freeze();
  commands.getCollection.mockResolvedValue({
    items: [{ id: 'i', railwayModel: { category: 'LOCOMOTIVES' }, rollingStocks: [] }]
  });
  const s = createCollectionState();
  await s.forceRefresh();
  await s.deleteItem('i');
  expect(commands.removeCollectionItem.mock.calls[0][0].removedDate).toBe('2026-06-16');
});
it('sells an item on the local date', async () => {
  freeze();
  render(SellCollectionItemDialog, { open: true, itemId: 'i', onClose: vi.fn() });
  const price = await screen.findByLabelText(m.collection_item_sale_price());
  await fireEvent.input(price, { target: { value: '10' } });
  await fireEvent.blur(price);
  await fireEvent.click(
    screen.getByRole('button', { name: m.collection_item_sell_dialog_submit() })
  );
  await waitFor(() => expect(commands.sellCollectionItem).toHaveBeenCalled());
  expect(commands.sellCollectionItem.mock.calls[0][0].saleDate).toBe('2026-06-16');
});
it('receives a preorder on the local date', async () => {
  freeze();
  const receive = vi
    .spyOn(getCollectionContext(), 'receivePreorder')
    .mockResolvedValue({ ok: true, data: null });
  const item = {
    id: 'i',
    removedDate: null,
    notes: null,
    rollingStocks: [],
    purchaseInfo: {
      kind: 'preOrdered',
      data: {
        deposit: { amount: 2000, currency: 'EUR' },
        totalPrice: { amount: 5000, currency: 'EUR' },
        expectedDate: '2027-01-15'
      }
    }
  } as unknown as CollectionItemView;
  render(CollectionItemDetails, { item, seller: null });
  await fireEvent.click(screen.getByRole('button', { name: m.collection_item_receive_action() }));
  expect(receive).toHaveBeenCalledWith({ itemId: 'i', receivedDate: '2026-06-16' });
});
it('leaves the date of a new wishlist item to the backend', async () => {
  freeze();
  commands.addToWishlist.mockReturnValue(new Promise(() => {}));
  const wishlists = createWishlistState();
  wishlists.itemsByWishlist['w'] = [];
  void wishlists.addItem('w', 'model');
  await waitFor(() => expect(commands.addToWishlist).toHaveBeenCalledOnce());
  expect(commands.addToWishlist.mock.calls[0][0].addedDate).toBeNull();
  // Nothing dated by the page is on screen in the meantime
  expect(wishlists.itemsByWishlist['w']).toEqual([]);
});
