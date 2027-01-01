import {
  commands,
  type AddSceneryItemArgs,
  type DeleteSceneryPurchaseArgs,
  type Manufacturer,
  type NewSceneryInventoryArgs,
  type RenameSceneryInventoryArgs,
  type SceneryInventoryListItem,
  type SceneryInventoryView,
  type SceneryProduct,
  type SceneryProductArgs,
  type SceneryProductView,
  type SceneryPurchaseArgs,
  type SellerView,
  type SetSceneryItemQuantityArgs
} from '#lib/bindings.ts';
import { getLocale } from '#lib/paraglide/runtime.js';
import type { SafeResult } from '#lib/shared/domain/index.ts';
import { safeCmd } from '#lib/shared/services/index.ts';

/** Every scenery inventory, with its totals only */
export function getSceneryInventories(): Promise<SafeResult<SceneryInventoryListItem[]>> {
  return safeCmd(() => commands.getSceneryKitInventories());
}

/** One inventory with its products and purchases */
export function getSceneryInventory(id: string): Promise<SafeResult<SceneryInventoryView>> {
  return safeCmd(() => commands.getSceneryKitInventory(id, getLocale()));
}

/** Returns the id of the new inventory */
export function createSceneryInventory(args: NewSceneryInventoryArgs): Promise<SafeResult<string>> {
  return safeCmd(() => commands.createSceneryKitInventory(args));
}

export function renameSceneryInventory(
  args: RenameSceneryInventoryArgs
): Promise<SafeResult<null>> {
  return safeCmd(() => commands.renameSceneryKitInventory(args));
}

export function deleteSceneryInventory(id: string): Promise<SafeResult<null>> {
  return safeCmd(() => commands.deleteSceneryKitInventory(id));
}

/** Sets the stock of a product; zero takes it out of the inventory */
export function setSceneryQuantity(args: SetSceneryItemQuantityArgs): Promise<SafeResult<null>> {
  return safeCmd(() => commands.setSceneryKitItemQuantity(args));
}

/** Adds to the stock of a product, without a purchase */
export function addSceneryItem(args: AddSceneryItemArgs): Promise<SafeResult<null>> {
  return safeCmd(() => commands.addSceneryKitItem(args));
}

export function getSceneryProducts(): Promise<SafeResult<SceneryProductView[]>> {
  return safeCmd(() => commands.getSceneryKitProducts(getLocale()));
}

/** Finds the ids of the products that show every word of the query */
export function searchSceneryProducts(query: string): Promise<SafeResult<string[]>> {
  return safeCmd(() => commands.searchSceneryKitProducts(query, getLocale()));
}

/** Updates the product with the id, or creates one without it. Returns the id. */
export function saveSceneryProduct(
  id: string | null,
  args: SceneryProductArgs
): Promise<SafeResult<string>> {
  return safeCmd(async () => {
    if (id === null) return commands.createSceneryKitProduct(args);
    await commands.updateSceneryKitProduct(id, args);
    return id;
  });
}

/** Updates the purchase with the id, or adds one without it; the stock follows */
export function saveSceneryPurchase(
  id: string | null,
  args: SceneryPurchaseArgs
): Promise<SafeResult<void>> {
  return safeCmd(async () => {
    if (id === null) await commands.addSceneryKitPurchase(args);
    else await commands.updateSceneryKitPurchase(id, args);
  });
}

/** Deletes a purchase and takes its units out of the stock */
export function deleteSceneryPurchase(args: DeleteSceneryPurchaseArgs): Promise<SafeResult<null>> {
  return safeCmd(() => commands.deleteSceneryKitPurchase(args));
}

/** What can be chosen in the form of a purchase */
export function getSceneryPurchaseOptions(): Promise<
  SafeResult<{ products: SceneryProductView[]; sellers: SellerView[] }>
> {
  return safeCmd(async () => {
    const [products, sellers] = await Promise.all([
      commands.getSceneryKitProducts(getLocale()),
      commands.getSellers()
    ]);
    return { products, sellers };
  });
}

/** What the form of a product needs: the product has the texts of every language */
export function getSceneryProductForm(
  id: string | null
): Promise<SafeResult<{ manufacturers: Manufacturer[]; product: SceneryProduct | null }>> {
  return safeCmd(async () => {
    const [manufacturers, product] = await Promise.all([
      commands.getManufacturers(),
      id === null ? null : commands.getSceneryKitProduct(id)
    ]);
    return { manufacturers, product };
  });
}
