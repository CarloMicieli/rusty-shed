import { getContext, setContext } from 'svelte';
import { commands } from '$lib/bindings';
import type {
  Language,
  Manufacturer,
  NewSceneryInventoryArgs,
  SceneryInventoryListItem,
  SceneryInventoryView,
  SceneryProduct,
  SceneryProductArgs,
  SceneryProductView,
  SceneryPurchaseArgs,
  SellerView
} from '$lib/bindings';

const CONTEXT_KEY = Symbol('scenery-inventory-service');

/** Access to the scenery products, their stock and purchases */
export class SceneryInventoryService {
  async fetchInventories(): Promise<SceneryInventoryListItem[]> {
    return commands.getSceneryInventories();
  }

  async fetchInventory(id: string, lang: Language): Promise<SceneryInventoryView> {
    return commands.getSceneryInventory(id, lang);
  }

  async createInventory(input: NewSceneryInventoryArgs): Promise<string> {
    return commands.createSceneryInventory(input);
  }

  async renameInventory(id: string, newName: string): Promise<void> {
    await commands.renameSceneryInventory({ id, newName });
  }

  async deleteInventory(id: string): Promise<void> {
    await commands.deleteSceneryInventory(id);
  }

  /** Sets the stock of a product; zero takes it out of the inventory */
  async setQuantity(inventoryId: string, sceneryId: string, quantity: number): Promise<void> {
    await commands.setSceneryItemQuantity({ inventoryId, sceneryId, quantity });
  }

  async fetchProducts(lang: Language): Promise<SceneryProductView[]> {
    return commands.getSceneryProducts(lang);
  }

  /** Reads a product with the texts of every language */
  async fetchProduct(id: string): Promise<SceneryProduct> {
    return commands.getSceneryProduct(id);
  }

  /** Finds the ids of the products that show every word of the query */
  async searchProducts(query: string, lang: Language): Promise<string[]> {
    return commands.searchSceneryProducts(query, lang);
  }

  /** Updates the product with the id, or creates one without it. Returns the id. */
  async saveProduct(id: string | null, input: SceneryProductArgs): Promise<string> {
    if (id === null) return commands.createSceneryProduct(input);
    await commands.updateSceneryProduct(id, input);
    return id;
  }

  /** Updates the purchase with the id, or adds one without it; the stock follows */
  async savePurchase(id: string | null, input: SceneryPurchaseArgs): Promise<void> {
    if (id === null) await commands.addSceneryPurchase(input);
    else await commands.updateSceneryPurchase(id, input);
  }

  async deletePurchase(inventoryId: string, purchaseId: string): Promise<void> {
    await commands.deleteSceneryPurchase({ inventoryId, purchaseId });
  }

  async fetchManufacturers(): Promise<Manufacturer[]> {
    return commands.getManufacturers();
  }

  async fetchSellers(): Promise<SellerView[]> {
    return commands.getSellers();
  }
}

export function setSceneryInventoryContext(service: SceneryInventoryService): void {
  setContext(CONTEXT_KEY, service);
}

export function getSceneryInventoryContext(): SceneryInventoryService {
  const service = getContext<SceneryInventoryService | undefined>(CONTEXT_KEY);
  if (!service) throw new Error('SceneryInventoryService not found in context');
  return service;
}
