import type {
  Decoder,
  DigitalRollingStockView,
  DigitalSummary,
  InstallableRollingStockView,
  Manufacturer
} from '$lib/bindings';
import { getLocale } from '$lib/paraglide/runtime.js';
import { getErrorMessage, safeInvoke } from '$lib/services';
import {
  groupVehicles,
  matchesQuery,
  toDigitalVehicles,
  type DigitalVehicle
} from './utils/digital-vehicles';

interface RosterData {
  summary: DigitalSummary;
  vehicles: DigitalVehicle[];
}

/** The decoder and address to give to a vehicle */
export interface DecoderSettings {
  decoderId: string;
  address: number;
}

export class DigitalRosterState {
  #data = $state.raw<RosterData | null>(null);
  #error = $state<string | null>(null);
  query = $state('');

  vehicles = $derived(this.#data?.vehicles ?? []);
  /** Vehicles that can get a decoder, whatever is known about their DCC support */
  candidates = $derived(this.vehicles.filter((vehicle) => vehicle.address === null));
  groups = $derived(
    groupVehicles(this.vehicles.filter((vehicle) => matchesQuery(vehicle, this.query)))
  );
  isEmpty = $derived(this.vehicles.every((vehicle) => vehicle.group === null));

  get summary() {
    return this.#data?.summary ?? null;
  }

  /** False until the first successful load */
  get hasLoaded() {
    return this.#data !== null;
  }

  get error() {
    return this.#error;
  }

  async load(): Promise<void> {
    this.#error = null;
    const lang = getLocale();
    try {
      const [summary, roster, installable] = await Promise.all([
        invoke<DigitalSummary>('get_digital_summary'),
        invoke<DigitalRollingStockView[]>('get_digital_rolling_stocks', { lang }),
        invoke<InstallableRollingStockView[]>('get_installable_rolling_stocks', { lang })
      ]);
      this.#data = { summary, vehicles: toDigitalVehicles(roster, installable) };
    } catch (err) {
      this.#error = err instanceof Error ? err.message : String(err);
    }
  }

  /** The decoders that drive a vehicle, with their manufacturers' names */
  async loadDecoders(): Promise<(Decoder & { manufacturer: string })[]> {
    const [decoders, manufacturers] = await Promise.all([
      invoke<Decoder[]>('get_decoders'),
      invoke<Manufacturer[]>('get_manufacturers')
    ]);
    return decoders
      .filter((decoder) => decoder.decoderType !== 'FUNCTION')
      .map((decoder) => ({
        ...decoder,
        manufacturer:
          manufacturers.find(({ id }) => id === decoder.manufacturerId)?.name ??
          decoder.manufacturerId
      }));
  }

  /** Saves what changed and reloads. Rejects with a readable message when it fails. */
  async save(vehicle: DigitalVehicle, { decoderId, address }: DecoderSettings): Promise<void> {
    if (vehicle.address === null) {
      await invoke('new_digital_rolling_stock', {
        args: { ownedRollingStockId: vehicle.id, dccAddress: address, decoderId }
      });
    } else {
      // The address goes first: it is the one that can be refused
      if (address !== vehicle.address) {
        await invoke('change_dcc_address', {
          args: { id: vehicle.id, newDccAddress: address }
        });
      }
      if (decoderId !== vehicle.decoderId) {
        await invoke('change_decoder', { args: { id: vehicle.id, decoderId } });
      }
    }
    await this.load();
  }

  async removeDecoder(vehicle: DigitalVehicle): Promise<void> {
    await invoke('remove_decoder', { args: { id: vehicle.id } });
    await this.load();
  }
}

async function invoke<T>(command: string, args?: Record<string, unknown>): Promise<T> {
  const result = await safeInvoke<T>(command, args);
  if (!result.ok) throw new Error(getErrorMessage(result.error));
  return result.data;
}
