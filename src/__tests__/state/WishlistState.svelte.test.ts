import { describe, it, expect, vi, beforeEach } from 'vitest';

vi.mock('@tauri-apps/api/core', () => ({
  invoke: vi.fn()
}));

vi.mock('#lib/toaster.ts', () => ({
  toaster: {
    loading: vi.fn().mockReturnValue('toast-id'),
    success: vi.fn(),
    info: vi.fn(),
    error: vi.fn(),
    dismiss: vi.fn()
  }
}));

vi.mock('#lib/paraglide/messages.js', () => ({
  collection_toast_loading: () => 'Loading...',
  collection_toast_success: () => 'Success',
  collection_toast_error: () => 'Error',
  collection_toast_retry: () => 'Retry',
  railway_model_field_delivery_date: () => 'Delivery Date',
  add_model_missing_details_filled: ({ code, details }: { code: string; details: string }) =>
    `${code} completed: ${details}`,
  purchase_dialog_success: () => 'Purchase recorded'
}));

import { invoke } from '@tauri-apps/api/core';
import { toaster } from '#lib/toaster.ts';
import { createWishlistState } from '#lib/features/wishlists/WishlistState.svelte.ts';
import type { WishlistItem, WishlistPreview } from '#lib/bindings.ts';

const mockInvoke = vi.mocked(invoke);

// ─── helpers ──────────────────────────────────────────────────────────────

function makePreview(id: string, isDefault = false): WishlistPreview {
  return {
    id,
    name: `Wishlist ${id}`,
    notes: null,
    isDefault,
    count: 0,
    updatedAt: '2026-01-01T00:00:00Z',
    totalValue: {}
  };
}

function makeItem(id: string, railwayModelId = 'model-1'): WishlistItem {
  return {
    id,
    railwayModelId,
    priority: 'NORMAL' as WishlistItem['priority'],
    status: 'WANTED' as WishlistItem['status'],
    addedDate: '2026-01-01',
    removedDate: null,
    notes: null,
    desiredPrice: null,
    purchasedPrice: null,
    trackedPrices: []
  };
}

// ─── tests ────────────────────────────────────────────────────────────────

