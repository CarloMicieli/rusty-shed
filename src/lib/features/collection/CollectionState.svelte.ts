import { getLocale } from '#lib/paraglide/runtime.js';
import { setContext, getContext } from 'svelte';
import { toaster } from '#lib/toaster.ts';
import * as m from '#lib/paraglide/messages.js';
import scales from '#lib/data/constants/scales.json';
import { FIXED_TAG_META, sortAvailableTags, tagIcon } from '#lib/config/tags.ts';
import { SvelteSet } from 'svelte/reactivity';
import type {
  CollectionItemView,
  CollectionView,
  AddRailwayModelResult,
  AddRailwayModelToCollectionArgs,
  ReceivePreorderArgs
} from '#lib/bindings.ts';
import { existingModelMessage } from '#lib/features/catalogue/existing-model-message.ts';
import { safeInvoke, getErrorMessage } from '#lib/services/index.ts';
import { todayIsoDate } from '#lib/utils/local-date.ts';
import { isDeletedItem, isOwnedItem, isSoldItem } from './utils/cardDataMapper';

export type StatusFilter = 'active' | 'preordered' | 'sold';

export type FilterState = {
  query: string;
  /** @deprecated use `scales` multi-select instead */
  scale: string | null;
  scales: SvelteSet<string>;
  companies: SvelteSet<string>;
  categories: SvelteSet<string>;
  epochs: SvelteSet<string>;
  tags: SvelteSet<string>;
  /** Empty shows every status */
  statuses: SvelteSet<StatusFilter>;
};

export const availableScales = scales as { id: string; display: string }[];

function hasStatus(item: CollectionItemView, status: StatusFilter): boolean {
  switch (status) {
    case 'active':
      return isOwnedItem(item);
    case 'preordered':
      return item.purchaseInfo?.kind === 'preOrdered';
    case 'sold':
      return isSoldItem(item.purchaseInfo);
  }
}

const defaultStatuses = () => new SvelteSet<StatusFilter>(['active']);

const isDefaultStatuses = (statuses: Set<StatusFilter>) =>
  statuses.size === 1 && statuses.has('active');

function randomId() {
  if (typeof crypto !== 'undefined' && crypto.randomUUID) return crypto.randomUUID();
  return Math.random().toString(36).slice(2);
}

function toastError(id: string, message?: string) {
  // Note: Sonner API uses the first parameter as message, not an object
  // The id parameter is kept for backward compatibility but not used
  toaster.error(message || m.collection_toast_error(), { duration: 5000 });
}

/**
 * CollectionState manages the collection feature state and operations.
 *
 * Currently only supports fetching the collection.
 * CRUD operations will be added when backend commands are implemented.
 */
