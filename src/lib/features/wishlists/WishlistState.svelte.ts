import { createContext } from 'svelte';
import type {
  AddRailwayModelResult,
  AddRailwayModelToWishListArgs,
  PurchaseWishlistArgs,
  RemoveWishlistPriceArgs,
  TrackWishlistPriceArgs,
  UpdateWishlistItemArgs,
  WishlistItem,
  WishlistItemView,
  WishlistPreview,
  WishlistView
} from '#lib/bindings.ts';
import * as m from '#lib/paraglide/messages.js';
import type { NormalizedError, SafeResult } from '#lib/shared/domain/index.ts';
import { logged } from '#lib/shared/services/index.ts';
import * as service from './services/WishlistService';

/**
 * The wishlists, and the items of the ones that were opened.
 *
 * A change shows nothing before it is saved, so there is nothing to undo when it fails. It returns
 * its result, for the component to show.
 */
export class WishlistState {
  #wishlists = $state<WishlistPreview[]>([]);
  #itemsByWishlist = $state<Record<string, WishlistItemView[]>>({});
  #activeWishlistId = $state<string | null>(null);
  #isLoading = $state(false);
  #listsError = $state.raw<NormalizedError | null>(null);
  #itemsErrors = $state.raw<Record<string, NormalizedError | null>>({});

  /** The latest load still running for each list */
  #pendingLoads: Record<string, Promise<unknown>> = {};

  /** The changes still being saved */
  #pendingChanges: Promise<unknown>[] = [];

  /** How many changes were made so far, to notice the ones made during a load */
  #changeCount = 0;