describe('WishlistState', () => {
  beforeEach(() => {
    vi.clearAllMocks();
  });

  it('starts with empty state', () => {
    const state = createWishlistState();
    expect(state.wishlists).toHaveLength(0);
    expect(state.activeWishlistId).toBeNull();
    expect(state.isLoading).toBe(false);
    expect(state.defaultWishlist).toBeNull();
    expect(state.activeWishlist).toBeNull();
    expect(state.wishlistItems).toHaveLength(0);
  });

  describe('$derived defaultWishlist', () => {
    it('resolves to the wishlist marked isDefault', async () => {
      const previews = [makePreview('w1'), makePreview('w2', true), makePreview('w3')];
      mockInvoke.mockResolvedValueOnce(previews);

      const state = createWishlistState();
      await state.fetchWishlists();

      expect(state.defaultWishlist?.id).toBe('w2');
    });

    it('returns null when no default wishlist is set', async () => {
      const previews = [makePreview('w1'), makePreview('w2')];
      mockInvoke.mockResolvedValueOnce(previews);

      const state = createWishlistState();
      await state.fetchWishlists();

      expect(state.defaultWishlist).toBeNull();
    });
  });

  describe('$derived activeWishlist', () => {
    it('resolves to the active wishlist by ID', async () => {
      const previews = [makePreview('w1'), makePreview('w2')];
      mockInvoke.mockResolvedValueOnce(previews);
      // selectWishlist will also load items via get_wishlist_by_id
      mockInvoke.mockResolvedValueOnce({ id: 'w2', name: 'Wishlist w2', items: [] });

      const state = createWishlistState();
      await state.fetchWishlists();
      await state.selectWishlist('w2');

      expect(state.activeWishlist?.id).toBe('w2');
    });

    it('returns null when no wishlist is selected', async () => {
      const state = createWishlistState();
      expect(state.activeWishlist).toBeNull();
    });
  });

  describe('$derived wishlistItems', () => {
    it('returns items for the active wishlist', async () => {
      const previews = [makePreview('w1')];
      const item = makeItem('i1');
      mockInvoke.mockResolvedValueOnce(previews);
      mockInvoke.mockResolvedValueOnce({ id: 'w1', name: 'Wishlist w1', items: [item] });

      const state = createWishlistState();
      await state.fetchWishlists();
      await state.selectWishlist('w1');

      expect(state.wishlistItems).toHaveLength(1);
      expect(state.wishlistItems[0].id).toBe('i1');
    });

    it('returns empty array when no wishlist is active', () => {
      const state = createWishlistState();
      expect(state.wishlistItems).toHaveLength(0);
    });
  });

  describe('fetchWishlists', () => {
    it('populates wishlists', async () => {
      const previews = [makePreview('w1'), makePreview('w2')];
      mockInvoke.mockResolvedValueOnce(previews);

      const state = createWishlistState();
      await state.fetchWishlists();

      expect(state.wishlists).toHaveLength(2);
    });

    it('auto-selects default wishlist as activeWishlistId', async () => {
      const previews = [makePreview('w1'), makePreview('w2', true)];
      mockInvoke.mockResolvedValueOnce(previews);

      const state = createWishlistState();
      await state.fetchWishlists();

      expect(state.activeWishlistId).toBe('w2');
    });

    it('handles fetch error gracefully', async () => {
      mockInvoke.mockRejectedValueOnce({ DatabaseError: 'Connection failed' });

      const state = createWishlistState();
      await state.fetchWishlists();

      expect(state.wishlists).toHaveLength(0);
      expect(state.isLoading).toBe(false);
    });

    it('auto-selects the only wishlist when no default exists', async () => {
      const previews = [makePreview('single')];
      mockInvoke
        .mockResolvedValueOnce(previews)
        .mockResolvedValueOnce({ id: 'single', name: 'Wishlist single', items: [] });

      const state = createWishlistState();
      await state.fetchWishlists();

      expect(state.activeWishlistId).toBe('single');
      expect(mockInvoke).toHaveBeenCalledWith('get_wishlist_by_id', { id: 'single' });
    });
  });

  describe('selectWishlist', () => {
    it('sets activeWishlistId and loads items', async () => {
      const previews = [makePreview('w1')];
      mockInvoke.mockResolvedValueOnce(previews);
      mockInvoke.mockResolvedValueOnce({ id: 'w1', name: 'Wishlist w1', items: [] });

      const state = createWishlistState();
      await state.fetchWishlists();
      await state.selectWishlist('w1');

      expect(state.activeWishlistId).toBe('w1');
    });

    describe('loadWishlistItems', () => {
      it('keeps existing state when loading items fails', async () => {
        mockInvoke.mockRejectedValueOnce({ Unknown: 'load failed' });
        const state = createWishlistState();

        await state.loadWishlistItems('wl-err');

        expect(state.itemsByWishlist['wl-err']).toBeUndefined();
      });
    });

    it('does not re-load items when already loaded', async () => {
      const previews = [makePreview('w1')];
      mockInvoke.mockResolvedValueOnce(previews);
      mockInvoke.mockResolvedValueOnce({ id: 'w1', name: 'Wishlist w1', items: [] });

      const state = createWishlistState();
      await state.fetchWishlists();
      await state.selectWishlist('w1');
      await state.selectWishlist('w1'); // second call — should not invoke again

      // Only 2 invocations: fetchWishlists + selectWishlist (first time)
      expect(mockInvoke).toHaveBeenCalledTimes(2);
    });
  });

  describe('createWishlist', () => {
    it('adds the wishlist once it is saved', async () => {
      const created = makePreview('w-new');
      mockInvoke.mockResolvedValueOnce(created).mockResolvedValueOnce([created]);

      const state = createWishlistState();
      const result = await state.createWishlist('New Wishlist');

      expect(state.wishlists).toHaveLength(1);
      expect(state.wishlists[0].id).toBe('w-new');
      expect(result).toBeTruthy();
    });

    it('adds no wishlist on failure', async () => {
      mockInvoke.mockRejectedValueOnce({ Unknown: 'Server error' });

      const state = createWishlistState();
      const result = await state.createWishlist('Bad Wishlist');

      expect(state.wishlists).toHaveLength(0);
      expect(result).toBeNull();
    });
  });

  describe('deleteWishlist', () => {
    it('removes the wishlist once it is deleted', async () => {
      const previews = [makePreview('w1'), makePreview('w2')];
      mockInvoke.mockResolvedValueOnce(previews);
      mockInvoke.mockResolvedValueOnce(null); // delete_wishlist
      mockInvoke.mockResolvedValueOnce([previews[1]]);

      const state = createWishlistState();
      await state.fetchWishlists();
      await state.deleteWishlist('w1');

      expect(state.wishlists).toHaveLength(1);
      expect(state.wishlists[0].id).toBe('w2');
    });

    it('keeps the wishlist on failure', async () => {
      const previews = [makePreview('w1'), makePreview('w2')];
      mockInvoke.mockResolvedValueOnce(previews);
      mockInvoke.mockRejectedValueOnce({ DatabaseError: 'Constraint error' });

      const state = createWishlistState();
      await state.fetchWishlists();
      await state.deleteWishlist('w1');

      expect(state.wishlists).toHaveLength(2);
    });
  });

  describe('addItem', () => {
    it('adds the item once it is saved', async () => {
      const realItem = makeItem('real-id', 'model-42');
      mockInvoke
        .mockResolvedValueOnce(realItem)
        .mockResolvedValueOnce({ id: 'w1', items: [realItem] })
        .mockResolvedValueOnce([makePreview('w1')]);

      const state = createWishlistState();
      state.itemsByWishlist['w1'] = [];
      const result = await state.addItem('w1', 'model-42');

      expect(state.itemsByWishlist['w1']).toHaveLength(1);
      expect(result).toBeTruthy();
    });

    it('adds no item on failure', async () => {
      mockInvoke.mockRejectedValueOnce({ Unknown: 'Not allowed' });

      const state = createWishlistState();
      await state.addItem('w1', 'model-42');

      expect(state.itemsByWishlist['w1'] ?? []).toHaveLength(0);
    });
  });

  describe('removeItem', () => {
    it('removes the item once it is saved', async () => {
      const previews = [makePreview('w1')];
      const item = makeItem('i1');
      mockInvoke.mockResolvedValueOnce(previews);
      mockInvoke.mockResolvedValueOnce({ id: 'w1', name: 'Wishlist w1', items: [item] });
      mockInvoke.mockResolvedValueOnce(null); // remove_from_wishlist

      const state = createWishlistState();
      await state.fetchWishlists();
      await state.selectWishlist('w1');
      await state.removeItem('w1', 'i1');

      expect(state.itemsByWishlist['w1']).toHaveLength(0);
    });

    it('keeps the item on failure', async () => {
      const previews = [makePreview('w1')];
      const item = makeItem('i1');
      mockInvoke.mockResolvedValueOnce(previews);
      mockInvoke.mockResolvedValueOnce({ id: 'w1', name: 'Wishlist w1', items: [item] });
      mockInvoke.mockRejectedValueOnce({ DatabaseError: 'Removal failed' });

      const state = createWishlistState();
      await state.fetchWishlists();
      await state.selectWishlist('w1');
      await state.removeItem('w1', 'i1');

      expect(state.itemsByWishlist['w1']).toHaveLength(1);
    });
  });

  describe('moveItemToList', () => {
    it('does nothing when source item is missing', async () => {
      const state = createWishlistState();

      await state.moveItemToList('missing-item', 'wl-from', 'wl-to');

      expect(mockInvoke).not.toHaveBeenCalled();
      expect(state.itemsByWishlist['wl-from']).toBeUndefined();
      expect(state.itemsByWishlist['wl-to']).toBeUndefined();
    });

    it('moves item between lists on success and updates counters', async () => {
      const state = createWishlistState();
      state.wishlists.push(makePreview('wl-from'), makePreview('wl-to'));
      state.wishlists[0].count = 1;
      state.itemsByWishlist['wl-from'] = [makeItem('i-1')];
      state.itemsByWishlist['wl-to'] = [];
      mockInvoke
        .mockResolvedValueOnce(null)
        .mockResolvedValueOnce({ id: 'wl-from', items: [] })
        .mockResolvedValueOnce({ id: 'wl-to', items: [makeItem('i-1')] })
        .mockResolvedValueOnce([makePreview('wl-from'), { ...makePreview('wl-to'), count: 1 }]);

      await state.moveItemToList('i-1', 'wl-from', 'wl-to');

      expect(state.itemsByWishlist['wl-from']).toHaveLength(0);
      expect(state.itemsByWishlist['wl-to']).toHaveLength(1);
      expect(state.wishlists.find((w) => w.id === 'wl-from')?.count).toBe(0);
      expect(state.wishlists.find((w) => w.id === 'wl-to')?.count).toBe(1);
    });

    it('moves nothing when backend call fails', async () => {
      const state = createWishlistState();
      state.wishlists.push(makePreview('wl-from'), makePreview('wl-to'));
      state.wishlists[0].count = 1;
      state.itemsByWishlist['wl-from'] = [makeItem('i-1')];
      state.itemsByWishlist['wl-to'] = [];
      mockInvoke.mockRejectedValueOnce({ DatabaseError: 'cannot move' });

      await state.moveItemToList('i-1', 'wl-from', 'wl-to');

      expect(state.itemsByWishlist['wl-from']).toHaveLength(1);
      expect(state.itemsByWishlist['wl-to']).toHaveLength(0);
    });
  });

  describe('renameWishlist and setDefaultWishlist', () => {
    it('shows the new name once it is saved', async () => {
      const state = createWishlistState();
      state.wishlists.push(makePreview('w1'));
      mockInvoke
        .mockResolvedValueOnce(null)
        .mockResolvedValueOnce([{ ...makePreview('w1'), name: 'Renamed' }]);

      await state.renameWishlist('w1', 'Renamed');

      expect(state.wishlists[0].name).toBe('Renamed');
      expect(mockInvoke).toHaveBeenCalledWith('rename_wishlist', {
        input: { wishlistId: 'w1', name: 'Renamed' }
      });
    });

    it('keeps the name when backend returns an error', async () => {
      const state = createWishlistState();
      state.wishlists.push(makePreview('w1'));
      mockInvoke.mockRejectedValueOnce({ Unknown: 'rename failed' });

      await state.renameWishlist('w1', 'Renamed');

      expect(state.wishlists[0].name).toBe('Wishlist w1');
    });

    it('sets default wishlist and keeps it on failure', async () => {
      const state = createWishlistState();
      state.wishlists.push(makePreview('w1', true), makePreview('w2'));
      mockInvoke
        .mockResolvedValueOnce(null)
        .mockResolvedValueOnce([makePreview('w1'), makePreview('w2', true)])
        .mockResolvedValueOnce({ id: 'w2', items: [] });

      await state.setDefaultWishlist('w2');
      expect(state.wishlists.find((w) => w.id === 'w2')?.isDefault).toBe(true);
      expect(state.activeWishlistId).toBe('w2');

      mockInvoke.mockRejectedValueOnce({ DatabaseError: 'denied' });
      await state.setDefaultWishlist('w1');

      expect(state.wishlists.find((w) => w.id === 'w2')?.isDefault).toBe(true);
      expect(state.activeWishlistId).toBe('w2');
    });
  });

  describe('addRailwayModelToWishlist', () => {
    it('refreshes active list items and wishlist previews on success', async () => {
      const previews = [makePreview('w1', true)];
      mockInvoke
        .mockResolvedValueOnce(previews) // fetch wishlists
        .mockResolvedValueOnce({ id: 'w1', name: 'Wishlist w1', items: [] }) // load selected list
        .mockResolvedValueOnce({ modelAlreadyExisted: false, filledDetails: [] }) // add_railway_model_to_wish_list
        .mockResolvedValueOnce({ id: 'w1', name: 'Wishlist w1', items: [makeItem('i1')] }) // refresh active items
        .mockResolvedValueOnce(previews); // refresh wishlists

      const state = createWishlistState();
      await state.fetchWishlists();

      const ok = await state.addRailwayModelToWishlist({
        railwayModel: {
          manufacturerId: 'm-1',
          productCode: 'P1',
          description: { en: 'Model' },
          category: 'LOCOMOTIVE',
          scale: 'H0',
          epoch: 'IV',
          powerMethod: 'DC',
          rollingStocks: []
        },
        wishlistId: 'w1',
        priority: 'NORMAL',
        status: null,
        desiredPriceAmount: null,
        desiredPriceCurrency: null,
        notes: null,
        addedDate: null
      });

      expect(ok).toBe(true);
      expect(state.itemsByWishlist['w1']).toHaveLength(1);
    });

    it('returns false and does not refresh state when add command fails', async () => {
      mockInvoke.mockRejectedValueOnce({ DatabaseError: 'insert failed' });
      const state = createWishlistState();

      const ok = await state.addRailwayModelToWishlist({
        railwayModel: {
          manufacturerId: 'm-1',
          productCode: 'P1',
          description: { en: 'Model' },
          category: 'LOCOMOTIVE',
          scale: 'H0',
          epoch: 'IV',
          powerMethod: 'DC',
          rollingStocks: []
        },
        wishlistId: 'w1',
        priority: 'NORMAL',
        status: null,
        desiredPriceAmount: null,
        desiredPriceCurrency: null,
        notes: null,
        addedDate: null
      });

      expect(ok).toBe(false);
      expect(mockInvoke).toHaveBeenCalledTimes(1);
    });

    it('tells the user what was filled in when the model was already in the catalogue', async () => {
      mockInvoke
        .mockResolvedValueOnce({ modelAlreadyExisted: true, filledDetails: ['deliveryDate'] }) // add_railway_model_to_wish_list
        .mockResolvedValueOnce([makePreview('w1', true)]); // refresh wishlists
      const state = createWishlistState();

      const ok = await state.addRailwayModelToWishlist({
        railwayModel: {
          manufacturerId: 'm-1',
          productCode: 'P1',
          description: { en: 'Model' },
          category: 'LOCOMOTIVE',
          scale: 'H0',
          epoch: 'IV',
          powerMethod: 'DC',
          rollingStocks: []
        },
        wishlistId: 'w1',
        priority: 'NORMAL',
        status: null,
        desiredPriceAmount: null,
        desiredPriceCurrency: null,
        notes: null,
        addedDate: null
      });

      expect(ok).toBe(true);
      expect(toaster.info).toHaveBeenCalledWith('P1 completed: Delivery Date', { duration: 8000 });
      expect(toaster.success).not.toHaveBeenCalled();
    });
  });

  describe('onPurchaseSuccess and preview normalization', () => {
    it('reloads items and confirms purchase success', async () => {
      mockInvoke.mockResolvedValueOnce({ id: 'w1', name: 'Wishlist w1', items: [makeItem('i-1')] });
      const state = createWishlistState();

      await state.onPurchaseSuccess('w1');

      expect(state.itemsByWishlist['w1']).toHaveLength(1);
    });

    it('normalizes preview with snake_case fallback fields', () => {
      const state = createWishlistState();
      const normalized = state._normalizePreview({
        id: 'w1',
        name: 'Wishlist',
        notes: null,
        is_default: true,
        count: 2,
        updated_at: '2026-03-01T00:00:00Z',
        total_value: { EUR: 25 }
      });

      expect(normalized.isDefault).toBe(true);
      expect(normalized.updatedAt).toBe('2026-03-01T00:00:00Z');
      expect(normalized.totalValue).toEqual({ EUR: 25 });
    });
  });

  describe('_normalizeItem', () => {
    it('normalizes camelCase fields', () => {
      const state = createWishlistState();
      const normalized = state._normalizeItem({
        id: 'i1',
        railwayModelId: 'model-1',
        priority: 'HIGH',
        status: 'WANTED',
        addedDate: '2026-01-01',
        removedDate: null,
        notes: 'test',
        desiredPrice: null,
        purchasedPrice: null,
        trackedPrices: []
      });
      expect(normalized.id).toBe('i1');
      expect(normalized.railwayModelId).toBe('model-1');
      expect(normalized.priority).toBe('HIGH');
    });

    it('normalizes snake_case fields from backend', () => {
      const state = createWishlistState();
      const normalized = state._normalizeItem({
        id: 'i2',
        railway_model_id: 'model-2',
        priority: 'NORMAL',
        status: 'WANTED',
        added_date: '2026-02-01',
        removed_date: null,
        notes: null,
        desired_price: null,
        purchased_price: null,
        tracked_prices: [{ id: 'p1' }]
      });
      expect(normalized.trackedPrices).toEqual([{ id: 'p1' }]);
      expect(normalized.id).toBe('i2');
      expect(normalized.railwayModelId).toBe('model-2');
      expect(normalized.addedDate).toBe('2026-02-01');
    });
  });

  /** Only the open list has its items loaded; the others are known by name and count */
  describe('with lists that were never opened', () => {
    const stored: Record<string, WishlistItem[]> = {};
    let lists: WishlistPreview[];
    let failing: string | null;

    beforeEach(() => {
      stored.a = [makeItem('a1'), makeItem('a2')];
      stored.b = [makeItem('b1')];
      lists = [
        { ...makePreview('a', true), count: 2 },
        { ...makePreview('b'), count: 1 }
      ];
      failing = null;
      mockInvoke.mockImplementation(async (command, args) => {
        if (command === failing) throw { DatabaseError: { message: 'locked', error_id: 'e1' } };
        if (command === 'get_wishlists') {
          return lists.map((list) => ({ ...list }));
        }
        if (command === 'rename_wishlist') {
          const { input } = args as { input: { wishlistId: string; name: string } };
          lists = lists.map((list) =>
            list.id === input.wishlistId ? { ...list, name: input.name } : list
          );
        }
        if (command === 'get_wishlist_by_id') {
          const { id } = args as { id: string };
          return { id, items: stored[id] };
        }
        return null;
      });
    });

    /** Selects Retry in the message of the first failure */
    function selectRetry() {
      const [, options] = vi.mocked(toaster.error).mock.calls[0] as unknown as [
        string,
        { action: { label: string; onClick: () => void } }
      ];
      options.action.onClick();
    }

    async function openApp() {
      const state = createWishlistState();
      await state.fetchWishlists();
      return state;
    }

    it('loads the items of the default list only', async () => {
      const state = await openApp();
      expect(state.wishlistItems.map(({ id }) => id)).toEqual(['a1', 'a2']);
      expect(state.itemsByWishlist.b).toBeUndefined();
    });

    it('keeps the open list when the lists are read again', async () => {
      const state = await openApp();
      await state.selectWishlist('b');
      await state.fetchWishlists();
      expect(state.activeWishlistId).toBe('b');
      expect(state.wishlistItems.map(({ id }) => id)).toEqual(['b1']);
    });

    it('still loads a list after a failed move to it', async () => {
      const state = await openApp();
      failing = 'move_item_to_list';
      await state.moveItemToList('a1', 'a', 'b');

      expect(state.wishlistItems.map(({ id }) => id)).toEqual(['a1', 'a2']);
      expect(state.wishlists.map(({ count }) => count)).toEqual([2, 1]);
      await state.selectWishlist('b');
      expect(state.wishlistItems.map(({ id }) => id)).toEqual(['b1']);
    });

    it('tries again to load a list that failed the first time', async () => {
      const state = await openApp();
      failing = 'get_wishlist_by_id';
      await state.selectWishlist('b');
      expect(state.wishlistItems).toEqual([]);

      failing = null;
      await state.selectWishlist('b');
      expect(state.wishlistItems.map(({ id }) => id)).toEqual(['b1']);
    });

    it('closes the open list when it is deleted, and only then', async () => {
      const state = await openApp();
      await state.deleteWishlist('b');
      expect(state.activeWishlistId).toBe('a');

      await state.deleteWishlist('a');
      expect(state.activeWishlistId).toBeNull();
      expect(state.itemsByWishlist.a).toBeUndefined();
    });

    it('has one default list after a new default one is created', async () => {
      const state = await openApp();
      stored.c = [];
      const created = makePreview('c', true);
      mockInvoke.mockResolvedValueOnce(created);
      lists = [...lists.map((list) => ({ ...list, isDefault: false })), created];
      await state.createWishlist('C', true);

      expect(state.wishlists.filter(({ isDefault }) => isDefault).map(({ id }) => id)).toEqual([
        'c'
      ]);
      expect(state.activeWishlistId).toBe('c');
    });

    it('offers to repeat a change that failed because the database was busy', async () => {
      const state = await openApp();
      failing = 'rename_wishlist';
      await state.renameWishlist('b', 'Christmas');
      expect(state.wishlists[1].name).toBe('Wishlist b');

      failing = null;
      selectRetry();
      await vi.waitFor(() => expect(state.wishlists[1].name).toBe('Christmas'));
    });

    it('keeps a change saved while another one was failing', async () => {
      const state = await openApp();
      let fail = () => {};
      mockInvoke.mockReturnValueOnce(
        new Promise((_, reject) => {
          fail = () => reject({ DatabaseError: { message: 'locked', error_id: 'e1' } });
        })
      );
      const failed = state.renameWishlist('a', 'A');
      const saved = state.renameWishlist('b', 'B');
      fail();
      await Promise.all([failed, saved]);

      expect(state.wishlists.map(({ name }) => name)).toEqual(['Wishlist a', 'B']);
    });

    it('keeps a change saved before a failed one is repeated', async () => {
      const state = await openApp();
      failing = 'rename_wishlist';
      await state.renameWishlist('a', 'A');
      failing = null;
      await state.renameWishlist('b', 'C');

      selectRetry();
      await vi.waitFor(() => expect(state.wishlists.map(({ name }) => name)).toEqual(['A', 'C']));
    });
  });
});
