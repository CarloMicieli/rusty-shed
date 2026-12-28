import type {
  Manufacturer,
  SellerView,
  SpareProductArgs,
  SpareProductView
} from '#lib/bindings.ts';
import type { SafeResult } from '#lib/shared/domain/index.ts';
import { logged } from '#lib/shared/services/index.ts';
import {
  getSparePartManufacturers,
  getSpareProducts,
  getSparePurchaseOptions,
  saveSpareProduct
} from '../services/SparePartsService';

type SellerOption = Pick<SellerView, 'id' | 'name'>;

/** What can be chosen in the form of a purchase */
export class SparePurchaseOptions {
  #products = $state.raw<SpareProductView[]>([]);
  #sellers = $state.raw<SellerOption[]>([]);
  #isLoading = $state(false);
  #hasFailed = $state(false);
  #request = 0;

  get products(): SpareProductView[] {
    return this.#products;
  }

  get sellers(): SellerOption[] {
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
    const result = await getSparePurchaseOptions();
    if (request !== this.#request) return;

    this.#isLoading = false;
    this.#hasFailed = !result.ok;
    if (!result.ok) {
      console.error('[SpareParts] Failed to load the purchase form:', result.error);
      return;
    }
    this.#products = result.data.products;
    this.#sellers = result.data.sellers;
  }

  /** Reads only the products again, so that the rest of the form stays as it is */
  async reloadProducts(): Promise<SafeResult<SpareProductView[]>> {
    const result = await logged('[SpareParts] Failed to load the products', getSpareProducts());
    if (result.ok) this.#products = result.data;
    return result;
  }

  /** Offers a seller that was just created */
  addSeller(seller: SellerOption): void {
    this.#sellers = [...this.#sellers, seller];
  }
}

/** The product in the form. Its drawer opens from several pages, each with its own state. */
export class SpareProductEditor {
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

  async load(): Promise<void> {
    const request = ++this.#request;
    this.#isLoading = true;
    this.#hasFailed = false;
    const result = await getSparePartManufacturers();
    if (request !== this.#request) return;

    this.#isLoading = false;
    this.#hasFailed = !result.ok;
    if (result.ok) this.#manufacturers = result.data;
    else console.error('[SpareParts] Failed to load the product form:', result.error);
  }

  /** Updates the product with the id, or creates one without it. Returns the id. */
  save(id: string | null, args: SpareProductArgs): Promise<SafeResult<string>> {
    return logged('[SpareParts] Failed to save the product', saveSpareProduct(id, args));
  }
}
