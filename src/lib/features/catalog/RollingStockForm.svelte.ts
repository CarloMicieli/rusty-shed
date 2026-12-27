import type {
  AddRollingStockToModelArgs_Deserialize,
  CouplerType,
  CouplerTypeId,
  RailwayModelId,
  RollingStockId,
  RollingStockView,
  UpdateRollingStockArgs_Deserialize
} from '#lib/bindings.ts';
import type { SafeResult } from '#lib/shared/domain/index.ts';
import { logged } from '#lib/shared/services/index.ts';
import * as service from './services/RollingStockService';

/** What to save of a vehicle. The parts that are left out didn't change. */
export type VehicleChanges = Omit<
  UpdateRollingStockArgs_Deserialize,
  'railwayModelId' | 'rollingStockId'
>;

export interface AddedVehicle {
  rollingStockId: RollingStockId;
  /** The vehicle is there even when its coupler could not be saved */
  isCouplerSaved: boolean;
}

/** What the drawers of a vehicle offer, and how they save it */
export class RollingStockForm {
  #couplers = $state.raw<CouplerType[]>([]);

  get couplers(): CouplerType[] {
    return this.#couplers;
  }

  async loadCouplers(): Promise<SafeResult<CouplerType[]>> {
    const result = await logged('[Catalog] Failed to load the couplers', service.getCouplers());
    if (result.ok) this.#couplers = result.data;
    return result;
  }

  /** Null when the model has no such vehicle */
  async loadVehicle(
    modelId: RailwayModelId,
    vehicleId: RollingStockId
  ): Promise<SafeResult<RollingStockView | null>> {
    const result = await logged(
      '[Catalog] Failed to load the vehicle',
      service.getRollingStocks(modelId)
    );
    if (!result.ok) return result;
    return { ok: true, data: result.data.find(({ id }) => id === vehicleId) ?? null };
  }

  async add(
    args: AddRollingStockToModelArgs_Deserialize,
    couplerTypeId: CouplerTypeId | null
  ): Promise<SafeResult<AddedVehicle>> {
    const added = await logged(
      '[Catalog] Failed to add the vehicle',
      service.addRollingStock(args)
    );
    if (!added.ok) return added;

    const { rollingStockId, ownedRollingStockId } = added.data;
    let isCouplerSaved = true;
    if (couplerTypeId && ownedRollingStockId !== null) {
      const coupler = await logged(
        '[Catalog] Failed to save the coupler of the new vehicle',
        service.setCoupler(ownedRollingStockId, couplerTypeId)
      );
      isCouplerSaved = coupler.ok;
    }
    return { ok: true, data: { rollingStockId, isCouplerSaved } };
  }

  /** Saves every part, or none when one is refused */
  save(
    railwayModelId: RailwayModelId,
    rollingStockId: RollingStockId,
    changes: VehicleChanges
  ): Promise<SafeResult<null>> {
    return logged(
      '[Catalog] Failed to save the vehicle',
      service.updateRollingStock({ railwayModelId, rollingStockId, ...changes })
    );
  }
}
