import type {
  Manufacturer,
  SceneryProduct,
  SceneryProductArgs,
  SceneryProductView,
  SellerView
} from '#lib/bindings.ts';
import type { SafeResult } from '#lib/shared/domain/index.ts';
import { logged } from '#lib/shared/services/index.ts';
import {
  getSceneryProductForm,
  getSceneryProducts,
  getSceneryPurchaseOptions,
  saveSceneryProduct
} from '../services/SceneryInventoryService';

/** What can be chosen in the form of a purchase */
export class SceneryPurchaseOptions {
  #products = $state.raw<SceneryProductView[]>([]);
  #sellers = $state.raw<SellerView[]>([]);
  #isLoading = $state(false);
  #hasFailed = $state(false);
  #request = 0;

  get products(): SceneryProductView[] {
    return this.#products;
  }

  get sellers(): SellerView[] {
    return this.#sellers;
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
    const result = await getSceneryPurchaseOptions();
    if (request !== this.#request) return;

    this.#isLoading = false;
    this.#hasFailed = !result.ok;
    if (!result.ok) {
      console.error('[Scenery] Failed to load the purchase form:', result.error);
      return;
    }
    this.#products = result.data.products;
    this.#sellers = result.data.sellers;
  }

  /** Reads only the products again, so that the rest of the form stays as it is */
  async reloadProducts(): Promise<SafeResult<SceneryProductView[]>> {
    const result = await getSceneryProducts();
    if (result.ok) this.#products = result.data;
    return result;
  }
}

/** The product in the form. Its drawer opens from several pages, each with its own state. */
export class SceneryProductEditor {
  #manufacturers = $state.raw<Manufacturer[]>([]);
  #isLoading = $state(false);
  #hasFailed = $state(false);
  #request = 0;

  get manufacturers(): Manufacturer[] {
    return this.#manufacturers;
  }

  get isLoading(): boolean {
    return this.#isLoading;
  }

  get hasFailed(): boolean {
    return this.#hasFailed;
  }

  /**
   * Reads the product with the id, or only the choices for a new one, and gives it to the form.
   * An answer that comes after a newer request is ignored.
   */
  async load(id: string | null, show: (product: SceneryProduct | null) => void): Promise<void> {
    const request = ++this.#request;
    this.#isLoading = true;
    this.#hasFailed = false;
    const result = await getSceneryProductForm(id);
    if (request !== this.#request) return;

    this.#isLoading = false;
    this.#hasFailed = !result.ok;
    if (!result.ok) {
      console.error('[Scenery] Failed to load the product:', result.error);
      return;
    }
    this.#manufacturers = result.data.manufacturers;
    show(result.data.product);
  }

  /** Updates the product with the id, or creates one without it. Returns the id. */
  save(id: string | null, args: SceneryProductArgs): Promise<SafeResult<string>> {
    return logged('[Scenery] Failed to save the product', saveSceneryProduct(id, args));
  }
}
