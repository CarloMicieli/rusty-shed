import { getLocale } from '#lib/paraglide/runtime.js';
import { createContext } from 'svelte';
import scales from '#lib/data/constants/scales.json';
import { FIXED_TAG_META, sortAvailableTags, tagIcon } from '#lib/config/tags.ts';
import { SvelteSet } from 'svelte/reactivity';
import type {
  AddRailwayModelResult,
  AddRailwayModelToCollectionArgs,
  CollectionItemId,
  CollectionItemUpdateArgs,
  CollectionItemView,
  CollectionView,
  ReceivePreorderArgs,
  SellCollectionItemArgs
} from '#lib/bindings.ts';
import type { NormalizedError, SafeResult } from '#lib/shared/domain/index.ts';
import { logged } from '#lib/shared/services/index.ts';
import { todayIsoDate } from '#lib/utils/local-date.ts';
import { isDeletedItem, isOwnedItem, isSoldItem } from '#lib/utils/collection-item.ts';
import { toggledSort } from '#lib/utils/sorting.ts';
import * as service from './services/CollectionService';
import {
  sortCollection,
  type CollectionSort,
  type CollectionSortKey
} from './utils/collection-sort';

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

/**
 * The collection with its filters.
 *
 * A change loads it again once it is saved, and returns its result for the component to show.
 */