  #defaultWishlist = $derived(this.#wishlists.find((w) => w.isDefault) ?? null);
  #activeWishlist = $derived(this.#wishlists.find((w) => w.id === this.#activeWishlistId) ?? null);
  #wishlistItems = $derived(
    this.#activeWishlistId ? (this.#itemsByWishlist[this.#activeWishlistId] ?? []) : []
  );
  #error = $derived(
    this.#listsError ??
      (this.#activeWishlistId ? (this.#itemsErrors[this.#activeWishlistId] ?? null) : null)
  );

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

  /** The list to start from when none is chosen: the default one, or the only one there is */
  get preferredWishlist() {
    return this.#defaultWishlist ?? (this.#wishlists.length === 1 ? this.#wishlists[0] : null);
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

  /** Why the latest load of the lists, or of the open one, failed. What was on screen stays. */
  get error(): NormalizedError | null {
    return this.#error;
  }

  /** Saves a change, then reads the wishlists again, with the items of the lists that it touched */
  async #change<T>(
    save: () => Promise<SafeResult<T>>,
    ...wishlistIds: string[]
  ): Promise<SafeResult<T>> {
    this.#changeCount++;
    const request = logged('[Wishlist] Failed to save a change', save());
    this.#pendingChanges.push(request);
    const result = await request;
    this.#pendingChanges = this.#pendingChanges.filter((pending) => pending !== request);
    if (result.ok) await this.#reload(...wishlistIds);
    return result;
  }

  /**
   * Reads the wishlists. An answer that overlapped a change may miss it, and would undo it on
   * screen, so they are read again.
   */
  async #readWishlists(): Promise<SafeResult<WishlistView[]>> {
    for (;;) {
      while (this.#pendingChanges.length > 0) await Promise.all(this.#pendingChanges);
      const changesBefore = this.#changeCount;
      const result = await logged('[Wishlist] Failed to load', service.getWishlists());
      if (!result.ok || this.#changeCount === changesBefore) return result;
    }
  }

  /** Whether the wishlists were read; a failure keeps the ones on screen */
  async #loadWishlists(): Promise<boolean> {
    const result = await this.#readWishlists();
    this.#listsError = result.ok ? null : result.error;
    if (result.ok) this.#wishlists = result.data;
    return result.ok;
  }

  /** An import that replaces the data removes lists without a change made here */
  #forgetMissing() {
    const ids = this.#wishlists.map(({ id }) => id);
    for (const id of Object.keys(this.#itemsByWishlist)) {
      if (!ids.includes(id)) delete this.#itemsByWishlist[id];
    }
    if (this.#activeWishlistId && !ids.includes(this.#activeWishlistId)) {
      this.#activeWishlistId = null;
    }
  }

  /** Loads the wishlists, and again the items that were loaded: their models may have changed */
  async fetchWishlists() {
    this.#isLoading = true;
    try {
      if (!(await this.#loadWishlists())) return;
      this.#forgetMissing();
      if (this.#activeWishlistId) {
        const loaded = Object.keys(this.#itemsByWishlist);
        await Promise.all(loaded.map((id) => this.loadWishlistItems(id)));
        return;
      }

      const first = this.preferredWishlist;
      if (!first) return;
      this.#activeWishlistId = first.id;
      await this.loadWishlistItems(first.id);
    } finally {
      this.#isLoading = false;
    }
  }

  async loadWishlistItems(wishlistId: string) {
    const load = logged('[Wishlist] Failed to load the items', service.getWishlist(wishlistId));
    this.#pendingLoads[wishlistId] = load;
    const result = await load;

    // A load that started later has newer data, whichever answers first
    if (this.#pendingLoads[wishlistId] !== load) return;
    delete this.#pendingLoads[wishlistId];

    this.#itemsErrors = { ...this.#itemsErrors, [wishlistId]: result.ok ? null : result.error };
    if (!result.ok) return;
    this.#itemsByWishlist = {
      ...this.#itemsByWishlist,
      [wishlistId]: result.data?.items ?? []
    };
  }

  /** Loads the lists and the open one again, after a load that failed */
  async retry() {
    const openId = this.#activeWishlistId;
    // The items of a list that never loaded aren't loaded by `fetchWishlists`
    const isMissing = openId && !this.#itemsByWishlist[openId];
    await Promise.all([this.fetchWishlists(), isMissing && this.loadWishlistItems(openId)]);
  }

  /** A list that isn't loaded stays so: `selectWishlist` loads it when it is opened */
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

  async createWishlist(name: string, isDefault = false): Promise<SafeResult<WishlistPreview>> {
    const isFirst = this.#wishlists.length === 0;
    const result = await this.#change(() =>
      service.createWishlist({ name, notes: null, isDefault })
    );
    if (result.ok && (result.data.isDefault || isFirst)) await this.selectWishlist(result.data.id);
    return result;
  }

  renameWishlist(id: string, name: string): Promise<SafeResult<null>> {
    return this.#change(() => service.renameWishlist({ wishlistId: id, name }));
  }

  async deleteWishlist(id: string): Promise<SafeResult<null>> {
    const result = await this.#change(() => service.deleteWishlist(id));
    if (!result.ok) return result;

    delete this.#pendingLoads[id];
    const remainingItems = { ...this.#itemsByWishlist };
    delete remainingItems[id];
    this.#itemsByWishlist = remainingItems;
    if (this.#activeWishlistId === id) this.#activeWishlistId = null;
    return result;
  }

  async setDefaultWishlist(id: string): Promise<SafeResult<null>> {
    const result = await this.#change(() => service.setDefaultWishlist(id));
    if (result.ok) await this.selectWishlist(id);
    return result;
  }

  addItem(wishlistId: string, modelId: string): Promise<SafeResult<WishlistItem>> {
    return this.#change(
      () =>
        service.addItem({
          wishlistId,
          railwayModelId: modelId,
          priority: null,
          status: null,
          desiredPriceAmount: null,
          desiredPriceCurrency: null,
          notes: null,
          addedDate: null
        }),
      wishlistId
    );
  }

  /** Adds a model to the catalogue, unless it is already there, and to a wishlist */
  addRailwayModelToWishlist(
    args: AddRailwayModelToWishListArgs
  ): Promise<SafeResult<AddRailwayModelResult>> {
    return this.#change(() => service.addRailwayModel(args), args.wishlistId);
  }

  updateItem(args: UpdateWishlistItemArgs): Promise<SafeResult<WishlistItem>> {
    return this.#change(() => service.updateItem(args), args.wishlistId);
  }

  removeItem(wishlistId: string, itemId: string): Promise<SafeResult<null>> {
    return this.#change(() => service.removeItem(itemId), wishlistId);
  }

  async moveItemToList(
    itemId: string,
    fromWishlistId: string,
    toWishlistId: string
  ): Promise<SafeResult<null>> {
    if (!this.#itemsByWishlist[fromWishlistId]?.some(({ id }) => id === itemId)) {
      return {
        ok: false,
        error: { kind: 'not_found', message: m.wishlist_item_not_found(), retryable: false }
      };
    }
    return this.#change(
      () =>
        service.moveItem({
          itemId,
          destinationWishlistId: toWishlistId,
          wishlistId: fromWishlistId
        }),
      fromWishlistId,
      toWishlistId
    );
  }

  /** Records the purchase of an item. The caller refreshes the collection, which gets the model. */
  purchaseItem(args: PurchaseWishlistArgs): Promise<SafeResult<null>> {
    return this.#change(() => service.purchaseItem(args), args.wishlistId);
  }

  trackPrice(args: TrackWishlistPriceArgs): Promise<SafeResult<WishlistItem>> {
    return this.#change(() => service.trackPrice(args), args.wishlistId);
  }

  removePrice(args: RemoveWishlistPriceArgs): Promise<SafeResult<WishlistItem>> {
    return this.#change(() => service.removePrice(args), args.wishlistId);
  }
}

export function createWishlistState() {
  return new WishlistState();
}

export const [getWishlistContext, setWishlistContext] = createContext<WishlistState>();
