import { createContext } from 'svelte';
import type {
  SceneryInventoryItemView,
  SceneryInventoryListItem,
  SceneryInventoryView,
  SceneryProductView,
  SceneryPurchaseArgs,
  SceneryPurchaseView
} from '#lib/bindings.ts';
import { InventoryState } from '#lib/features/accessories/index.ts';
import * as m from '#lib/paraglide/messages.js';
import type { NormalizedError, SafeResult } from '#lib/shared/domain/index.ts';
import { FacetFilters } from '#lib/state/facet-filters.svelte.ts';
import * as service from './services/SceneryInventoryService';
import { groupSceneryItems, SCENERY_FACETS } from './utils/scenery-categories';

const SEARCH_DELAY = 200;

/** The scenery inventories and the one on screen, for their page */
export class SceneryInventoryState extends InventoryState<
  SceneryInventoryListItem,
  SceneryInventoryView
> {
  #query = $state('');
  /** The ids of the products found; null while nothing is searched */
  #found = $state.raw<string[] | null>(null);
  #searchError = $state.raw<NormalizedError | null>(null);
  #searchTimer: ReturnType<typeof setTimeout> | undefined;
  #searchRequest = 0;

  /** The product whose details are open, if any */
  shownProductId = $state<string | null>(null);

  readonly filters = new FacetFilters<SceneryInventoryItemView>(
    () => this.inventory?.items ?? [],
    SCENERY_FACETS
  );
  /** What the search and the filters leave */
  readonly items: SceneryInventoryItemView[] = $derived(
    (this.inventory?.items ?? []).filter(
      (item) => (this.#found?.includes(item.product.id) ?? true) && this.filters.matches(item)
    )
  );
  readonly groups = $derived(groupSceneryItems(this.items));
  readonly shownItem: SceneryInventoryItemView | undefined = $derived(
    this.inventory?.items.find((item) => item.product.id === this.shownProductId)
  );
  readonly shownPurchases: SceneryPurchaseView[] = $derived(
    (this.inventory?.purchases ?? []).filter(
      (purchase) => purchase.product.id === this.shownProductId
    )
  );
  /** Still known from its purchases when none are left in stock */
  readonly shownProduct: SceneryProductView | null = $derived(
    this.shownItem?.product ?? this.shownPurchases[0]?.product ?? null
  );

  get query(): string {
    return this.#query;
  }

  /** Searches once typing stops */
  set query(text: string) {
    this.#query = text;
    this.#search(SEARCH_DELAY);
  }

  /** Whether the search or a filter is in use */
  get hasActiveFilters(): boolean {
    return this.#query.trim() !== '' || this.filters.isActive;
  }

  clearFilters(): void {
    this.query = '';
    this.filters.clear();
  }

  /** Why the last search failed; the products stay as they were */
  get searchError(): NormalizedError | null {
    return this.#searchError;
  }

  /** For when the page is closed */
  cancelSearch(): void {
    clearTimeout(this.#searchTimer);
    this.#searchRequest++;
  }

  override async select(id: string | null): Promise<void> {
    const selected = super.select(id);
    // The texts may have changed as well
    this.#search(0);
    await selected;
  }

  findPurchase(id: string): SceneryPurchaseView | null {
    return this.inventory?.purchases.find((purchase) => purchase.id === id) ?? null;
  }

  /** Creates an inventory and opens it */
  create(name: string, description: string): Promise<SafeResult<string>> {
    return this.thenOpen(
      service.createSceneryInventory({ name, description: description || null })
    );
  }

  rename(id: string, newName: string): Promise<SafeResult<null>> {
    return this.thenLoad(service.renameSceneryInventory({ id, newName }));
  }

  delete(id: string): Promise<SafeResult<null>> {
    return this.thenLoad(service.deleteSceneryInventory(id));
  }

  setQuantity(inventoryId: string, sceneryId: string, quantity: number): Promise<SafeResult<null>> {
    return this.thenLoad(service.setSceneryQuantity({ inventoryId, sceneryId, quantity }));
  }

  /** Adds to the stock of the inventory on screen, without a purchase */
  addProduct(sceneryId: string, quantity: number): Promise<SafeResult<null>> {
    const args = { inventoryId: this.activeId, sceneryId, quantity };
    return this.thenLoad(service.addSceneryItem(this.#withInventory(args)));
  }

  /** Takes a product out of an inventory, which is what having none left means */
  removeProduct(inventoryId: string, sceneryId: string): Promise<SafeResult<null>> {
    return this.setQuantity(inventoryId, sceneryId, 0);
  }

  /** Updates the purchase with the id, or adds one without it */
  savePurchase(id: string | null, args: SceneryPurchaseArgs): Promise<SafeResult<void>> {
    return this.thenLoad(service.saveSceneryPurchase(id, this.#withInventory(args)));
  }

  deletePurchase(inventoryId: string, purchaseId: string): Promise<SafeResult<null>> {
    return this.thenLoad(service.deleteSceneryPurchase({ inventoryId, purchaseId }));
  }

  protected override readInventories(): Promise<SafeResult<SceneryInventoryListItem[]>> {
    return service.getSceneryInventories();
  }

  protected override readInventory(id: string): Promise<SafeResult<SceneryInventoryView>> {
    return service.getSceneryInventory(id);
  }

  protected override resetView(): void {
    this.shownProductId = null;
    this.#query = '';
    this.filters.clear();
  }

  /** Names the inventory that is created when there is none yet */
  #withInventory<T extends { inventoryId?: string | null }>(args: T) {
    return args.inventoryId
      ? args
      : { ...args, inventoryId: null, newInventoryName: m.scenery_default_inventory() };
  }

  /** Only the answer to the last search counts */
  #search(delay: number): void {
    this.cancelSearch();
    const request = this.#searchRequest;
    const text = this.#query.trim();
    this.#searchError = null;
    if (!text) {
      this.#found = null;
      return;
    }
    this.#searchTimer = setTimeout(async () => {
      const result = await service.searchSceneryProducts(text);
      if (request !== this.#searchRequest) return;
      if (result.ok) this.#found = result.data;
      else this.#searchError = result.error;
    }, delay);
  }
}

export const [getSceneryInventoryContext, setSceneryInventoryContext] =
  createContext<SceneryInventoryState>();
