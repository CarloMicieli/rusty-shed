import type { RollingStock } from '#lib/types/railway-model.ts';
import { logged } from '#lib/shared/services/index.ts';
import type { InstalledParts } from './components/rolling-stock-unit-specs-form-state';
import * as service from './services/RollingStockService';

/**
 * The names of the couplers and decoders that the user fitted to their vehicles.
 *
 * They are extras: a failure is only logged, as the page works without them.
 */
export class FittedParts {
  /** By the id of the coupler */
  #couplers = $state.raw<Record<string, string>>({});
  /** By the id of the vehicle */
  #decoders = $state.raw<Record<string, string>>({});
  #decodersRequest = 0;

  async loadCouplers(): Promise<void> {
    const result = await logged('[Catalog] Failed to load the couplers', service.getCouplers());
    if (!result.ok) return;
    this.#couplers = Object.fromEntries(
      result.data.map(({ id, manufacturer, name }) => [id, `${manufacturer} ${name}`])
    );
  }

  async loadDecoders(): Promise<void> {
    const request = ++this.#decodersRequest;
    const result = await logged(
      '[Catalog] Failed to load the decoders',
      service.getVehiclesWithDecoder()
    );
    if (request !== this.#decodersRequest || !result.ok) return;
    this.#decoders = Object.fromEntries(
      result.data.flatMap(({ owned_rolling_stock_id, decoder }) =>
        // Not every vehicle that came with a decoder has it on record
        decoder ? [[owned_rolling_stock_id, `${decoder.manufacturer} ${decoder.product_code}`]] : []
      )
    );
  }

  of(unit: RollingStock): InstalledParts {
    return {
      dccAddress: unit.dcc_address ?? null,
      decoder: this.#decoders[unit.ownedRollingStockId] ?? null,
      coupler: unit.currentCouplerId ? (this.#couplers[unit.currentCouplerId] ?? null) : null
    };
  }
}
