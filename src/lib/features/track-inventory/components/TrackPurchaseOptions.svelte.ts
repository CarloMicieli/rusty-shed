import type {
  CreateTrackProductArgs,
  Manufacturer,
  SellerView,
  TrackProductView
} from '#lib/bindings.ts';
import type { SafeResult } from '#lib/shared/domain/index.ts';
import { logged } from '#lib/shared/services/index.ts';
import {
  createTrackProduct,
  getTrackProducts,
  getTrackPurchaseOptions
} from '../services/TrackInventoryService';

/** What can be chosen in the form of a purchase */
export class TrackPurchaseOptions {
  #products = $state.raw<TrackProductView[]>([]);
  #sellers = $state.raw<SellerView[]>([]);
  #manufacturers = $state.raw<Manufacturer[]>([]);
  #isLoading = $state(false);
  #hasFailed = $state(false);
  #request = 0;

  get products(): TrackProductView[] {
    return this.#products;
  }

  get sellers(): SellerView[] {
    return this.#sellers;
  }

  get manufacturers(): Manufacturer[] {
    return this.#manufacturers;
  }

  get isLoading(): boolean {
    return this.#isLoading;
  }

  get hasFailed(): boolean {
    return this.#hasFailed;
  }

  async load(): Promise<void> {
    const request = ++this.#request;
    this.#isLoading = true;
    this.#hasFailed = false;
    const result = await getTrackPurchaseOptions();
    if (request !== this.#request) return;

    this.#isLoading = false;
    this.#hasFailed = !result.ok;
    if (!result.ok) {
      console.error('[Tracks] Failed to load the form:', result.error);
      return;
    }
    this.#products = result.data.products;
    this.#sellers = result.data.sellers;
    this.#manufacturers = result.data.manufacturers;
  }

  /** Reads only the products again, so that the rest of the form stays as it is */
  async reloadProducts(): Promise<SafeResult<TrackProductView[]>> {
    const result = await getTrackProducts();
    if (result.ok) this.#products = result.data;
    return result;
  }
}

/** Saves a new product. The dialog that uses it opens from several forms, each with its own state. */
export class NewTrackProduct {
  #isSaving = $state(false);

  get isSaving(): boolean {
    return this.#isSaving;
  }

  /** Returns the id of the product */
  async save(args: CreateTrackProductArgs): Promise<SafeResult<string>> {
    this.#isSaving = true;
    const result = await logged('[Tracks] Failed to create the product', createTrackProduct(args));
    this.#isSaving = false;
    return result;
  }
}
