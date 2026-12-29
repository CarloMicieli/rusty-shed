import type {
  LogMaintenanceArgs,
  MaintenanceCardId,
  MaintenanceCardView,
  SpareProductView
} from '#lib/bindings.ts';
import type { SelectOption } from '#lib/types/select-option.ts';
import { getErrorMessage, type SafeResult } from '#lib/shared/domain/index.ts';
import { logged } from '#lib/shared/services/index.ts';
import * as service from '../services/MaintenanceService';
import { serviceableVehicles } from '../utils/maintenance-entries';

/** The vehicles that can get a maintenance card */
export class ServiceableVehicles {
  #vehicles = $state.raw<SelectOption[]>([]);
  #isLoading = $state(false);
  #error = $state<string | null>(null);
  #request = 0;

  get vehicles(): SelectOption[] {
    return this.#vehicles;
  }

  get isLoading(): boolean {
    return this.#isLoading;
  }

  get error(): string | null {
    return this.#error;
  }

  async load(): Promise<void> {
    const request = ++this.#request;
    this.#isLoading = true;
    this.#error = null;
    const result = await logged(
      '[Maintenance] Failed to load the vehicles',
      service.getCollectionItems()
    );
    if (request !== this.#request) return;
    this.#isLoading = false;
    if (result.ok) {
      this.#vehicles = serviceableVehicles(result.data);
    } else {
      this.#error = getErrorMessage(result.error);
    }
  }
}

/** What the form of a service offers, and how it is saved */
export class LogMaintenanceForm {
  #vehicles = $state.raw<SelectOption[]>([]);
  #cards = $state.raw<MaintenanceCardView[]>([]);
  #spareProducts = $state.raw<SpareProductView[]>([]);
  #isLoading = $state(false);
  #isLoaded = $state(false);
  #hasFailed = $state(false);
  #sparePartsFailed = $state(false);
  #vehiclesRequest = 0;
  #sparePartsRequest = 0;

  get vehicles(): SelectOption[] {
    return this.#vehicles;
  }

  get cards(): MaintenanceCardView[] {
    return this.#cards;
  }

  get spareProducts(): SpareProductView[] {
    return this.#spareProducts;
  }

  get isLoading(): boolean {
    return this.#isLoading;
  }

  /** Whether the vehicles are loaded, so that an empty list means that there are none */
  get isLoaded(): boolean {
    return this.#isLoaded;
  }

  /** Without the cards, a vehicle that has one would look as if it had none */
  get hasFailed(): boolean {
    return this.#hasFailed;
  }

  /** The service can still be logged without the spare parts */
  get sparePartsFailed(): boolean {
    return this.#sparePartsFailed;
  }

  /** `vehicleId` is offered although it may be sold or deleted */
  async loadVehicles(vehicleId: string | null): Promise<void> {
    const request = ++this.#vehiclesRequest;
    this.#isLoading = true;
    this.#isLoaded = false;
    this.#hasFailed = false;
    const result = await logged(
      '[Maintenance] Failed to load the vehicles and their cards',
      service.getServiceFormData()
    );
    if (request !== this.#vehiclesRequest) return;
    this.#isLoading = false;
    this.#isLoaded = result.ok;
    this.#hasFailed = !result.ok;
    if (!result.ok) return;
    this.#vehicles = serviceableVehicles(result.data.items, vehicleId);
    this.#cards = result.data.cards;
  }

  async loadSpareProducts(): Promise<void> {
    const request = ++this.#sparePartsRequest;
    this.#sparePartsFailed = false;
    const result = await logged(
      '[Maintenance] Failed to load the spare parts',
      service.getSpareProducts()
    );
    if (request !== this.#sparePartsRequest) return;
    this.#sparePartsFailed = !result.ok;
    if (result.ok) this.#spareProducts = result.data;
  }

  save(args: LogMaintenanceArgs): Promise<SafeResult<MaintenanceCardId>> {
    return logged('[Maintenance] Failed to save a service', service.logMaintenance(args));
  }
}
