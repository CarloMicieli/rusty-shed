import type { Manufacturer, SellerView } from '#lib/bindings.ts';
import type { SafeResult } from '#lib/shared/domain/index.ts';
import { getManufacturers, getSellers } from './services/WishlistService';

/** What can be chosen in a field of a form */
export class FormOptions<T> {
  readonly #fetch: () => Promise<SafeResult<T[]>>;
  #items = $state.raw<T[]>([]);
  #isLoading = $state(false);
  #hasFailed = $state(false);

  constructor(fetch: () => Promise<SafeResult<T[]>>) {
    this.#fetch = fetch;
  }

  get items(): T[] {
    return this.#items;
  }

  get isLoading(): boolean {
    return this.#isLoading;
  }

  get hasFailed(): boolean {
    return this.#hasFailed;
  }

  async load(): Promise<void> {
    this.#isLoading = true;
    this.#hasFailed = false;
    const result = await this.#fetch();
    this.#isLoading = false;
    if (result.ok) {
      this.#items = result.data;
    } else {
      console.error('[Wishlist] Failed to load the options of a form:', result.error);
      this.#hasFailed = true;
    }
  }

  /** Adds one that was just created in the form */
  add(item: T): void {
    this.#items = [...this.#items, item];
  }
}

export const createSellerOptions = () => new FormOptions<SellerView>(getSellers);
export const createManufacturerOptions = () => new FormOptions<Manufacturer>(getManufacturers);
