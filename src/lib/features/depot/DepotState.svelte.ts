import { createContext } from 'svelte';
import type { DepotView } from '#lib/bindings.ts';
import type { NormalizedError } from '#lib/shared/domain/index.ts';
import { logged } from '#lib/shared/services/index.ts';
import { toggledSort } from '#lib/utils/sorting.ts';
import { getDepot } from './services/DepotService';
import {
  DEPOT_GROUPS,
  groupVehicles,
  matchesQuery,
  sortVehicles,
  toDepotVehicle,
  type DepotGroupId,
  type DepotSort,
  type DepotSortKey,
  type DepotVehicle
} from './utils/depot-vehicles';
import { FacetFilters } from '#lib/state/facet-filters.svelte.ts';
import { VEHICLE_FACETS } from '#lib/utils/vehicle-facets.ts';

export class DepotState {
  #depot = $state.raw<DepotView | null>(null);
  #error = $state.raw<NormalizedError | null>(null);
  #isLoading = $state(false);
  #request = 0;
  #selectedGroups = $state.raw<DepotGroupId[]>([]);
  #sort = $state.raw<DepotSort>({ key: 'title', descending: false });

  query = $state('');

  #vehicles = $derived((this.#depot?.rollingStocks ?? []).map(toDepotVehicle));
  /** By prototype, scale, company and epoch */
  readonly filters = new FacetFilters<DepotVehicle>(() => this.#vehicles, VEHICLE_FACETS);
  #matching = $derived(
    this.#vehicles.filter(
      (vehicle) => matchesQuery(vehicle, this.query) && this.filters.matches(vehicle)
    )
  );

  /** The kinds of vehicle in the depot, with how many of each match the search and the filters */
  readonly groupOptions = $derived(
    DEPOT_GROUPS.filter((id) => this.#vehicles.some((vehicle) => vehicle.group === id)).map(
      (id) => ({
        id,
        count: this.#matching.filter((vehicle) => vehicle.group === id).length,
        selected: this.#selectedGroups.includes(id)
      })
    )
  );

  // A kind that is no longer in the depot can't be deselected, so it doesn't count
  #activeGroups = $derived(
    this.groupOptions.filter((option) => option.selected).map((option) => option.id)
  );

  readonly groups = $derived(
    groupVehicles(
      sortVehicles(
        this.#matching.filter(
          (vehicle) => this.#activeGroups.length === 0 || this.#activeGroups.includes(vehicle.group)
        ),
        this.#sort
      )
    )
  );

  readonly resultCount = $derived(
    this.groups.reduce((count, group) => count + group.vehicles.length, 0)
  );

  /** Whether there is something to clear, the search included */
  get hasActiveFilters(): boolean {
    return this.query !== '' || this.filters.isActive || this.#activeGroups.length > 0;
  }

  /** Every vehicle, whatever the filters are */
  get vehicles(): DepotVehicle[] {
    return this.#vehicles;
  }

  get isLoading(): boolean {
    return this.#isLoading;
  }

  /** False until the first successful load, when an empty list doesn't mean an empty depot */
  get hasLoaded(): boolean {
    return this.#depot !== null;
  }

  get isEmpty(): boolean {
    return this.#vehicles.length === 0;
  }

  get error(): NormalizedError | null {
    return this.#error;
  }

  get sort(): DepotSort {
    return this.#sort;
  }

  async load(): Promise<void> {
    const request = ++this.#request;
    this.#isLoading = true;
    const result = await logged('[Depot] Failed to load', getDepot());
    // A newer load has started in the meantime, and its answer is the one to show
    if (request !== this.#request) return;

    this.#isLoading = false;
    this.#error = result.ok ? null : result.error;
    if (result.ok) this.#depot = result.data;
  }

  toggleGroup(id: DepotGroupId) {
    this.#selectedGroups = this.#selectedGroups.includes(id)
      ? this.#selectedGroups.filter((selected) => selected !== id)
      : [...this.#selectedGroups, id];
  }

  clearFilters() {
    this.query = '';
    this.#selectedGroups = [];
    this.filters.clear();
  }

  /** Sorts by the column, or reverses it when it already is the one in use */
  toggleSort(key: DepotSortKey) {
    this.#sort = toggledSort(this.#sort, key);
  }
}

export function createDepotState() {
  return new DepotState();
}

export const [getDepotContext, setDepotContext] = createContext<DepotState>();
