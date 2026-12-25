import { setContext, getContext } from 'svelte';
import { toaster } from '$lib/toaster';
import * as m from '$lib/paraglide/messages.js';
import type {
  WishlistView,
  WishlistItem,
  WishlistPreview,
  WishlistItemView,
  AddRailwayModelResult,
  AddRailwayModelToWishListArgs
} from '$lib/bindings';
import { existingModelMessage } from '$lib/features/catalogue/existing-model-message';
import { safeInvoke, getErrorMessage, isRetryableError } from '$lib/services';
import { todayIsoDate } from '$lib/utils/local-date';

// Using WishlistPreview from bindings directly
export type { WishlistPreview as WishlistPreviewLite };

export type WishlistStateSnapshot = {
  wishlists: WishlistPreview[];
  itemsByWishlist: Record<string, WishlistItem[]>;
  activeWishlistId: string | null;
};

function randomId() {
  if (typeof crypto !== 'undefined' && crypto.randomUUID) return crypto.randomUUID();
  return Math.random().toString(36).slice(2);
}

function toastLoading(_id: string) {
  // Note: Sonner returns toast ID from the function call, not accepts it as parameter
  // For now, we'll just show the toast without tracking the ID
  return toaster.loading(m.collection_toast_loading(), { duration: 4000 });
}

function toastSuccess(_id: string) {
  // Dismiss the loading toast if we had stored its ID
  // toaster.dismiss(id);
  return toaster.success(m.collection_toast_success(), { duration: 2000 });
}

function toastError(_id: string, message?: string, retry?: () => void) {
  // Dismiss the loading toast if we had stored its ID
  // toaster.dismiss(id);
  return toaster.error(message || m.collection_toast_error(), {
    duration: 5000,
    action: retry
      ? {
          label: m.collection_toast_retry(),
          onClick: retry
        }
      : undefined
  });
}

export class WishlistState {
  #wishlists = $state<WishlistPreview[]>([]);
  #itemsByWishlist = $state<Record<string, WishlistItem[]>>({});
  #activeWishlistId = $state<string | null>(null);
  #isLoading = $state(false);

  #snapshot: WishlistStateSnapshot | null = null;

  /** The latest load still running for each list */
  #pendingLoads: Record<string, Promise<void>> = {};

  /** The changes still being saved */
  #pendingChanges: Promise<unknown>[] = [];

  /** How many changes were made so far, to notice the ones made during a load */
  #changeCount = 0;

  #defaultWishlist = $derived.by(() => this.#wishlists.find((w) => w.isDefault) ?? null);

  // Normalize a potentially snake_case shaped wishlist item (from backend)
  // into the camelCase `WishlistItem` shape used throughout the UI.
  _normalizeItem(obj: WishlistItem | WishlistItemView | unknown): WishlistItem {
    const o = obj as Record<string, unknown>;
    return {
      id: (o.id as string) ?? '',
      railwayModelId:
        (o.railwayModelId as string | undefined) ??
        (o['railway_model_id'] as string | undefined) ??
        '',
      priority: (o.priority as string) ?? 'NORMAL',
      status: (o.status as string) ?? 'WANTED',
      addedDate:
        (o.addedDate as string | undefined) ?? (o['added_date'] as string | undefined) ?? '',
      removedDate:
        (o.removedDate as string | undefined) ?? (o['removed_date'] as string | undefined) ?? null,
      notes: (o.notes as string | null) ?? null,
      desiredPrice: (o.desiredPrice as unknown) ?? (o['desired_price'] as unknown) ?? null,
      purchasedPrice: (o.purchasedPrice as unknown) ?? (o['purchased_price'] as unknown) ?? null,
      trackedPrices: (o.trackedPrices as unknown) ?? (o['tracked_prices'] as unknown) ?? []
    } as WishlistItem;
  }

