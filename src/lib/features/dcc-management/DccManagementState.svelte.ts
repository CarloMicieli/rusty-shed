import type {
  DecoderPurchaseArgs,
  DecoderPurchaseView,
  DecoderStockView,
  DigitalSummary,
  SellerView
} from '#lib/bindings.ts';
import type { NormalizedError, SafeResult } from '#lib/shared/domain/index.ts';
import { log } from '#lib/tauri-logger.ts';
import * as service from './services/DccService';
import {
  groupVehicles,
  matchesQuery,
  toDigitalVehicles,
  type DigitalGroup,
  type DigitalVehicle
} from './utils/digital-vehicles';

/** The decoder and address to give to a vehicle */
export interface DecoderSettings {
  decoderId: string;
  address: number;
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

  readonly vehicles: DigitalVehicle[] = $derived(
    this.#roster ? toDigitalVehicles(this.#roster.digital, this.#roster.installable) : []
  );
  /** Vehicles that can get a decoder, whatever is known about their DCC support */
  readonly candidates: DigitalVehicle[] = $derived(
    this.vehicles.filter((vehicle) => vehicle.address === null)
  );
  readonly groups: DigitalGroup[] = $derived(
    groupVehicles(this.vehicles.filter((vehicle) => matchesQuery(vehicle, this.query)))
  );
  readonly isEmpty: boolean = $derived(this.vehicles.every((vehicle) => vehicle.group === null));

  /** The stock of the decoders that were bought */
  readonly inventory: DecoderStockView[] = $derived(this.#roster?.inventory ?? []);
  readonly purchases: DecoderPurchaseView[] = $derived(this.#roster?.purchases ?? []);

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
    const result = await logged('load the roster', service.getRoster());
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
    return logged('load the decoders', service.getNamedDecoders());
  }

  loadSellers(): Promise<SafeResult<SellerView[]>> {
    return logged('load the sellers', service.getSellers());
  }

  /** Saves what changed */
  async save(
    vehicle: DigitalVehicle,
    { decoderId, address }: DecoderSettings
  ): Promise<SafeResult<void>> {
    if (vehicle.address === null) {
      return this.#thenLoad(
        'install the decoder',
        service.installDecoder(vehicle.id, decoderId, address)
      );
    }
    const result = await logged('change the decoder', this.#update(vehicle, decoderId, address));
    // Even when it failed: the decoder can still be refused after the address was saved
    await this.load();
    return result;
  }

  async #update(
    vehicle: DigitalVehicle,
    decoderId: string,
    address: number
  ): Promise<SafeResult<void>> {
    if (address !== vehicle.address) {
      const changed = await service.changeDccAddress(vehicle.id, address);
      if (!changed.ok) return changed;
    }
    if (decoderId !== vehicle.decoderId) {
      const changed = await service.changeDecoder(vehicle.id, decoderId);
      if (!changed.ok) return changed;
    }
    return { ok: true, data: undefined };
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
    const result = await logged(action, change);
    if (result.ok) await this.load();
    return result;
  }
}

async function logged<T>(action: string, request: Promise<SafeResult<T>>): Promise<SafeResult<T>> {
  const result = await request;
  if (!result.ok) {
    const { message, errorId } = result.error;
    log.error(`[Dcc] Failed to ${action}: ${message}`, errorId ?? '');
  }
  return result;
}
