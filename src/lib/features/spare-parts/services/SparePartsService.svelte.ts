import { getContext, setContext } from 'svelte';
import { commands } from '#lib/bindings.ts';
import type {
  Manufacturer,
  SellerView,
  SpareProductArgs,
  SpareProductHistoryView,
  SpareProductView,
  SparePurchaseArgs
} from '#lib/bindings.ts';
import { financeState } from '#lib/state/finance.svelte.ts';

const CONTEXT_KEY = Symbol('spare-parts-service');

/** Access to the spare products, their stock and purchases */
export class SparePartsService {
  async fetchProducts(): Promise<SpareProductView[]> {
    return commands.getSpareProducts();
  }

  /** Reads a product with everything bought and used */
  async fetchHistory(id: string): Promise<SpareProductHistoryView> {
    return commands.getSpareProductHistory(id);
  }

  /** Updates the product with the id, or creates one without it. Returns the id. */
  async saveProduct(id: string | null, product: SpareProductArgs): Promise<string> {
    if (id === null) return commands.createSpareProduct(product);
    await commands.updateSpareProduct({ id, product });
    return id;
  }

  async deleteProduct(id: string): Promise<void> {
    await commands.deleteSpareProduct(id);
  }

  /** Updates the purchase with the id, or adds one without it; stock and spending follow */
  async savePurchase(
    spareProductId: string,
    purchaseId: string | null,
    purchase: SparePurchaseArgs
  ): Promise<void> {
    if (purchaseId === null) await commands.addSparePurchase({ spareProductId, purchase });
    else await commands.updateSparePurchase({ spareProductId, purchaseId, purchase });
    void financeState.refresh();
  }

  async deletePurchase(spareProductId: string, purchaseId: string): Promise<void> {
    await commands.deleteSparePurchase({ spareProductId, purchaseId });
    void financeState.refresh();
  }

  async fetchManufacturers(): Promise<Manufacturer[]> {
    return commands.getManufacturers();
  }

  async fetchSellers(): Promise<SellerView[]> {
    return commands.getSellers();
  }
}

export function setSparePartsContext(service: SparePartsService): void {
  setContext(CONTEXT_KEY, service);
}

export function getSparePartsContext(): SparePartsService {
  const service = getContext<SparePartsService | undefined>(CONTEXT_KEY);
  if (!service) throw new Error('SparePartsService not found in context');
  return service;
}
