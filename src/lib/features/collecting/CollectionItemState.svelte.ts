import type {
  CollectionItemView,
  MaintenanceCardView,
  RailwayModelView,
  SellerView
} from '#lib/bindings.ts';
import type { NormalizedError } from '#lib/shared/domain/index.ts';
import { logged } from '#lib/shared/services/index.ts';
import type { CollectionState } from './CollectionState.svelte';
import { getItemDetails, getItemMaintenance } from './services/CollectionService';

/** One model of the collection with its details and its past services, for its page */
export class CollectionItemState {
  readonly #id: string;
  readonly #collection: CollectionState;

  #item = $state.raw<CollectionItemView | null>(null);
  #model = $state.raw<RailwayModelView | null>(null);
  #imagePath = $state.raw<string | null>(null);
  #seller = $state.raw<SellerView | null>(null);
  #isLoading = $state(true);
  #isMissing = $state(false);
  #error = $state.raw<NormalizedError | null>(null);
  #services = $state.raw<MaintenanceCardView[]>([]);
  #servicesFailed = $state(false);
  #request = 0;
  #servicesRequest = 0;

  constructor(id: string, collection: CollectionState) {
    this.#id = id;
    this.#collection = collection;
  }

  get item(): CollectionItemView | null {
    return this.#item;
  }

  get model(): RailwayModelView | null {
    return this.#model;
  }

  get imagePath(): string | null {
    return this.#imagePath;
  }

  get seller(): SellerView | null {
    return this.#seller;
  }

  /** Until the first load ends: later ones keep the model on screen */
  get isLoading(): boolean {
    return this.#isLoading;
  }

  /** Whether the collection has no such model */
  get isMissing(): boolean {
    return this.#isMissing;
  }

  get error(): NormalizedError | null {
    return this.#error;
  }

  /** The maintenance cards of its vehicles */
  get services(): MaintenanceCardView[] {
    return this.#services;
  }

  get servicesFailed(): boolean {
    return this.#servicesFailed;
  }

  /** `refresh` reads the collection again too, after a change that it doesn't know about */
  async load({ refresh = false } = {}): Promise<void> {
    const request = ++this.#request;
    await (refresh ? this.#collection.forceRefresh() : this.#collection.fetchCollection());
    if (request !== this.#request) return;

    const item = this.#collection.getItemById(this.#id);
    if (!item) {
      this.#error = this.#collection.error;
      this.#isMissing = this.#error === null;
      this.#isLoading = false;
      return;
    }
    this.#isMissing = false;
    this.#item = item;

    const result = await logged(
      '[Collection] Failed to load a model',
      getItemDetails(item.railwayModel.railwayModelId, item.purchaseInfo?.data.seller ?? null)
    );
    if (request !== this.#request) return;
    this.#isLoading = false;
    this.#error = result.ok ? null : result.error;
    if (!result.ok) return;
    this.#model = result.data.model;
    this.#imagePath = result.data.image_path;
    this.#seller = result.data.seller;
  }

  async loadServices(): Promise<void> {
    const request = ++this.#servicesRequest;
    const result = await logged(
      '[Collection] Failed to load the services',
      getItemMaintenance(this.#id)
    );
    if (request !== this.#servicesRequest) return;
    this.#servicesFailed = !result.ok;
    if (result.ok) this.#services = result.data;
  }
}
