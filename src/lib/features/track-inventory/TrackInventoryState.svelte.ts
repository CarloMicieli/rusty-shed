import { createContext } from 'svelte';
import type {
  AddTrackPurchaseArgs,
  TrackInventoryItemView,
  TrackInventoryListItem,
  TrackInventoryView,
  TrackProductView,
  TrackPurchaseView,
  UpdateTrackPurchaseArgs
} from '#lib/bindings.ts';
import type { NormalizedError, SafeResult } from '#lib/shared/domain/index.ts';
import * as service from './services/TrackInventoryService';
import { groupItems, matchesQuery } from './utils/track-items';

/**
 * The track inventories and the one on screen, for their page.
 *
 * A change loads them again once it is saved, and returns its result for the component to show.
 */
export class TrackInventoryState {
  #inventories = $state.raw<TrackInventoryListItem[] | null>(null);
  #activeId = $state<string | null>(null);
  #inventory = $state.raw<TrackInventoryView | null>(null);
  #error = $state.raw<NormalizedError | null>(null);
  #listRequest = 0;
  #inventoryRequest = 0;

  query = $state('');
  /** The track whose details are open, if any */
  shownTrackId = $state<string | null>(null);

  readonly groups = $derived(
    groupItems((this.#inventory?.items ?? []).filter((item) => matchesQuery(item, this.query)))
  );
  readonly shownItem: TrackInventoryItemView | undefined = $derived(
    this.#inventory?.items.find((item) => item.track_id === this.shownTrackId)
  );
  readonly shownPurchases = $derived(
    (this.#inventory?.purchases ?? []).filter(
      (purchase) => purchase.track_product.track_id === this.shownTrackId
    )
  );
  /** Still known from its purchases when none are left in stock */
  readonly shownProduct: TrackProductView | null = $derived(
    this.shownItem?.track_product ?? this.shownPurchases[0]?.track_product ?? null
  );

  /** Null until the first successful load */
  get inventories(): TrackInventoryListItem[] | null {
    return this.#inventories;
  }

  get activeId(): string | null {
    return this.#activeId;
  }

  /** The selected inventory; null while it loads */
  get inventory(): TrackInventoryView | null {
    return this.#inventory;
  }

  get error(): NormalizedError | null {
    return this.#error;
  }

  /** Reads the list and the given inventory, or the first one when that is gone */
  async load(id: string | null = this.#activeId): Promise<void> {
    const request = ++this.#listRequest;
    const activeBefore = this.#activeId;
    this.#error = null;
    const result = await service.getTrackInventories();
    if (request !== this.#listRequest) return;
    if (!result.ok) {
      this.#error = result.error;
      return;
    }

    this.#inventories = result.data;
    // Whoever chose another one in the meantime wants to stay there
    const wanted = this.#activeId === activeBefore ? id : this.#activeId;
    const isThere = result.data.some((other) => other.id === wanted);
    await this.select(isThere ? wanted : (result.data[0]?.id ?? null));
  }

  async select(id: string | null): Promise<void> {
    const request = ++this.#inventoryRequest;
    if (id !== this.#activeId) {
      this.#inventory = null;
      this.shownTrackId = null;
      this.query = '';
    }
    this.#activeId = id;
    this.#error = null;
    if (id === null) return;

    const result = await service.getTrackInventory(id);
    // This or another one was asked for again in the meantime
    if (request !== this.#inventoryRequest) return;
    if (result.ok) this.#inventory = result.data;
    else this.#error = result.error;
  }

  findPurchase(id: string): TrackPurchaseView | null {
    return this.#inventory?.purchases.find((purchase) => purchase.id === id) ?? null;
  }

  /** Creates an inventory and opens it */
  async create(name: string, description: string): Promise<SafeResult<string>> {
    const result = await service.createTrackInventory({ name, description });
    if (result.ok) await this.load(result.data);
    return result;
  }

  rename(id: string, newName: string): Promise<SafeResult<null>> {
    return this.#thenLoad(service.renameTrackInventory({ id, newName }));
  }

  delete(id: string): Promise<SafeResult<null>> {
    return this.#thenLoad(service.deleteTrackInventory(id));
  }

  /** Saves the quantities that changed */
  async setQuantities(
    inventoryId: string,
    item: TrackInventoryItemView,
    quantity: number,
    required: number
  ): Promise<SafeResult<void>> {
    const result = await service.setTrackQuantities({
      inventoryId,
      trackId: item.track_id,
      quantity: quantity === item.quantity ? undefined : quantity,
      required: required === item.required ? undefined : required
    });
    // Also after a failure, as one of the two may be saved
    await this.load();
    return result;
  }

  removeTrack(inventoryId: string, trackId: string): Promise<SafeResult<null>> {
    return this.#thenLoad(service.removeTrack(inventoryId, trackId));
  }

  addPurchase(args: AddTrackPurchaseArgs): Promise<SafeResult<string>> {
    return this.#thenLoad(service.addTrackPurchase(args));
  }

  updatePurchase(args: UpdateTrackPurchaseArgs): Promise<SafeResult<null>> {
    return this.#thenLoad(service.updateTrackPurchase(args));
  }

  deletePurchase(inventoryId: string, purchaseId: string): Promise<SafeResult<null>> {
    return this.#thenLoad(service.deleteTrackPurchase({ inventoryId, purchaseId }));
  }

  async #thenLoad<T>(change: Promise<SafeResult<T>>): Promise<SafeResult<T>> {
    const result = await change;
    if (result.ok) await this.load();
    return result;
  }
}

export const [getTrackInventoryContext, setTrackInventoryContext] =
  createContext<TrackInventoryState>();
