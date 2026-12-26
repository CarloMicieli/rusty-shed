import type { RailwayModelView } from '#lib/bindings.ts';
import { getModel } from './services/WishlistService';

/** The model that an item of a wishlist stands for. An item is shown without it when it can't load. */
export class ItemModel {
  #model = $state.raw<RailwayModelView | null>(null);

  get model(): RailwayModelView | null {
    return this.#model;
  }

  async load(railwayModelId: string): Promise<void> {
    const result = await getModel(railwayModelId);
    if (result.ok) this.#model = result.data;
    else console.warn('[Wishlist] Failed to load the model of an item:', result.error);
  }
}