export class CollectionState {
  #collection = $state<CollectionView | null>(null);
  /** The language of the liveries and series in the collection; null when it is out of date */
  #language: string | null = null;
  /** The language being loaded; null when nothing is, or when it will be out of date */
  #loadingLanguage: string | null = null;
  #latestLoad: Promise<void> = Promise.resolve();
  #request = 0;
  #error = $state.raw<NormalizedError | null>(null);
  #filters = $state<Omit<FilterState, 'statuses'>>({
    query: '',
    scale: null,
    scales: new SvelteSet(),
    companies: new SvelteSet(),
    categories: new SvelteSet(),
    epochs: new SvelteSet(),
    tags: new SvelteSet()
  });
  /** Null until the user chooses, and again after the filters are cleared */
  #chosenStatuses = $state<SvelteSet<StatusFilter> | null>(null);
  #isLoading = $state(false);
  /** Null for the order in which the items were recorded. Kept while the app is open. */
  #sort = $state.raw<CollectionSort | null>(null);

  /** The items to show: all but the deleted ones, which `rawItems` still has */
  visibleItems = $derived.by(() => this.rawItems.filter((item) => !isDeletedItem(item)));

  /** The owned models, or everything when there are none: the filter would hide the whole collection */
  #defaultStatuses = $derived.by(() => {
    const hidesEverything = this.visibleItems.length > 0 && !this.visibleItems.some(isOwnedItem);
    return new SvelteSet<StatusFilter>(hidesEverything ? [] : ['active']);
  });

  #statuses = $derived(this.#chosenStatuses ?? this.#defaultStatuses);

  #hasDefaultStatuses = $derived(
    this.#statuses.size === this.#defaultStatuses.size &&
      [...this.#statuses].every((status) => this.#defaultStatuses.has(status))
  );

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

  /**
   * Number of selected filter values. The text search, the categories and the default status don't
   * count: the first two are always in view, and the last one is not a choice of the user.
   */
  get activeFilterCount(): number {
    const f = this.#filters;
    return (
      f.scales.size +
      f.companies.size +
      f.epochs.size +
      // No status selected is a change from the default too
      (this.#hasDefaultStatuses ? 0 : Math.max(this.#statuses.size, 1))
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
      !this.#hasDefaultStatuses
    );
  }

  /**
   * Whether an item passes the filters. `ignore` leaves one filter out, to count what
   * each of its options would show.
   */
  #matches(item: CollectionItemView, ignore?: 'status' | 'categories'): boolean {
    const { query, scales, companies, categories, epochs } = this.#filters;
    const statuses = this.#statuses;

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
      const haystack = [
        `${manufacturer} ${item.railwayModel.productCode} ${item.railwayModel.description}`,
        ...item.rollingStocks.map((rs) => rs.roadNumber ?? '')
      ];
      if (!haystack.some((text) => text.toLowerCase().includes(q))) return false;
    }
    return true;
  }

  /** The items that pass the filters, in the chosen order */
  filteredItems = $derived.by(() =>
    sortCollection(
      this.visibleItems.filter((item) => this.#matches(item)),
      this.#sort
    )
  );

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

  get filters(): FilterState {
    return { ...this.#filters, statuses: this.#statuses };
  }

  get sort(): CollectionSort | null {
    return this.#sort;
  }

  /** Why the collection could not be read the last time */
  get error(): NormalizedError | null {
    return this.#error;
  }

  get isLoading() {
    return this.#isLoading;
  }

  /** Reads the collection, unless it is already here or on its way */
  fetchCollection = async (): Promise<void> => {
    if (this.#loadingLanguage === getLocale()) return this.#latestLoad;
    // Cache hit — avoid redundant IPC on back-navigation
    if (this.#collection !== null && this.#language === getLocale()) return;
    await this.forceRefresh();
  };

  /** Makes the next fetch load the collection again */
  invalidate = () => {
    this.#language = null;
    this.#loadingLanguage = null;
  };

  forceRefresh = (): Promise<void> => {
    this.#latestLoad = this.#load(++this.#request);
    return this.#latestLoad;
  };

  async #load(request: number): Promise<void> {
    this.#isLoading = true;
    this.#error = null;
    this.#loadingLanguage = getLocale();
    const result = await logged('[Collection] Failed to load', service.getCollection());
    // Whoever waits for this load reads the collection next: it has to be the newest one
    if (request !== this.#request) return this.#latestLoad;

    this.#isLoading = false;
    const language = this.#loadingLanguage;
    this.#loadingLanguage = null;
    if (!result.ok) {
      this.#error = result.error;
      return;
    }
    this.#collection = result.data;
    this.#language = language;
  }

  /** Sorts by the column, or reverses it when it already is the one in use */
  toggleSort = (key: CollectionSortKey) => {
    this.#sort = toggledSort(this.#sort, key);
  };

  /** Sorts from the start of the order, which for the dates is the newest. Null removes the sort. */
  sortBy = (key: CollectionSortKey | null) => {
    this.#sort = key && { key, descending: key === 'addedDate' };
  };

  reverseSort = () => {
    if (this.#sort) this.#sort = { ...this.#sort, descending: !this.#sort.descending };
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
      tags: new SvelteSet()
    };
    this.#chosenStatuses = null;
  };

  toggleStatus = (status: StatusFilter) => {
    const next = new SvelteSet(this.#statuses);
    if (next.has(status)) next.delete(status);
    else next.add(status);
    this.#chosenStatuses = next;
  };

  /** The status filter opens up to the new model, if it would hide it */
  addRailwayModel = async (
    args: AddRailwayModelToCollectionArgs
  ): Promise<SafeResult<AddRailwayModelResult>> => {
    const result = await this.#thenLoad(service.addRailwayModel(args));
    const status = args.purchaseType === 'PREORDER' ? 'preordered' : 'active';
    if (result.ok && this.#statuses.size > 0 && !this.#statuses.has(status)) {
      this.toggleStatus(status);
    }
    return result;
  };

  /** Marks a preordered model as received */
  receivePreorder = (args: ReceivePreorderArgs): Promise<SafeResult<null>> =>
    this.#thenLoad(service.receivePreorder(args));

  updateItem = (id: string, update: CollectionItemUpdateArgs): Promise<SafeResult<null>> =>
    this.#thenLoad(service.updateItem({ collectionItemId: id, update }));

  sellItem = (args: SellCollectionItemArgs): Promise<SafeResult<null>> =>
    this.#thenLoad(service.sellItem(args));

  /** Deletes a model, as of today */
  deleteItem = (id: string): Promise<SafeResult<CollectionItemId>> =>
    this.#thenLoad(service.removeItem({ collectionItemId: id, removedDate: todayIsoDate() }));

  async #thenLoad<T>(change: Promise<SafeResult<T>>): Promise<SafeResult<T>> {
    const result = await logged('[Collection] Failed to save a change', change);
    if (result.ok) await this.forceRefresh();
    return result;
  }
}

export function createCollectionState() {
  return new CollectionState();
}

export const [getCollectionContext, setCollectionContext] = createContext<CollectionState>();

export { tagIcon };
