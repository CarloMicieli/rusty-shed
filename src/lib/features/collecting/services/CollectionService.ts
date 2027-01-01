import {
  commands,
  type AddRailwayModelResult,
  type AddRailwayModelToCollectionArgs,
  type CatalogueModelView_Serialize,
  type CollectionItemId,
  type CollectionView,
  type DetailedCollectionItemView_Serialize,
  type LookupCatalogueModelArgs,
  type MaintenanceCardView,
  type Manufacturer,
  type ReceivePreorderArgs,
  type RemoveCollectionItemArgs,
  type SellCollectionItemArgs,
  type SellerView,
  type StoredModelView_Serialize,
  type UpdateCollectionItemArgs
} from '#lib/bindings.ts';
import { getLocale } from '#lib/paraglide/runtime.js';
import type { SafeResult } from '#lib/shared/domain/index.ts';
import { safeCmd } from '#lib/shared/services/index.ts';

/** The whole collection, with the sold and the deleted models */
export function getCollection(): Promise<SafeResult<CollectionView>> {
  return safeCmd(() => commands.getCollection(getLocale()));
}

/** What the collection leaves out of a model: its vehicles in full, its image and its seller */
export function getItemDetails(
  railwayModelId: string,
  sellerId: string | null
): Promise<SafeResult<DetailedCollectionItemView_Serialize>> {
  return safeCmd(() => commands.getCollectionItemDetails(railwayModelId, sellerId, getLocale()));
}

/** The maintenance cards of the vehicles of an item */
export function getItemMaintenance(itemId: string): Promise<SafeResult<MaintenanceCardView[]>> {
  return safeCmd(() => commands.getCollectionItemMaintenance(itemId));
}

/** Adds a model to the catalogue, unless it is already there, and to the collection */
export function addRailwayModel(
  args: AddRailwayModelToCollectionArgs
): Promise<SafeResult<AddRailwayModelResult>> {
  return safeCmd(() => commands.addRailwayModelToCollection(args));
}

export function updateItem(args: UpdateCollectionItemArgs): Promise<SafeResult<null>> {
  return safeCmd(() => commands.updateCollectionItem(args));
}

export function receivePreorder(args: ReceivePreorderArgs): Promise<SafeResult<null>> {
  return safeCmd(() => commands.receivePreorder(args));
}

export function sellItem(args: SellCollectionItemArgs): Promise<SafeResult<null>> {
  return safeCmd(() => commands.sellCollectionItem(args));
}

export function removeItem(args: RemoveCollectionItemArgs): Promise<SafeResult<CollectionItemId>> {
  return safeCmd(() => commands.removeCollectionItem(args));
}

/** The model that would be used for these two, with its copies; null when it would be a new one */
export function findStoredModel(
  manufacturerId: string,
  productCode: string
): Promise<SafeResult<StoredModelView_Serialize | null>> {
  return safeCmd(() => commands.findStoredModel(manufacturerId, productCode, getLocale()));
}

export function getSellers(): Promise<SafeResult<SellerView[]>> {
  return safeCmd(() => commands.getSellers());
}

export interface NewModelOptions {
  manufacturers: Manufacturer[];
  sellers: SellerView[];
}

/** What can be chosen for a new model */
export function getNewModelOptions(): Promise<SafeResult<NewModelOptions>> {
  return safeCmd(async () => {
    const [manufacturers, sellers] = await Promise.all([
      commands.getManufacturers(),
      commands.getSellers()
    ]);
    return { manufacturers, sellers };
  });
}

export type LookupResult =
  { ok: true; data: CatalogueModelView_Serialize } | { ok: false; error: unknown };

/**
 * Looks for a model in the online catalogue. Its failures are a type of their own, which a
 * `SafeResult` would lose: they are returned as they are, for `lookupErrorMessage`.
 */
export async function lookUpModel(args: LookupCatalogueModelArgs): Promise<LookupResult> {
  try {
    return { ok: true, data: await commands.lookupCatalogueModel(args) };
  } catch (error) {
    return { ok: false, error };
  }
}
