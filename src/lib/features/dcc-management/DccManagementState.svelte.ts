import type {
  DecoderPurchaseArgs,
  DecoderPurchaseView,
  DecoderStockView,
  DigitalSummary,
  SellerView
} from '#lib/bindings.ts';
import type { NormalizedError, SafeResult } from '#lib/shared/domain/index.ts';
import { logged } from '#lib/shared/services/index.ts';
import { CategoryFilter } from '#lib/state/category-filter.svelte.ts';
import { FacetFilters } from '#lib/state/facet-filters.svelte.ts';
import { toggledSort } from '#lib/utils/sorting.ts';
import { VEHICLE_FACETS } from '#lib/utils/vehicle-facets.ts';
import { VEHICLE_KINDS, vehicleKindLabel, type VehicleKind } from '#lib/utils/vehicle-kinds.ts';
import * as service from './services/DccService';
import {
  groupVehicles,
  matchesQuery,
  toDigitalVehicles,
  type DigitalGroup,
  type DigitalSort,
  type DigitalSortKey,
  type DigitalVehicle
} from './utils/digital-vehicles';

/** The decoder and address to give to a vehicle */
export interface DecoderSettings {
  /** Null for an unknown one that came with the vehicle */
  decoderId: string | null;
  /** Null to clear the address of a vehicle that has one */
  address: number | null;
}

/**
 * The digital vehicles, and the decoders that were bought.
 *
 * A change loads them again once it is saved, and returns its result for the component to show.
 */
export class DccManagementState {
  #roster = $state.raw<service.Roster | null>(null);
  #error = $state.raw<NormalizedError | null>(null);
  #isLoading = $state(false);
  #latestLoad: Promise<void> = Promise.resolve();
  #request = 0;

  query = $state('');
  #sort = $state.raw<DigitalSort>({ key: 'address', descending: false });

  readonly vehicles: DigitalVehicle[] = $derived(
    this.#roster ? toDigitalVehicles(this.#roster.digital, this.#roster.installable) : []
  );
  /** Vehicles without a decoder on record, whatever is known about their DCC support */
  readonly candidates: DigitalVehicle[] = $derived(
    this.vehicles.filter((vehicle) => vehicle.address === null && vehicle.decoderId === null)
  );
  #listed = $derived(this.vehicles.filter((vehicle) => vehicle.group !== null));
  /** By prototype, scale, company and epoch */
  readonly filters = new FacetFilters<DigitalVehicle>(() => this.#listed, VEHICLE_FACETS);
  #matching = $derived(
    this.#listed.filter(
      (vehicle) => matchesQuery(vehicle, this.query) && this.filters.matches(vehicle)
    )
  );
  /** By kind of vehicle */
  readonly categories = new CategoryFilter<DigitalVehicle, VehicleKind>(
    () => this.#listed,
    () => this.#matching,
    { values: VEHICLE_KINDS, valueOf: (vehicle) => vehicle.kind, label: vehicleKindLabel }
  );
  readonly groups: DigitalGroup[] = $derived(
    groupVehicles(
      this.#matching.filter((vehicle) => this.categories.matches(vehicle)),
      this.#sort
    )
  );
  readonly resultCount: number = $derived(
    this.groups.reduce((count, group) => count + group.vehicles.length, 0)
  );
  readonly isEmpty: boolean = $derived(this.vehicles.every((vehicle) => vehicle.group === null));

  /** The stock of the decoders that were bought */
  readonly inventory: DecoderStockView[] = $derived(this.#roster?.inventory ?? []);
  readonly purchases: DecoderPurchaseView[] = $derived(this.#roster?.purchases ?? []);

  get sort(): DigitalSort {
    return this.#sort;
  }

  /** Sorts by the column, or reverses it when it already is the one in use */
  toggleSort(key: DigitalSortKey): void {
    this.#sort = toggledSort(this.#sort, key);
  }

  /** Whether there is something to clear, the search included */
  get hasActiveFilters(): boolean {
    return this.query !== '' || this.filters.isActive || this.categories.isActive;
  }

  clearFilters(): void {
    this.query = '';
    this.filters.clear();
    this.categories.clear();
  }

  get summary(): DigitalSummary | null {
    return this.#roster?.summary ?? null;
  }

  /** False until the first successful load */
  get hasLoaded(): boolean {
    return this.#roster !== null;
  }

  get isLoading(): boolean {
    return this.#isLoading;
  }

  get error(): NormalizedError | null {
    return this.#error;
  }

  /** Resolves once the newest load has ended, as callers read the vehicles afterwards */
  load(): Promise<void> {
    this.#latestLoad = this.#load(++this.#request);
    return this.#latestLoad;
  }

  async #load(request: number): Promise<void> {
    this.#isLoading = true;
    const result = await logged('[Dcc] Failed to load the roster', service.getRoster());
    if (request !== this.#request) return this.#latestLoad;

    this.#isLoading = false;
    this.#error = result.ok ? null : result.error;
    if (result.ok) this.#roster = result.data;
  }

  /** Units of a decoder that can still be installed */
  availableUnits(decoderId: string): number {
    return this.inventory.find(({ decoder }) => decoder.id === decoderId)?.available ?? 0;
  }

  /** Every known decoder, with the names of their manufacturers */
  loadDecoders(): Promise<SafeResult<service.NamedDecoder[]>> {
    return logged('[Dcc] Failed to load the decoders', service.getNamedDecoders());
  }

  loadSellers(): Promise<SafeResult<SellerView[]>> {
    return logged('[Dcc] Failed to load the sellers', service.getSellers());
  }

  /** Saves the decoder and the address, or none when one is refused */
  save(
    vehicle: DigitalVehicle,
    { decoderId, address }: DecoderSettings
  ): Promise<SafeResult<unknown>> {
    return vehicle.address === null && address !== null
      ? this.#thenLoad(
          'install the decoder',
          service.installDecoder(vehicle.id, decoderId, address)
        )
      : this.#thenLoad('change the decoder', service.updateDecoder(vehicle.id, decoderId, address));
  }

  /** The vehicle keeps its decoder, if any */
  clearAddress(vehicle: DigitalVehicle): Promise<SafeResult<null>> {
    return this.#thenLoad(
      'clear the address',
      service.updateDecoder(vehicle.id, vehicle.decoderId, null)
    );
  }

  removeDecoder(vehicle: DigitalVehicle): Promise<SafeResult<null>> {
    return this.#thenLoad('remove the decoder', service.removeDecoder(vehicle.id));
  }

  /** Records a purchase, or corrects the one with the id */
  savePurchase(id: string | null, args: DecoderPurchaseArgs): Promise<SafeResult<void>> {
    return this.#thenLoad('save the purchase', service.saveDecoderPurchase(id, args));
  }

  deletePurchase(id: string): Promise<SafeResult<null>> {
    return this.#thenLoad('delete the purchase', service.deleteDecoderPurchase(id));
  }

  async #thenLoad<T>(action: string, change: Promise<SafeResult<T>>): Promise<SafeResult<T>> {
    const result = await logged(`[Dcc] Failed to ${action}`, change);
    if (result.ok) await this.load();
    return result;
  }
}
