import type {
  NewTrackInventoryArgs,
  RenameTrackInventoryArgs,
  CreateTrackProductArgs,
  SetTrackItemQuantityArgs,
  TrackInventoryListItem,
  TrackInventoryView,
  TrackProductView,
  Language,
  AddTrackPurchaseArgs,
  UpdateTrackPurchaseArgs,
  DeleteTrackPurchaseArgs
} from '$lib/bindings';
import { commands } from '$lib/bindings';
import { getContext, setContext } from 'svelte';

const TRACK_INVENTORY_CONTEXT_KEY = Symbol('track-inventory-service');

/**
 * Service for managing track inventories
 */
export class TrackInventoryService {
  /**
   * Fetch all track inventories
   */
  async fetchInventories(): Promise<TrackInventoryListItem[]> {
    return await commands.getTrackInventories();
  }

  /**
   * Fetch a single track inventory by ID
   */
  async fetchInventory(id: string, lang: Language): Promise<TrackInventoryView> {
    return await commands.getTrackInventory(id, lang);
  }

  /**
   * Fetch all track products
   */
  async fetchProducts(lang: Language = 'en'): Promise<TrackProductView[]> {
    return await commands.getTrackProducts(lang);
  }

  /**
   * Create a new track inventory
   */
  async createInventory(input: NewTrackInventoryArgs): Promise<string> {
    return await commands.createTrackInventory(input);
  }

  /**
   * Rename an existing track inventory
   */
  async renameInventory(input: RenameTrackInventoryArgs): Promise<void> {
    await commands.renameTrackInventory(input);
  }

  /**
   * Delete a track inventory
   */
  async deleteInventory(id: string): Promise<void> {
    await commands.deleteTrackInventory(id);
  }

  /**
   * Add a purchase to a track inventory.
   * Uses plain numbers instead of bigint to avoid JSON.stringify serialization issues.
   */
  async addPurchase(input: AddTrackPurchaseArgs): Promise<void> {
    await commands.addTrackPurchase(input);
  }

  /**
   * Change a purchase; the stock follows the quantity and product.
   */
  async updatePurchase(input: UpdateTrackPurchaseArgs): Promise<void> {
    await commands.updateTrackPurchase(input);
  }

  /**
   * Delete a purchase and take its pieces out of the stock.
   */
  async deletePurchase(input: DeleteTrackPurchaseArgs): Promise<void> {
    await commands.deleteTrackPurchase(input);
  }

  /**
   * Create a new track product
   */
  async createProduct(input: CreateTrackProductArgs): Promise<string> {
    return await commands.createTrackProduct(input);
  }

  /**
   * Set the required quantity for a track item in an inventory
   */
  async setItemRequired(inventoryId: string, trackId: string, required: number): Promise<void> {
    await commands.setItemRequired({ inventoryId, trackId, required });
  }

  /**
   * Set the quantity of a track item in an inventory.
   * Quantity <= 0 removes the item from inventory.
   */
  async setItemQuantity(input: SetTrackItemQuantityArgs): Promise<void> {
    await commands.setTrackItemQuantity(input);
  }

  /**
   * Remove a track item from inventory by setting quantity to zero.
   */
  async removeItem(inventoryId: string, trackId: string): Promise<void> {
    await this.setItemQuantity({ inventoryId, trackId, quantity: 0 });
  }
}

/**
 * Set the TrackInventoryService in Svelte context
 */
export function setTrackInventoryContext(service: TrackInventoryService): void {
  setContext(TRACK_INVENTORY_CONTEXT_KEY, service);
}

/**
 * Get the TrackInventoryService from Svelte context
 */
export function getTrackInventoryContext(): TrackInventoryService {
  const service = getContext<TrackInventoryService>(TRACK_INVENTORY_CONTEXT_KEY);
  if (!service) {
    throw new Error('TrackInventoryService not found in context. Did you forget to initialize it?');
  }
  return service;
}
