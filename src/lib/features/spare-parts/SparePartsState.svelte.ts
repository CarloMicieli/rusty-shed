import { createContext } from 'svelte';
import type {
  SpareProductHistoryView,
  SpareProductView,
  SparePurchaseArgs,
  SparePurchaseView
} from '#lib/bindings.ts';
import type { NormalizedError, SafeResult } from '#lib/shared/domain/index.ts';
import { logged } from '#lib/shared/services/index.ts';
import * as service from './services/SparePartsService';
import { filterSpareProducts } from './utils/spare-parts';

/**
 * The spare products and the one whose details are open, for their page.
 *
 * A change loads them again once it is saved, and returns its result for the component to show.
 */
export class SparePartsState {
  #products = $state.raw<SpareProductView[] | null>(null);
  #error = $state.raw<NormalizedError | null>(null);
  #history = $state.raw<SpareProductHistoryView | null>(null);
  #historyError = $state.raw<NormalizedError | null>(null);
  #shownId: string | null = null;
  #listRequest = 0;
  #historyRequest = 0;

  query = $state('');
  readonly found: SpareProductView[] = $derived(
    filterSpareProducts(this.#products ?? [], this.query)
  );

  /** Null until the first successful load */
  get products(): SpareProductView[] | null {
    return this.#products;
  }

  get error(): NormalizedError | null {
    return this.#error;
  }

  /** The product whose details are open, with what was bought and used */
  get history(): SpareProductHistoryView | null {
    return this.#history;
  }

  /** Why the details could not be read the last time */
  get historyError(): NormalizedError | null {
    return this.#historyError;
  }

  /** Reads the products, and the details when they are open */
  async load(): Promise<void> {
    const request = ++this.#listRequest;
    this.#error = null;
    const result = await logged('[SpareParts] Failed to load', service.getSpareProducts());
    if (request !== this.#listRequest) return;
    if (!result.ok) {
      this.#error = result.error;
      return;
    }
    this.#products = result.data;
    if (this.#shownId) await this.show(this.#shownId);
  }

  async show(id: string): Promise<void> {
    const request = ++this.#historyRequest;
    this.#shownId = id;
    this.#historyError = null;
    const result = await service.getSpareProductHistory(id);
    // They may have been closed, or asked for again, in the meantime
    if (request !== this.#historyRequest) return;
    if (result.ok) this.#history = result.data;
    else this.#historyError = result.error;
  }

  closeDetails(): void {
    this.#historyRequest++;
    this.#shownId = null;
    this.#history = null;
    this.#historyError = null;
  }

  /** Finds a purchase of the product whose details are open */
  findPurchase(id: string): SparePurchaseView | null {
    return this.#history?.purchases.find((purchase) => purchase.id === id) ?? null;
  }

  deleteProduct(id: string): Promise<SafeResult<null>> {
    return this.#thenLoad(service.deleteSpareProduct(id));
  }

  /** Updates the purchase with the id, or adds one without it; the stock follows */
  savePurchase(
    productId: string,
    purchaseId: string | null,
    purchase: SparePurchaseArgs
  ): Promise<SafeResult<void>> {
    return this.#thenLoad(service.saveSparePurchase(productId, purchaseId, purchase));
  }

  deletePurchase(spareProductId: string, purchaseId: string): Promise<SafeResult<null>> {
    return this.#thenLoad(service.deleteSparePurchase({ spareProductId, purchaseId }));
  }

  async #thenLoad<T>(change: Promise<SafeResult<T>>): Promise<SafeResult<T>> {
    const result = await logged('[SpareParts] Failed to save a change', change);
    if (result.ok) await this.load();
    return result;
  }
}

export const [getSparePartsContext, setSparePartsContext] = createContext<SparePartsState>();
