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
import { InventoryState } from '#lib/features/accessories/index.ts';
import type { SafeResult } from '#lib/shared/domain/index.ts';
import * as service from './services/TrackInventoryService';
import { groupItems, matchesQuery } from './utils/track-items';

/** The track inventories and the one on screen, for their page */
export class TrackInventoryState extends InventoryState<
  TrackInventoryListItem,
  TrackInventoryView
> {
  query = $state('');
  /** The track whose details are open, if any */
  shownTrackId = $state<string | null>(null);

  readonly groups = $derived(
    groupItems((this.inventory?.items ?? []).filter((item) => matchesQuery(item, this.query)))
  );
  readonly shownItem: TrackInventoryItemView | undefined = $derived(
    this.inventory?.items.find((item) => item.track_id === this.shownTrackId)
  );
  readonly shownPurchases = $derived(
    (this.inventory?.purchases ?? []).filter(
      (purchase) => purchase.track_product.track_id === this.shownTrackId
    )
  );
  /** Still known from its purchases when none are left in stock */
  readonly shownProduct: TrackProductView | null = $derived(
    this.shownItem?.track_product ?? this.shownPurchases[0]?.track_product ?? null
  );

  findPurchase(id: string): TrackPurchaseView | null {
    return this.inventory?.purchases.find((purchase) => purchase.id === id) ?? null;
  }

  /** Creates an inventory and opens it */
  create(name: string, description: string): Promise<SafeResult<string>> {
    return this.thenOpen(service.createTrackInventory({ name, description: description || null }));
  }

  rename(id: string, newName: string): Promise<SafeResult<null>> {
    return this.thenLoad(service.renameTrackInventory({ id, newName }));
  }

  delete(id: string): Promise<SafeResult<null>> {
    return this.thenLoad(service.deleteTrackInventory(id));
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
    return this.thenLoad(service.removeTrack(inventoryId, trackId));
  }

  addPurchase(args: AddTrackPurchaseArgs): Promise<SafeResult<string>> {
    return this.thenLoad(service.addTrackPurchase(args));
  }

  updatePurchase(args: UpdateTrackPurchaseArgs): Promise<SafeResult<null>> {
    return this.thenLoad(service.updateTrackPurchase(args));
  }

  deletePurchase(inventoryId: string, purchaseId: string): Promise<SafeResult<null>> {
    return this.thenLoad(service.deleteTrackPurchase({ inventoryId, purchaseId }));
  }

  protected override readInventories(): Promise<SafeResult<TrackInventoryListItem[]>> {
    return service.getTrackInventories();
  }

  protected override readInventory(id: string): Promise<SafeResult<TrackInventoryView>> {
    return service.getTrackInventory(id);
  }

  protected override resetView(): void {
    this.shownTrackId = null;
    this.query = '';
  }
}

export const [getTrackInventoryContext, setTrackInventoryContext] =
  createContext<TrackInventoryState>();