export class CollectionState {
  #collection = $state<CollectionView | null>(null);
  /** The language of the liveries and series in the collection; null when it is out of date */
  #language: string | null = null;
  #filters = $state<FilterState>({
    query: '',
    scale: null,
    scales: new SvelteSet(),
    companies: new SvelteSet(),
    categories: new SvelteSet(),
    epochs: new SvelteSet(),
    tags: new SvelteSet(),
    statuses: defaultStatuses()
  });
  #isLoading = $state(false);

  /** The items to show: all but the deleted ones, which `rawItems` still has */
  visibleItems = $derived.by(() => this.rawItems.filter((item) => !isDeletedItem(item)));

  availableTags = $derived.by(() => {
    const dynamic = new SvelteSet<string>();
    // Note: CollectionItemView doesn't have tags field in bindings
    // This will need to be updated when the backend adds tag support
    const combined = new SvelteSet<string>([...Object.keys(FIXED_TAG_META), ...dynamic]);
    return sortAvailableTags([...combined]);
  });

  /** Unique Scale values present in the current collection, sorted alphabetically */
  availableScaleIds = $derived.by((): string[] => {
    const items = this.visibleItems;
    const seen = new SvelteSet<string>();
    for (const item of items) {
      if (item.railwayModel.scale) seen.add(item.railwayModel.scale);
    }
    return [...seen].sort();
  });

  /** Unique railway company names present in the current collection, sorted alphabetically */
  availableCompanies = $derived.by((): string[] => {
    const items = this.visibleItems;
    const seen = new SvelteSet<string>();
    for (const item of items) {
      for (const rs of item.rollingStocks) {
        if (rs.railwayCompanyName) seen.add(rs.railwayCompanyName);
      }
    }
    return [...seen].sort();
  });

  /** Unique Category values present in the current collection, sorted alphabetically */
  availableCategories = $derived.by((): string[] => {
    const items = this.visibleItems;
    const seen = new SvelteSet<string>();
    for (const item of items) {
      if (item.railwayModel.category) seen.add(item.railwayModel.category);
    }
    return [...seen].sort();
  });

  /** Unique Epoch values present in the current collection, sorted alphabetically */
  availableEpochs = $derived.by((): string[] => {
    const items = this.visibleItems;
    const seen = new SvelteSet<string>();
    for (const item of items) {
      if (item.railwayModel.epoch) seen.add(item.railwayModel.epoch);
    }
    return [...seen].sort();
  });

  /** Number of selected filter values, not counting the text search and the default status */
  get activeFilterCount(): number {
    const f = this.#filters;
    return (
      f.scales.size +
      f.companies.size +
      f.categories.size +
      f.epochs.size +
      // No status selected is a change from the default too
      (isDefaultStatuses(f.statuses) ? 0 : Math.max(f.statuses.size, 1))
    );
  }

  /** True when at least one filter dimension is active */
  get hasActiveFilters(): boolean {
    const f = this.#filters;
    return (
      f.query !== '' ||
      f.scales.size > 0 ||
      f.companies.size > 0 ||
      f.categories.size > 0 ||
      f.epochs.size > 0 ||
      f.tags.size > 0 ||
      !isDefaultStatuses(f.statuses)
    );
  }

  /**
   * Whether an item passes the filters. `ignore` leaves one filter out, to count what
   * each of its options would show.
   */
  #matches(item: CollectionItemView, ignore?: 'status' | 'categories'): boolean {
    const { query, scales, companies, categories, epochs, statuses } = this.#filters;

    if (
      ignore !== 'status' &&
      statuses.size > 0 &&
      ![...statuses].some((status) => hasStatus(item, status))
    ) {
      return false;
    }
    if (scales.size > 0 && !scales.has(item.railwayModel.scale)) return false;
    if (
      ignore !== 'categories' &&
      categories.size > 0 &&
      !categories.has(item.railwayModel.category)
    ) {
      return false;
    }
    if (epochs.size > 0 && !epochs.has(item.railwayModel.epoch)) return false;
    if (companies.size > 0) {
      const itemCompanies = item.rollingStocks
        .map((rs) => rs.railwayCompanyName)
        .filter((c): c is string => c !== null);
      if (!itemCompanies.some((c) => companies.has(c))) return false;
    }

    const q = query.trim().toLowerCase();
    if (q) {
      const manufacturer =
        typeof item.railwayModel.manufacturer === 'object'
          ? ((item.railwayModel.manufacturer as { name?: string }).name ?? '')
          : item.railwayModel.manufacturer;
      const haystack =
        `${manufacturer} ${item.railwayModel.productCode} ${item.railwayModel.description}`.toLowerCase();
      if (!haystack.includes(q)) return false;
    }
    return true;
  }

  filteredItems = $derived.by(() => this.visibleItems.filter((item) => this.#matches(item)));

  /** Models each status would show, given the other filters */
  statusCounts = $derived.by((): Record<StatusFilter, number> => {
    const items = this.visibleItems.filter((item) => this.#matches(item, 'status'));
    const count = (status: StatusFilter) => items.filter((item) => hasStatus(item, status)).length;
    return {
      active: count('active'),
      preordered: count('preordered'),
      sold: count('sold')
    };
  });

  /** Models in each category, given the other filters */
  categoryCounts = $derived.by((): Record<string, number> => {
    const counts: Record<string, number> = {};
    for (const item of this.visibleItems) {
      if (!this.#matches(item, 'categories')) continue;
      const { category } = item.railwayModel;
      counts[category] = (counts[category] ?? 0) + 1;
    }
    return counts;
  });

  totalCount = $derived(this.#collection?.items.length ?? 0);

  get summary() {
    return this.#collection?.summary;
  }

  get collection() {
    return this.#collection;
  }

  get rawItems() {
    return this.#collection?.items ?? [];
  }

  get items() {
    return this.#collection?.items ?? [];
  }

  get loading() {
    return this.#isLoading;
  }

  getItemById(id: string) {
    return this.#collection?.items.find((item) => item.id === id);
  }

  get filters() {
    return this.#filters;
  }

  get isLoading() {
    return this.#isLoading;
  }

  fetchCollection = async (_query?: string) => {
    // Cache hit — avoid redundant IPC on back-navigation
    if (this.#collection !== null && this.#language === getLocale()) return;
    await this.forceRefresh();
  };

  /** Makes the next fetch load the collection again */
  invalidate = () => {
    this.#language = null;
  };

  forceRefresh = async () => {
    this.#isLoading = true;
    const lang = getLocale();

    try {
      const result = await safeInvoke<CollectionView>('get_collection', { lang });

      if (!result.ok) {
        console.error('Failed to fetch collection:', result.error);
        toastError(randomId(), getErrorMessage(result.error));
        return;
      }

      this.#collection = result.data;
      this.#language = lang;
    } finally {
      this.#isLoading = false;
    }
  };

  setQuery = (query: string) => {
    this.#filters.query = query;
  };

  toggleTag = (tag: string) => {
    const next = new SvelteSet(this.#filters.tags);
    if (next.has(tag)) next.delete(tag);
    else next.add(tag);
    this.#filters.tags = next;
  };

  setScale = (scale: string | null) => {
    // Legacy single-select: sync to multi-select `scales` set
    if (scale === null) {
      this.#filters.scales = new SvelteSet();
    } else {
      this.#filters.scales = new SvelteSet([scale]);
    }
    this.#filters.scale = scale;
  };

  toggleScale = (scale: string) => {
    const next = new SvelteSet(this.#filters.scales);
    if (next.has(scale)) next.delete(scale);
    else next.add(scale);
    this.#filters.scales = next;
    // Keep legacy field in sync (null = all, first value otherwise)
    this.#filters.scale = next.size === 0 ? null : [...next][0];
  };

  toggleCompany = (company: string) => {
    const next = new SvelteSet(this.#filters.companies);
    if (next.has(company)) next.delete(company);
    else next.add(company);
    this.#filters.companies = next;
  };

  toggleCategory = (category: string) => {
    const next = new SvelteSet(this.#filters.categories);
    if (next.has(category)) next.delete(category);
    else next.add(category);
    this.#filters.categories = next;
  };

  toggleEpoch = (epoch: string) => {
    const next = new SvelteSet(this.#filters.epochs);
    if (next.has(epoch)) next.delete(epoch);
    else next.add(epoch);
    this.#filters.epochs = next;
  };

  clearFilters = () => {
    this.#filters = {
      query: '',
      scale: null,
      scales: new SvelteSet(),
      companies: new SvelteSet(),
      categories: new SvelteSet(),
      epochs: new SvelteSet(),
      tags: new SvelteSet(),
      statuses: defaultStatuses()
    };
  };

  toggleStatus = (status: StatusFilter) => {
    const next = new SvelteSet(this.#filters.statuses);
    if (next.has(status)) next.delete(status);
    else next.add(status);
    this.#filters.statuses = next;
  };

  /**
   * Add a railway model to the collection.
   * @param args - The railway model data and purchase information
   * @returns true if successful, false otherwise
   */
  addRailwayModel = async (args: AddRailwayModelToCollectionArgs): Promise<boolean> => {
    const result = await safeInvoke<AddRailwayModelResult>('add_railway_model_to_collection', {
      args
    });

    if (result.ok) {
      if (result.data.modelAlreadyExisted) {
        toaster.info(existingModelMessage(args.railwayModel.productCode, result.data), {
          duration: 8000
        });
      } else {
        toaster.success(m.add_model_success(), { duration: 3000 });
      }
      await this.forceRefresh();
      return true;
    }

    toastError(randomId(), getErrorMessage(result.error));
    return false;
  };

  /**
   * Mark a preorder item as received.
   * @returns true if successful, false otherwise
   */
  receivePreorder = async (args: ReceivePreorderArgs): Promise<boolean> => {
    const result = await safeInvoke('receive_preorder', { args });

    if (result.ok) {
      toaster.success(m.collection_item_receive_action(), { duration: 3000 });
      await this.forceRefresh();
      return true;
    }

    toastError(randomId(), getErrorMessage(result.error));
    return false;
  };

  // CRUD operations commented out - will be implemented when backend commands are available
  /*
  createItem = async (input: CreateCollectionItemInput) => {
    // TODO: Implement when add_collection_item command is available
  };

  updateItem = async (input: UpdateCollectionItemInput) => {
    // TODO: Implement when update_collection_item command is available
  };

  deleteItem = async (id: string) => {
    // TODO: Implement when delete_collection_item command is available
  };
  */
  // Placeholder CRUD methods (no-op) so UI can call them safely until backend is implemented
  createItem = async (input: unknown) => {
    console.warn('createItem not implemented yet', input);
    return null;
  };

  updateItem = async (input: unknown) => {
    console.warn('updateItem not implemented yet', input);
    return null;
  };

  /** Returns whether the model was deleted */
  deleteItem = async (id: string): Promise<boolean> => {
    try {
      // Find the item to get its category
      const item = this.#collection?.items.find((i) => i.id === id);
      if (!item) {
        toaster.error(m.collection_delete_not_found());
        return false;
      }

      // Use today's date as removed date
      const removedDate = todayIsoDate();

      const result = await safeInvoke('remove_collection_item', {
        args: {
          collectionItemId: id,
          category: item.railwayModel.category,
          removedDate
        }
      });

      if (!result.ok) {
        const message = getErrorMessage(result.error);
        toaster.error(m.collection_delete_error_reason({ message }));
        return false;
      }

      // Refresh collection after successful deletion
      await this.forceRefresh();
      toaster.success(m.collection_delete_success());
      return true;
    } catch (error) {
      console.error('Error removing collection item:', error);
      toaster.error(m.collection_delete_error());
      return false;
    }
  };
}

/** Singleton instance — import this directly instead of using setContext/getContext. */
export const collectionState = new CollectionState();

const COLLECTION_CONTEXT_KEY = Symbol('collection-context');

export function createCollectionState() {
  return new CollectionState();
}

export function setCollectionContext(state: CollectionState) {
  setContext(COLLECTION_CONTEXT_KEY, state);
}

export function getCollectionContext(): CollectionState {
  const state = getContext<CollectionState>(COLLECTION_CONTEXT_KEY);
  if (!state) {
    throw new Error(
      'CollectionContext not provided. Ensure component is within a CollectionContext provider.'
    );
  }
  return state;
}

export { tagIcon };