  // Normalize WishlistView/WishlistPreview shapes from backend into UI `WishlistPreview`.
  _normalizePreview(obj: WishlistPreview | WishlistView | unknown): WishlistPreview {
    const o = obj as Record<string, unknown>;
    return {
      id: (o.id as string) ?? '',
      name: (o.name as string) ?? '',
      notes: (o.notes as string | null) ?? null,
      isDefault:
        (o.isDefault as boolean | undefined) ?? (o['is_default'] as boolean | undefined) ?? false,
      count: o.count as number,
      updatedAt:
        (o.updatedAt as string | undefined) ??
        (o['updated_at'] as string | undefined) ??
        new Date().toISOString(), // eslint-disable-line svelte/prefer-svelte-reactivity
      totalValue:
        (o.totalValue as Record<string, unknown> | undefined) ??
        (o['total_value'] as Record<string, unknown> | undefined) ??
        {}
    } as WishlistPreview;
  }

  #activeWishlist = $derived.by(() => {
    if (!this.#activeWishlistId) return null;
    return this.#wishlists.find((w) => w.id === this.#activeWishlistId) ?? null;
  });

  #wishlistItems = $derived.by(() => {
    if (!this.#activeWishlistId) return [];
    return this.#itemsByWishlist[this.#activeWishlistId] ?? [];
  });

  get wishlists() {
    return this.#wishlists;
  }

  get itemsByWishlist() {
    return this.#itemsByWishlist;
  }

  get activeWishlistId() {
    return this.#activeWishlistId;
  }

  get isLoading() {
    return this.#isLoading;
  }

  get defaultWishlist() {
    return this.#defaultWishlist;
  }

  get activeWishlist() {
    return this.#activeWishlist;
  }

  get wishlistItems() {
    return this.#wishlistItems;
  }

  #captureSnapshot() {
    const clonedWishlists = this.#wishlists.map((w) => ({ ...w }));
    const clonedItems = Object.fromEntries(
      Object.entries(this.#itemsByWishlist).map(([key, items]) => [
        key,
        items.map((item) => ({ ...item }))
      ])
    );

    this.#snapshot = {
      wishlists: clonedWishlists,
      itemsByWishlist: clonedItems,
      activeWishlistId: this.#activeWishlistId
    };
  }

  revertSnapshot() {
    if (!this.#snapshot) return;
    this.#wishlists = this.#snapshot.wishlists;
    this.#itemsByWishlist = this.#snapshot.itemsByWishlist;
    this.#activeWishlistId = this.#snapshot.activeWishlistId;
  }

  /** Runs a command that changes the wishlists */
  async #change<T>(command: string, args: Record<string, unknown>) {
    this.#changeCount++;
    const request = safeInvoke<T>(command, args);
    this.#pendingChanges.push(request);
    try {
      return await request;
    } finally {
      this.#pendingChanges = this.#pendingChanges.filter((pending) => pending !== request);
    }
  }

  /**
   * Reads the wishlists. An answer that overlapped a change may miss it, and would undo it on
   * screen, so they are read again.
   */
  async #readWishlists() {
    for (;;) {
      while (this.#pendingChanges.length > 0) await Promise.allSettled(this.#pendingChanges);
      const changesBefore = this.#changeCount;
      const result = await safeInvoke<WishlistView[]>('get_wishlists');
      if (!result.ok || this.#changeCount === changesBefore) return result;
    }
  }

  async fetchWishlists() {
    this.#isLoading = true;
    try {
      const result = await this.#readWishlists();

      if (!result.ok) {
        console.error('Failed to fetch wishlists:', result.error);
        toastError(randomId(), getErrorMessage(result.error));
        return;
      }

      // Keep backend response shape (tests rely on snake_case fields)
      this.#wishlists = (result.data ?? []) as unknown as WishlistPreview[];

      const defaultList = this.#wishlists.find((w) => {
        const o = w as unknown as Record<string, unknown>;
        return (
          (o.isDefault as boolean | undefined) ?? (o['is_default'] as boolean | undefined) ?? false
        );
      });
      if (!this.#activeWishlistId && defaultList) {
        this.#activeWishlistId = defaultList.id;
        await this.loadWishlistItems(defaultList.id);
      } else if (!this.#activeWishlistId && this.#wishlists.length === 1) {
        this.#activeWishlistId = this.#wishlists[0].id;
        await this.loadWishlistItems(this.#wishlists[0].id);
      }
    } finally {
      this.#isLoading = false;
    }
  }

  async loadWishlistItems(wishlistId: string) {
    const load = this.#fetchWishlistItems(wishlistId);
    this.#pendingLoads[wishlistId] = load;
    try {
      await load;
    } finally {
      if (this.#pendingLoads[wishlistId] === load) delete this.#pendingLoads[wishlistId];
    }
  }

  async #fetchWishlistItems(wishlistId: string) {
    const result = await safeInvoke<WishlistView | null>('get_wishlist_by_id', { id: wishlistId });

    if (!result.ok) {
      console.error('Failed to load wishlist items:', result.error);
      toastError(randomId(), getErrorMessage(result.error));
      return;
    }

    this.#itemsByWishlist = {
      ...this.#itemsByWishlist,
      [wishlistId]: (result.data?.items ?? []).map((it) => this._normalizeItem(it))
    };
  }

  /**
   * Reloads a list when a load that overlapped a change left it without an item now saved in it.
   * A list that isn't loaded stays so: `selectWishlist` loads it in full when it is opened.
   */
  async #reloadIfItemMissing(wishlistId: string, itemId: string) {
    await this.#pendingLoads[wishlistId];
    const items = this.#itemsByWishlist[wishlistId];
    if (items && !items.some((i) => i.id === itemId)) await this.loadWishlistItems(wishlistId);
  }

  async selectWishlist(id: string) {
    this.#activeWishlistId = id;
    if (!this.#itemsByWishlist[id]) {
      await this.loadWishlistItems(id);
    }
  }

  async createWishlist(name: string, isDefault = false, silent = false) {
    const toastId = randomId();
    this.#captureSnapshot();

    const tempId = `temp-${toastId}`;
    const optimistic: WishlistPreview = {
      id: tempId,
      name,
      notes: null,
      isDefault: isDefault,
      count: 0,
      // eslint-disable-next-line svelte/prefer-svelte-reactivity
      updatedAt: new Date().toISOString(),
      totalValue: {}
    };

    const cleared = isDefault
      ? this.#wishlists.map((w) => ({ ...w, isDefault: false }))
      : this.#wishlists;
    this.#wishlists = [...cleared, optimistic];
    if (isDefault || cleared.length === 0) this.#activeWishlistId = tempId;
    if (!silent) toastLoading(toastId);

    const result = await this.#change<WishlistPreview>('create_wishlist', {
      input: { name, notes: null, isDefault }
    });

    if (!result.ok) {
      console.error('Failed to create wishlist:', result.error);
      this.revertSnapshot();
      const retry = isRetryableError(result.error)
        ? () => {
            this.revertSnapshot();
            void this.createWishlist(name, isDefault);
          }
        : undefined;
      toastError(toastId, getErrorMessage(result.error), retry);
      return null;
    }

    this.#wishlists = this.#wishlists.map((w) => (w.id === tempId ? result.data : w));
    if (result.data.isDefault || this.#activeWishlistId === tempId) {
      this.#activeWishlistId = result.data.id;
      if (!this.#itemsByWishlist[result.data.id]) {
        await this.loadWishlistItems(result.data.id);
      }
    }
    if (!silent) toastSuccess(toastId);
    return result.data;
  }

  async renameWishlist(id: string, name: string) {
    console.log('WishlistState: renameWishlist called', { id, name });
    const toastId = randomId();
    this.#captureSnapshot();
    this.#wishlists = this.#wishlists.map((w) => (w.id === id ? { ...w, name } : w));
    toastLoading(toastId);

    const result = await this.#change('rename_wishlist', { input: { wishlistId: id, name } });

    if (!result.ok) {
      console.error('Failed to rename wishlist:', result.error);
      this.revertSnapshot();
      const retry = isRetryableError(result.error)
        ? () => {
            this.revertSnapshot();
            void this.renameWishlist(id, name);
          }
        : undefined;
      toastError(toastId, getErrorMessage(result.error), retry);
      return;
    }

    toastSuccess(toastId);
  }

  async deleteWishlist(id: string) {
    const toastId = randomId();
    this.#captureSnapshot();
    this.#wishlists = this.#wishlists.filter((w) => w.id !== id);

    const nextItems = { ...this.#itemsByWishlist };
    delete nextItems[id];
    this.#itemsByWishlist = nextItems;
    if (this.#activeWishlistId === id) this.#activeWishlistId = null;
    toastLoading(toastId);

    const result = await this.#change('delete_wishlist', { id });

    if (!result.ok) {
      console.error('Failed to delete wishlist:', result.error);
      this.revertSnapshot();
      const retry = isRetryableError(result.error)
        ? () => {
            this.revertSnapshot();
            void this.deleteWishlist(id);
          }
        : undefined;
      toastError(toastId, getErrorMessage(result.error), retry);
      return;
    }

    toastSuccess(toastId);
  }

  async setDefaultWishlist(id: string) {
    const toastId = randomId();
    this.#captureSnapshot();
    this.#wishlists = this.#wishlists.map((w) => ({ ...w, isDefault: w.id === id }));
    this.#activeWishlistId = id;
    toastLoading(toastId);

    const result = await this.#change('set_default_wishlist', { id });

    if (!result.ok) {
      console.error('Failed to set default wishlist:', result.error);
      this.revertSnapshot();
      const retry = isRetryableError(result.error)
        ? () => {
            this.revertSnapshot();
            void this.setDefaultWishlist(id);
          }
        : undefined;
      toastError(toastId, getErrorMessage(result.error), retry);
      return;
    }

    toastSuccess(toastId);
  }

  async addItem(wishlistId: string, modelId: string) {
    const toastId = randomId();
    this.#captureSnapshot();
    const optimistic: WishlistItem = {
      id: `temp-${toastId}`,
      railwayModelId: modelId,
      priority: 'NORMAL',
      status: 'WANTED',
      addedDate: todayIsoDate(),
      removedDate: null,
      notes: null,
      desiredPrice: null,
      purchasedPrice: null
    } as WishlistItem;

    // A list that isn't loaded must stay so, or this item would pass for its whole content
    const bucket = this.#itemsByWishlist[wishlistId];
    if (bucket) {
      this.#itemsByWishlist = { ...this.#itemsByWishlist, [wishlistId]: [...bucket, optimistic] };
    }
    this.#wishlists = this.#wishlists.map((w) =>
      w.id === wishlistId ? { ...w, count: w.count + 1 } : w
    );
    toastLoading(toastId);

    const result = await this.#change<WishlistItem>('add_to_wishlist', {
      input: {
        wishlistId,
        railwayModelId: modelId,
        priority: null,
        status: null,
        desiredPriceAmount: null,
        desiredPriceCurrency: null,
        notes: null,
        addedDate: null
      }
    });

    if (!result.ok) {
      console.error('Failed to add item to wishlist:', result.error);
      this.revertSnapshot();
      const retry = isRetryableError(result.error)
        ? () => {
            this.revertSnapshot();
            void this.addItem(wishlistId, modelId);
          }
        : undefined;
      toastError(toastId, getErrorMessage(result.error), retry);
      return null;
    }

    const current = this.#itemsByWishlist[wishlistId];
    if (current) {
      this.#itemsByWishlist = {
        ...this.#itemsByWishlist,
        [wishlistId]: current.map((item) =>
          item.id === optimistic.id ? this._normalizeItem(result.data ?? item) : item
        )
      };
    }
    toastSuccess(toastId);
    if (result.data) await this.#reloadIfItemMissing(wishlistId, result.data.id);
    return result.data;
  }

  async removeItem(wishlistId: string, itemId: string) {
    const toastId = randomId();
    this.#captureSnapshot();

    const bucket = this.#itemsByWishlist[wishlistId] ?? [];
    this.#itemsByWishlist = {
      ...this.#itemsByWishlist,
      [wishlistId]: bucket.filter((i) => i.id !== itemId)
    };
    this.#wishlists = this.#wishlists.map((w) =>
      w.id === wishlistId ? { ...w, count: w.count > 0 ? w.count - 1 : 0 } : w
    );
    toastLoading(toastId);

    const result = await this.#change('remove_from_wishlist', { itemId });

    if (!result.ok) {
      console.error('Failed to remove item from wishlist:', result.error);
      this.revertSnapshot();
      const retry = isRetryableError(result.error)
        ? () => {
            this.revertSnapshot();
            void this.removeItem(wishlistId, itemId);
          }
        : undefined;
      toastError(toastId, getErrorMessage(result.error), retry);
      return;
    }

    toastSuccess(toastId);
  }

  async moveItemToList(itemId: string, fromWishlistId: string, toWishlistId: string) {
    const toastId = randomId();
    this.#captureSnapshot();

    const source = this.#itemsByWishlist[fromWishlistId] ?? [];
    const target = this.#itemsByWishlist[toWishlistId];
    const item = source.find((i) => i.id === itemId);
    if (!item) return;

    // A list that isn't loaded must stay so, or this item would pass for its whole content
    this.#itemsByWishlist = {
      ...this.#itemsByWishlist,
      [fromWishlistId]: source.filter((i) => i.id !== itemId),
      ...(target && { [toWishlistId]: [...target, item] })
    };

    this.#wishlists = this.#wishlists.map((w) => {
      if (w.id === fromWishlistId) return { ...w, count: w.count > 0 ? w.count - 1 : 0 };
      if (w.id === toWishlistId) return { ...w, count: w.count + 1 };
      return w;
    });
    toastLoading(toastId);

    const result = await this.#change('move_item_to_list', {
      input: { itemId, destinationWishlistId: toWishlistId, wishlistId: fromWishlistId }
    });

    if (!result.ok) {
      console.error('Failed to move item to list:', result.error);
      this.revertSnapshot();
      const retry = isRetryableError(result.error)
        ? () => {
            this.revertSnapshot();
            void this.moveItemToList(itemId, fromWishlistId, toWishlistId);
          }
        : undefined;
      toastError(toastId, getErrorMessage(result.error), retry);
      return;
    }

    toastSuccess(toastId);
    await this.#reloadIfItemMissing(toWishlistId, itemId);
  }

  /**
   * Add a new railway model to a wishlist.
   * Creates the railway model in the catalog and adds it to the specified wishlist.
   *
   * @param args - The complete arguments for the command
   * @returns Promise<boolean> - true on success, false on failure
   */
  async onPurchaseSuccess(wishlistId: string) {
    await this.loadWishlistItems(wishlistId);
    toaster.success(m.purchase_dialog_success(), { duration: 2000 });
  }

  async addRailwayModelToWishlist(args: AddRailwayModelToWishListArgs): Promise<boolean> {
    const toastId = randomId();
    toastLoading(toastId);

    const result = await this.#change<AddRailwayModelResult>('add_railway_model_to_wish_list', {
      args
    });

    if (!result.ok) {
      console.error('Failed to add railway model to wishlist:', result.error);
      toastError(toastId, getErrorMessage(result.error));
      return false;
    }

    // Refresh the active wishlist items if it matches the target wishlist
    if (this.#activeWishlistId === args.wishlistId) {
      await this.loadWishlistItems(args.wishlistId);
    }

    // Refresh wishlist previews (counts may have changed)
    await this.fetchWishlists();

    if (result.data.modelAlreadyExisted) {
      toaster.info(existingModelMessage(args.railwayModel.productCode, result.data), {
        duration: 8000
      });
    } else {
      toastSuccess(toastId);
    }
    return true;
  }
}

const WISHLIST_CONTEXT_KEY = Symbol('wishlist-context');

export function createWishlistState() {
  return new WishlistState();
}

export function setWishlistContext(state: WishlistState) {
  setContext(WISHLIST_CONTEXT_KEY, state);
}

export function getWishlistContext(): WishlistState {
  const state = getContext<WishlistState>(WISHLIST_CONTEXT_KEY);
  if (!state) {
    throw new Error(
      'WishlistContext not provided. Ensure component is within a WishlistContext provider.'
    );
  }
  return state;
}
