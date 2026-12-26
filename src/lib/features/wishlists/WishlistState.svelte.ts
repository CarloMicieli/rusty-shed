import { setContext, getContext } from 'svelte';
import { toaster } from '#lib/toaster.ts';
import * as m from '#lib/paraglide/messages.js';
import type {
  WishlistView,
  WishlistItem,
  WishlistPreview,
  WishlistItemView,
  AddRailwayModelResult,
  AddRailwayModelToWishListArgs
} from '#lib/bindings.ts';
import { existingModelMessage } from '#lib/features/catalogue/existing-model-message.ts';
import {
  safeInvoke,
  getErrorMessage,
  isRetryableError,
  type NormalizedError
} from '#lib/services/index.ts';

// Using WishlistPreview from bindings directly
export type { WishlistPreview as WishlistPreviewLite };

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

  /** The latest load still running for each list */
  #pendingLoads: Record<string, Promise<unknown>> = {};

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

  /** Shows why a change wasn't saved, offering to repeat it if that can help */
  #showFailure(toastId: string, error: NormalizedError, repeat: () => Promise<unknown>) {
    console.error('Failed to change the wishlists:', error);
    const retry = isRetryableError(error) ? () => void repeat() : undefined;
    toastError(toastId, getErrorMessage(error), retry);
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

  /** Whether the wishlists were read; a failure keeps the ones on screen */
  async #loadWishlists(): Promise<boolean> {
    const result = await this.#readWishlists();

    if (!result.ok) {
      console.error('Failed to fetch wishlists:', result.error);
      toastError(randomId(), getErrorMessage(result.error));
      return false;
    }

    // Keep backend response shape (tests rely on snake_case fields)
    this.#wishlists = (result.data ?? []) as unknown as WishlistPreview[];
    return true;
  }

  async fetchWishlists() {
    this.#isLoading = true;
    try {
      if (!(await this.#loadWishlists())) return;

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
    const load = safeInvoke<WishlistView | null>('get_wishlist_by_id', { id: wishlistId });
    this.#pendingLoads[wishlistId] = load;
    const result = await load;

    // A load that started later has newer data, whichever answers first
    if (this.#pendingLoads[wishlistId] !== load) return;
    delete this.#pendingLoads[wishlistId];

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
   * Reads the wishlists again after a change was saved, with the items of the lists that it
   * touched. A list that isn't loaded stays so: `selectWishlist` loads it when it is opened.
   */
  async #reload(...wishlistIds: string[]) {
    const loaded = wishlistIds.filter((id) => this.#itemsByWishlist[id] || this.#pendingLoads[id]);
    await Promise.all([...loaded.map((id) => this.loadWishlistItems(id)), this.#loadWishlists()]);
  }

  async selectWishlist(id: string) {
    this.#activeWishlistId = id;
    if (!this.#itemsByWishlist[id]) {
      await this.loadWishlistItems(id);
    }
  }

  // The changes below show nothing before they are saved, so there is nothing to undo when they fail

  async createWishlist(name: string, isDefault = false, silent = false) {
    const toastId = randomId();
    const isFirst = this.#wishlists.length === 0;
    if (!silent) toastLoading(toastId);

    const result = await this.#change<WishlistPreview>('create_wishlist', {
      input: { name, notes: null, isDefault }
    });
    if (!result.ok) {
      this.#showFailure(toastId, result.error, () => this.createWishlist(name, isDefault));
      return null;
    }

    await this.#reload();
    if (result.data.isDefault || isFirst) await this.selectWishlist(result.data.id);
    if (!silent) toastSuccess(toastId);
    return result.data;
  }

  async renameWishlist(id: string, name: string) {
    const toastId = randomId();
    toastLoading(toastId);

    const result = await this.#change('rename_wishlist', { input: { wishlistId: id, name } });
    if (!result.ok) {
      this.#showFailure(toastId, result.error, () => this.renameWishlist(id, name));
      return;
    }

    await this.#reload();
    toastSuccess(toastId);
  }

  async deleteWishlist(id: string) {
    const toastId = randomId();
    toastLoading(toastId);

    const result = await this.#change('delete_wishlist', { id });
    if (!result.ok) {
      this.#showFailure(toastId, result.error, () => this.deleteWishlist(id));
      return;
    }

    await this.#reload();
    delete this.#pendingLoads[id];
    const remainingItems = { ...this.#itemsByWishlist };
    delete remainingItems[id];
    this.#itemsByWishlist = remainingItems;
    if (this.#activeWishlistId === id) this.#activeWishlistId = null;
    toastSuccess(toastId);
  }

  async setDefaultWishlist(id: string) {
    const toastId = randomId();
    toastLoading(toastId);

    const result = await this.#change('set_default_wishlist', { id });
    if (!result.ok) {
      this.#showFailure(toastId, result.error, () => this.setDefaultWishlist(id));
      return;
    }

    await this.#reload();
    await this.selectWishlist(id);
    toastSuccess(toastId);
  }

  async addItem(wishlistId: string, modelId: string) {
    const toastId = randomId();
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
      this.#showFailure(toastId, result.error, () => this.addItem(wishlistId, modelId));
      return null;
    }

    await this.#reload(wishlistId);
    toastSuccess(toastId);
    return result.data;
  }

  async removeItem(wishlistId: string, itemId: string) {
    const toastId = randomId();
    toastLoading(toastId);

    const result = await this.#change('remove_from_wishlist', { itemId });
    if (!result.ok) {
      this.#showFailure(toastId, result.error, () => this.removeItem(wishlistId, itemId));
      return;
    }

    await this.#reload(wishlistId);
    toastSuccess(toastId);
  }

  async moveItemToList(itemId: string, fromWishlistId: string, toWishlistId: string) {
    if (!this.#itemsByWishlist[fromWishlistId]?.some((i) => i.id === itemId)) return;
    const toastId = randomId();
    toastLoading(toastId);

    const result = await this.#change('move_item_to_list', {
      input: { itemId, destinationWishlistId: toWishlistId, wishlistId: fromWishlistId }
    });
    if (!result.ok) {
      this.#showFailure(toastId, result.error, () =>
        this.moveItemToList(itemId, fromWishlistId, toWishlistId)
      );
      return;
    }

    await this.#reload(fromWishlistId, toWishlistId);
    toastSuccess(toastId);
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

    await this.#reload(args.wishlistId);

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
