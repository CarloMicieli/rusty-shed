import {
  commands,
  type AddTrackItemArgs,
  type AddTrackPurchaseArgs,
  type CreateTrackProductArgs,
  type DeleteTrackPurchaseArgs,
  type Manufacturer,
  type NewTrackInventoryArgs,
  type RenameTrackInventoryArgs,
  type SetTrackItemQuantitiesArgs_Deserialize,
  type SellerView,
  type TrackInventoryListItem,
  type TrackInventoryView,
  type TrackProductView,
  type UpdateTrackProductArgs,
  type UpdateTrackPurchaseArgs
} from '#lib/bindings.ts';
import { getLocale } from '#lib/paraglide/runtime.js';
import type { SafeResult } from '#lib/shared/domain/index.ts';
import { safeCmd } from '#lib/shared/services/index.ts';

/** Every track inventory, with its totals only */
export function getTrackInventories(): Promise<SafeResult<TrackInventoryListItem[]>> {
  return safeCmd(() => commands.getRailwayTrackInventories());
}

/** One inventory with its tracks and purchases */
export function getTrackInventory(id: string): Promise<SafeResult<TrackInventoryView>> {
  return safeCmd(() => commands.getRailwayTrackInventory(id, getLocale()));
}

export function getTrackProducts(): Promise<SafeResult<TrackProductView[]>> {
  return safeCmd(() => commands.getRailwayTrackProducts(getLocale()));
}

/** Returns the id of the new inventory */
export function createTrackInventory(args: NewTrackInventoryArgs): Promise<SafeResult<string>> {
  return safeCmd(() => commands.createRailwayTrackInventory(args));
}

export function renameTrackInventory(args: RenameTrackInventoryArgs): Promise<SafeResult<null>> {
  return safeCmd(() => commands.renameRailwayTrackInventory(args));
}

export function deleteTrackInventory(id: string): Promise<SafeResult<null>> {
  return safeCmd(() => commands.deleteRailwayTrackInventory(id));
}

/** Returns the id of the new product */
export function createTrackProduct(args: CreateTrackProductArgs): Promise<SafeResult<string>> {
  return safeCmd(() => commands.createRailwayTrackProduct(args));
}

/** Changes a product, in every inventory that has it */
export function updateTrackProduct(args: UpdateTrackProductArgs): Promise<SafeResult<null>> {
  return safeCmd(() => commands.updateRailwayTrackProduct(args));
}

export function getManufacturers(): Promise<SafeResult<Manufacturer[]>> {
  return safeCmd(() => commands.getManufacturers());
}

/** Adds to the stock of a track, without a purchase */
export function addTrackItem(args: AddTrackItemArgs): Promise<SafeResult<null>> {
  return safeCmd(() => commands.addRailwayTrackItem(args));
}

/** Returns the id of the new purchase */
export function addTrackPurchase(args: AddTrackPurchaseArgs): Promise<SafeResult<string>> {
  return safeCmd(() => commands.addRailwayTrackPurchase(args));
}

/** Changes a purchase; the stock follows its quantity and product */
export function updateTrackPurchase(args: UpdateTrackPurchaseArgs): Promise<SafeResult<null>> {
  return safeCmd(() => commands.updateRailwayTrackPurchase(args));
}

/** Deletes a purchase and takes its pieces out of the stock */
export function deleteTrackPurchase(args: DeleteTrackPurchaseArgs): Promise<SafeResult<null>> {
  return safeCmd(() => commands.deleteRailwayTrackPurchase(args));
}

/** Saves the quantities that are given, or none when one is refused */
export function setTrackQuantities(
  args: SetTrackItemQuantitiesArgs_Deserialize
): Promise<SafeResult<null>> {
  return safeCmd(() => commands.setRailwayTrackItemQuantities(args));
}

/** Takes a track out of an inventory, which is what having none left means */
export function removeTrack(inventoryId: string, trackId: string): Promise<SafeResult<null>> {
  return setTrackQuantities({ inventoryId, trackId, quantity: 0 });
}

/** What can be chosen in the form of a purchase */
export function getTrackPurchaseOptions(): Promise<
  SafeResult<{ products: TrackProductView[]; sellers: SellerView[]; manufacturers: Manufacturer[] }>
> {
  return safeCmd(async () => {
    const [products, sellers, manufacturers] = await Promise.all([
      commands.getRailwayTrackProducts(getLocale()),
      commands.getSellers(),
      commands.getManufacturers()
    ]);
    return { products, sellers, manufacturers };
  });
}
