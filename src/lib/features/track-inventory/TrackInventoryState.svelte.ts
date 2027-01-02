import { createContext } from 'svelte';
import type {
  AddTrackPurchaseArgs,
  Manufacturer,
  TrackInventoryItemView,
  TrackInventoryListItem,
  TrackInventoryView,
  TrackProductView,
  TrackPurchaseView,
  UpdateTrackProductArgs,
  UpdateTrackPurchaseArgs
} from '#lib/bindings.ts';
import { InventoryState } from '#lib/features/accessories/index.ts';
import * as m from '#lib/paraglide/messages.js';
import type { SafeResult } from '#lib/shared/domain/index.ts';
import { logged } from '#lib/shared/services/index.ts';
import type { FilterGroup } from '#lib/utils/filter-groups.ts';
import * as service from './services/TrackInventoryService';
import { groupItems, matchesQuery, shortage } from './utils/track-items';

/** The track inventories and the one on screen, for their page */
export class TrackInventoryState extends InventoryState<
  TrackInventoryListItem,
  TrackInventoryView
> {
  query = $state('');
  /** Shows only the pieces that are still to buy */
  missingOnly = $state(false);
  /** The track whose details are open, if any */
  shownTrackId = $state<string | null>(null);

  /** What the search finds, before the filter */
  readonly #found = $derived(
    (this.inventory?.items ?? []).filter((item) => matchesQuery(item, this.query))
  );
  readonly #missing = $derived(this.#found.filter((item) => shortage(item) > 0));
  /** What the search and the filter leave */
  readonly items = $derived(this.missingOnly ? this.#missing : this.#found);
  readonly groups = $derived(groupItems(this.items));
  /** The filter for the pieces that are still to buy */
  readonly filter: FilterGroup = $derived({
    id: 'missing',
    title: m.collection_filters_title(),
    options: [
      {
        value: 'missing',
        label: m.track_filter_missing(),
        count: this.#missing.length,
        selected: this.missingOnly,
        onSelect: () => (this.missingOnly = !this.missingOnly)
      }
    ]
  });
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

  /** Whether the search or the filter is in use */
  get hasActiveFilters(): boolean {
    return this.query.trim() !== '' || this.missingOnly;
  }

  clearFilters(): void {
    this.query = '';
    this.missingOnly = false;
  }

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
  setQuantities(
    inventoryId: string,
    item: TrackInventoryItemView,
    quantity: number,
    required: number
  ): Promise<SafeResult<null>> {
    return this.thenLoad(
      service.setTrackQuantities({
        inventoryId,
        trackId: item.track_id,
        quantity: quantity === item.quantity ? undefined : quantity,
        required: required === item.required ? undefined : required
      })
    );
  }

  /** Adds to the stock of the inventory on screen, without a purchase */
  addTrack(trackId: string, quantity: number): Promise<SafeResult<null>> {
    const inventoryId = this.activeId;
    return this.thenLoad(
      service.addTrackItem({
        inventoryId,
        // For the inventory that is created when there is none yet
        newInventoryName: inventoryId ? null : m.track_default_inventory(),
        trackId,
        quantity
      })
    );
  }

  removeTrack(inventoryId: string, trackId: string): Promise<SafeResult<null>> {
    return this.thenLoad(service.removeTrack(inventoryId, trackId));
  }

  updateProduct(args: UpdateTrackProductArgs): Promise<SafeResult<null>> {
    return this.thenLoad(service.updateTrackProduct(args));
  }

  /** The manufacturers that a product can have */
  readManufacturers(): Promise<SafeResult<Manufacturer[]>> {
    return logged('[Tracks] Failed to load the manufacturers', service.getManufacturers());
  }

  addPurchase(args: AddTrackPurchaseArgs): Promise<SafeResult<string>> {
    const target = args.id ? args : { ...args, newInventoryName: m.track_default_inventory() };
    return this.thenLoad(service.addTrackPurchase(target));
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
    this.clearFilters();
  }
}

export const [getTrackInventoryContext, setTrackInventoryContext] =
  createContext<TrackInventoryState>();
