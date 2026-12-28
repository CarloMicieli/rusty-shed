import type { RailwayModelView, WishlistItem } from '#lib/bindings.ts';
import type { NormalizedError } from '#lib/shared/domain/index.ts';
import { logged } from '#lib/shared/services/index.ts';
import { getModelWithImage, getWishlist } from './services/WishlistService';

/** One item of a wishlist, for its own page */
export class WishlistItemState {
  readonly #wishlistId: string;
  readonly #itemId: string;
  #item = $state.raw<WishlistItem | null>(null);
  #wishlistName = $state('');
  #model = $state.raw<RailwayModelView | null>(null);
  #imagePath = $state<string | null>(null);
  #isMissing = $state(false);
  #error = $state.raw<NormalizedError | null>(null);
  #request = 0;

  constructor(wishlistId: string, itemId: string) {
    this.#wishlistId = wishlistId;
    this.#itemId = itemId;
  }

  get item(): WishlistItem | null {
    return this.#item;
  }

  get wishlistName(): string {
    return this.#wishlistName;
  }

  get model(): RailwayModelView | null {
    return this.#model;
  }

  get imagePath(): string | null {
    return this.#imagePath;
  }

  /** The wishlist is gone, or no longer has the item */
  get isMissing(): boolean {
    return this.#isMissing;
  }

  /** Why the latest load failed. The item loaded before it, if any, stays. */
  get error(): NormalizedError | null {
    return this.#error;
  }

  async load(): Promise<void> {
    const request = ++this.#request;
    const wishlist = await logged(
      '[Wishlist] Failed to load the wishlist',
      getWishlist(this.#wishlistId)
    );
    if (request !== this.#request) return;
    if (!wishlist.ok) {
      this.#error = wishlist.error;
      return;
    }

    const item = wishlist.data?.items?.find(({ id }) => id === this.#itemId);
    if (!wishlist.data || !item) {
      this.#error = null;
      this.#isMissing = true;
      return;
    }

    const details = await logged(
      '[Wishlist] Failed to load a model',
      getModelWithImage(item.railwayModelId)
    );
    if (request !== this.#request) return;
    if (!details.ok) {
      this.#error = details.error;
      return;
    }

    this.#error = null;
    this.#isMissing = false;
    this.#wishlistName = wishlist.data.name;
    this.#item = item;
    this.#model = details.data.model;
    this.#imagePath = details.data.imagePath;
  }
}
