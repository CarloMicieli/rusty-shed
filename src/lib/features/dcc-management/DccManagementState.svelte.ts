import type {
  Decoder,
  DecoderPurchaseArgs,
  DecoderPurchaseView,
  DecoderStockView,
  DigitalRollingStockView,
  DigitalSummary,
  InstallableRollingStockView,
  Manufacturer,
  SellerView
} from '#lib/bindings.ts';
import { getLocale } from '#lib/paraglide/runtime.js';
import { getErrorMessage, safeInvoke } from '#lib/services/index.ts';
import {
  groupVehicles,
  matchesQuery,
  toDigitalVehicles,
  type DigitalVehicle
} from './utils/digital-vehicles';

interface RosterData {
  summary: DigitalSummary;
  vehicles: DigitalVehicle[];
  inventory: DecoderStockView[];
  purchases: DecoderPurchaseView[];
}

/** The decoder and address to give to a vehicle */
export interface DecoderSettings {
  decoderId: string;
  address: number;
}

export class DccManagementState {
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

  /** The stock of the decoders that were bought */
  inventory = $derived(this.#data?.inventory ?? []);
  purchases = $derived(this.#data?.purchases ?? []);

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
      const [summary, roster, installable, inventory, purchases] = await Promise.all([
        invoke<DigitalSummary>('get_digital_summary'),
        invoke<DigitalRollingStockView[]>('get_digital_rolling_stocks', { lang }),
        invoke<InstallableRollingStockView[]>('get_installable_rolling_stocks', { lang }),
        invoke<DecoderStockView[]>('get_decoder_inventory'),
        invoke<DecoderPurchaseView[]>('get_decoder_purchases')
      ]);
      this.#data = {
        summary,
        vehicles: toDigitalVehicles(roster, installable),
        inventory,
        purchases
      };
    } catch (err) {
      this.#error = err instanceof Error ? err.message : String(err);
    }
  }

  /** Units of a decoder that can still be installed */
  availableUnits(decoderId: string): number {
    return this.inventory.find(({ decoder }) => decoder.id === decoderId)?.available ?? 0;
  }

  /** Every known decoder, with the names of their manufacturers */
  async loadDecoders(): Promise<(Decoder & { manufacturer: string })[]> {
    const [decoders, manufacturers] = await Promise.all([
      invoke<Decoder[]>('get_decoders'),
      invoke<Manufacturer[]>('get_manufacturers')
    ]);
    return decoders.map((decoder) => ({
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
      await this.load();
      return;
    }
    try {
      if (address !== vehicle.address) {
        await invoke('change_dcc_address', {
          args: { id: vehicle.id, newDccAddress: address }
        });
      }
      if (decoderId !== vehicle.decoderId) {
        await invoke('change_decoder', { args: { id: vehicle.id, decoderId } });
      }
    } finally {
      // The decoder can still be refused after the address was saved
      await this.load();
    }
  }

  async removeDecoder(vehicle: DigitalVehicle): Promise<void> {
    await invoke('remove_decoder', { args: { id: vehicle.id } });
    await this.load();
  }

  loadSellers(): Promise<SellerView[]> {
    return invoke<SellerView[]>('get_sellers');
  }

  /** Records a purchase, or corrects the one with the id */
  async savePurchase(id: string | null, args: DecoderPurchaseArgs): Promise<void> {
    if (id === null) await invoke('add_decoder_purchase', { args });
    else await invoke('update_decoder_purchase', { purchaseId: id, args });
    await this.load();
  }

  async deletePurchase(id: string): Promise<void> {
    await invoke('delete_decoder_purchase', { purchaseId: id });
    await this.load();
  }
}

async function invoke<T>(command: string, args?: Record<string, unknown>): Promise<T> {
  const result = await safeInvoke<T>(command, args);
  if (!result.ok) throw new Error(getErrorMessage(result.error));
  return result.data;
}
