import { createContext } from 'svelte';
import type { DepotView } from '#lib/bindings.ts';
import type { NormalizedError } from '#lib/shared/domain/index.ts';
import { logged } from '#lib/shared/services/index.ts';
import { toggledSort } from '#lib/utils/sorting.ts';
import { getDepot } from './services/DepotService';
import {
  groupVehicles,
  matchesQuery,
  sortVehicles,
  toDepotVehicle,
  type DepotSort,
  type DepotSortKey,
  type DepotVehicle
} from './utils/depot-vehicles';
import { CategoryFilter } from '#lib/state/category-filter.svelte.ts';
import { FacetFilters } from '#lib/state/facet-filters.svelte.ts';
import { VEHICLE_FACETS } from '#lib/utils/vehicle-facets.ts';
import { VEHICLE_KINDS, vehicleKindLabel, type VehicleKind } from '#lib/utils/vehicle-kinds.ts';

export class DepotState {
  #depot = $state.raw<DepotView | null>(null);
  #error = $state.raw<NormalizedError | null>(null);
  #isLoading = $state(false);
  #request = 0;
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

  /** By kind of vehicle */
  readonly categories = new CategoryFilter<DepotVehicle, VehicleKind>(
    () => this.#vehicles,
    () => this.#matching,
    { values: VEHICLE_KINDS, valueOf: (vehicle) => vehicle.group, label: vehicleKindLabel }
  );

  readonly groups = $derived(
    groupVehicles(
      sortVehicles(
        this.#matching.filter((vehicle) => this.categories.matches(vehicle)),
        this.#sort
      )
    )
  );

  readonly resultCount = $derived(
    this.groups.reduce((count, group) => count + group.vehicles.length, 0)
  );

  /** Whether there is something to clear, the search included */
  get hasActiveFilters(): boolean {
    return this.query !== '' || this.filters.isActive || this.categories.isActive;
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

  clearFilters() {
    this.query = '';
    this.categories.clear();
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
