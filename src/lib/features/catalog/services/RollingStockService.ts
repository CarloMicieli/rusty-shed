import {
  commands,
  type AddRollingStockResult_Serialize,
  type AddRollingStockToModelArgs_Deserialize,
  type CouplerType,
  type CouplerTypeId,
  type DigitalRollingStockView,
  type OwnedRollingStockId,
  type RailwayModelId,
  type RollingStockId,
  type RollingStockView,
  type UpdateRollingStockArgs_Deserialize,
  type UpdateRollingStockDccArgs_Deserialize,
  type UpdateRollingStockIdentificationArgs_Deserialize,
  type UpdateRollingStockPrototypeArgs_Deserialize,
  type UpdateRollingStockSpecificationsArgs_Deserialize
} from '#lib/bindings.ts';
import { getLocale } from '#lib/paraglide/runtime.js';
import type { SafeResult } from '#lib/shared/domain/index.ts';
import { safeCmd } from '#lib/shared/services/index.ts';

/** The vehicles of a model with all their specifications; none when there is no such model */
export function getRollingStocks(modelId: RailwayModelId): Promise<SafeResult<RollingStockView[]>> {
  return safeCmd(async () => {
    const model = await commands.getRailwayModelById(modelId, getLocale());
    return model?.rollingStock ?? [];
  });
}

export function addRollingStock(
  args: AddRollingStockToModelArgs_Deserialize
): Promise<SafeResult<AddRollingStockResult_Serialize>> {
  return safeCmd(() => commands.addRollingStockToModel(args));
}

/** Saves everything that changed of a vehicle, or nothing */
export function updateRollingStock(
  args: UpdateRollingStockArgs_Deserialize
): Promise<SafeResult<null>> {
  return safeCmd(() => commands.updateRollingStock(args));
}

export function updateIdentification(
  args: UpdateRollingStockIdentificationArgs_Deserialize
): Promise<SafeResult<null>> {
  return safeCmd(() => commands.updateRollingStockIdentification(args));
}

/** Changes the prototype, the livery and what differs from the prototype */
export function updatePrototype(
  args: UpdateRollingStockPrototypeArgs_Deserialize
): Promise<SafeResult<null>> {
  return safeCmd(() => commands.updateRollingStockPrototype(args));
}

/** Replaces the length, and with it the control and the interface */
export function updateLength(
  args: Omit<UpdateRollingStockDccArgs_Deserialize, 'lengthInches'>
): Promise<SafeResult<null>> {
  return safeCmd(() => commands.updateRollingStockDcc({ ...args, lengthInches: null }));
}

/** Replaces all the specifications: what is left out is cleared */
export function updateSpecifications(
  args: UpdateRollingStockSpecificationsArgs_Deserialize
): Promise<SafeResult<null>> {
  return safeCmd(() => commands.updateRollingStockSpecifications(args));
}

export function deleteRollingStock(
  railwayModelId: RailwayModelId,
  rollingStockId: RollingStockId
): Promise<SafeResult<null>> {
  return safeCmd(() => commands.deleteRollingStock({ railwayModelId, rollingStockId }));
}

export function getCouplers(): Promise<SafeResult<CouplerType[]>> {
  return safeCmd(() => commands.getCouplerTypes(null));
}

/** Records which coupler the user has fitted to their vehicle; null for none */
export function setCoupler(
  ownedRollingStockId: OwnedRollingStockId,
  couplerTypeId: CouplerTypeId | null
): Promise<SafeResult<null>> {
  return safeCmd(() => commands.setRollingStockCoupler({ ownedRollingStockId, couplerTypeId }));
}

/** The vehicles of the user that have a decoder */
export function getVehiclesWithDecoder(): Promise<SafeResult<DigitalRollingStockView[]>> {
  return safeCmd(() => commands.getDigitalRollingStocks(getLocale()));
}
