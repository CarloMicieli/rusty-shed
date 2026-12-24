import { render, screen, waitFor } from '@testing-library/svelte';
import { fireEvent } from '@testing-library/svelte';
import { afterEach, expect, it, vi } from 'vitest';
const { commands, invoke } = vi.hoisted(() => ({
  invoke: vi.fn(),
  commands: {
    getSellers: vi.fn().mockResolvedValue([]),
    getSettings: vi.fn().mockResolvedValue({ currency: 'EUR' }),
    purchaseWishlistItem: vi.fn().mockResolvedValue(null),
    sellCollectionItem: vi.fn().mockResolvedValue(null)
  }
}));
vi.mock('$lib/bindings', () => ({ commands }));
vi.mock('@tauri-apps/api/core', () => ({ invoke }));
import PurchaseDialog from '$lib/features/wishlists/components/PurchaseDialog.svelte';
import CollectionItemDetails from '$lib/features/collection/components/CollectionItemDetails.svelte';
import SellCollectionItemDialog from '$lib/features/collection/components/SellCollectionItemDialog.svelte';
import {
  collectionState,
  createCollectionState
} from '$lib/features/collection/CollectionState.svelte';
import { CollectionService } from '$lib/features/collection/services/CollectionService.svelte';
import { createWishlistState } from '$lib/features/wishlists/WishlistState.svelte';
import type { CollectionItemView } from '$lib/bindings';
import * as m from '$lib/paraglide/messages.js';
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
  invoke.mockImplementation(async (c: string) =>
    c === 'get_collection'
      ? { items: [{ id: 'i', railwayModel: { category: 'LOCOMOTIVES' }, rollingStocks: [] }] }
      : 'i'
  );
  const s = createCollectionState();
  await s.forceRefresh();
  await s.deleteItem('i');
  expect(invoke.mock.calls.find(([c]) => c === 'remove_collection_item')![1].args.removedDate).toBe(
    '2026-06-16'
  );
});
it('removes an item on the local date through the service', async () => {
  freeze();
  invoke.mockReset();
  invoke.mockImplementation(async (c: string) =>
    c === 'get_collection'
      ? { items: [{ id: 'i', railwayModel: { category: 'LOCOMOTIVES' }, rollingStocks: [] }] }
      : 'i'
  );
  const service = new CollectionService();
  await service.fetchCollection();
  await service.deleteItem('i');
  expect(invoke.mock.calls.find(([c]) => c === 'remove_collection_item')![1].args.removedDate).toBe(
    '2026-06-16'
  );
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
  const receive = vi.spyOn(collectionState, 'receivePreorder').mockResolvedValue(true);
  const item = {
    id: 'i',
    removedDate: null,
    notes: null,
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
it('shows the local date on a wishlist item while it is being added', async () => {
  freeze();
  invoke.mockReset();
  invoke.mockReturnValue(new Promise(() => {}));
  const wishlists = createWishlistState();
  void wishlists.addItem('w', 'model');
  await waitFor(() => expect(wishlists.itemsByWishlist['w']).toHaveLength(1));
  expect(wishlists.itemsByWishlist['w'][0].addedDate).toBe('2026-06-16');
});
