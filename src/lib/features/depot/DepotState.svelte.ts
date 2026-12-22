import { getLocale } from '$lib/paraglide/runtime.js';
import { setContext, getContext } from 'svelte';
import { safeInvoke, getErrorMessage } from '$lib/services';
import type { DepotView } from '$lib/bindings';
import {
  DEPOT_GROUPS,
  groupVehicles,
  matchesQuery,
  sortVehicles,
  toDepotVehicle,
  type DepotGroupId,
  type DepotSort,
  type DepotSortKey
} from './utils/depot-vehicles';

export class DepotState {
  #depot = $state.raw<DepotView | null>(null);
  #isLoading = $state(false);
  #error = $state<string | null>(null);
  #query = $state('');
  #selectedGroups = $state.raw<DepotGroupId[]>([]);
  #sort = $state.raw<DepotSort>({ key: 'title', descending: false });

  #vehicles = $derived((this.#depot?.rollingStocks ?? []).map(toDepotVehicle));
  #matching = $derived(this.#vehicles.filter((vehicle) => matchesQuery(vehicle, this.#query)));

  /** The kinds of vehicle in the depot, with how many of each match the search */
  groupOptions = $derived(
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

  groups = $derived(
    groupVehicles(
      sortVehicles(
        this.#matching.filter(
          (vehicle) => this.#activeGroups.length === 0 || this.#activeGroups.includes(vehicle.group)
        ),
        this.#sort
      )
    )
  );

  resultCount = $derived(this.groups.reduce((count, group) => count + group.vehicles.length, 0));

  get isLoading() {
    return this.#isLoading;
  }

  /** False until the first successful load, when an empty list doesn't mean an empty depot */
  get hasLoaded() {
    return this.#depot !== null;
  }

  get isEmpty() {
    return this.#vehicles.length === 0;
  }

  get error() {
    return this.#error;
  }

  get query() {
    return this.#query;
  }

  get sort() {
    return this.#sort;
  }

  async load() {
    this.#isLoading = true;
    this.#error = null;

    try {
      const result = await safeInvoke<DepotView>('get_depot', { lang: getLocale() });
      if (result.ok) {
        this.#depot = result.data;
      } else {
        this.#error = getErrorMessage(result.error);
      }
    } catch (err) {
      this.#error = err instanceof Error ? err.message : String(err);
    } finally {
      this.#isLoading = false;
    }
  }

  setQuery(query: string) {
    this.#query = query;
  }

  toggleGroup(id: DepotGroupId) {
    this.#selectedGroups = this.#selectedGroups.includes(id)
      ? this.#selectedGroups.filter((selected) => selected !== id)
      : [...this.#selectedGroups, id];
  }

  clearFilters() {
    this.#query = '';
    this.#selectedGroups = [];
  }

  /** Sorts by the column, or reverses it when it already is the one in use */
  toggleSort(key: DepotSortKey) {
    this.#sort = { key, descending: this.#sort.key === key && !this.#sort.descending };
  }
}

const DEPOT_CONTEXT_KEY = Symbol('depot-context');

export function createDepotState() {
  return new DepotState();
}

export function setDepotContext(state: DepotState) {
  setContext(DEPOT_CONTEXT_KEY, state);
}

export function getDepotContext(): DepotState {
  const state = getContext<DepotState>(DEPOT_CONTEXT_KEY);
  if (!state) {
    throw new Error(
      'DepotContext not provided. Ensure component is within a DepotContext provider.'
    );
  }
  return state;
}
