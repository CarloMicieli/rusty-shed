import {
  commands,
  type DeleteSparePurchaseArgs,
  type Manufacturer,
  type SellerView,
  type SpareProductArgs,
  type SpareProductHistoryView,
  type SpareProductView,
  type SparePurchaseArgs
} from '#lib/bindings.ts';
import type { SafeResult } from '#lib/shared/domain/index.ts';
import { safeCmd } from '#lib/shared/services/index.ts';

export function getSpareProducts(): Promise<SafeResult<SpareProductView[]>> {
  return safeCmd(() => commands.getSpareProducts());
}

/** Reads a product with everything bought and used */
export function getSpareProductHistory(id: string): Promise<SafeResult<SpareProductHistoryView>> {
  return safeCmd(() => commands.getSpareProductHistory(id));
}

/** Updates the product with the id, or creates one without it. Returns the id. */
export function saveSpareProduct(
  id: string | null,
  product: SpareProductArgs
): Promise<SafeResult<string>> {
  return safeCmd(async () => {
    if (id === null) return commands.createSpareProduct(product);
    await commands.updateSpareProduct({ id, product });
    return id;
  });
}

export function deleteSpareProduct(id: string): Promise<SafeResult<null>> {
  return safeCmd(() => commands.deleteSpareProduct(id));
}

/** Updates the purchase with the id, or adds one without it; stock and spending follow */
export function saveSparePurchase(
  spareProductId: string,
  purchaseId: string | null,
  purchase: SparePurchaseArgs
): Promise<SafeResult<void>> {
  return safeCmd(async () => {
    if (purchaseId === null) await commands.addSparePurchase({ spareProductId, purchase });
    else await commands.updateSparePurchase({ spareProductId, purchaseId, purchase });
  });
}

export function deleteSparePurchase(args: DeleteSparePurchaseArgs): Promise<SafeResult<null>> {
  return safeCmd(() => commands.deleteSparePurchase(args));
}

export function getSparePartManufacturers(): Promise<SafeResult<Manufacturer[]>> {
  return safeCmd(() => commands.getManufacturers());
}

/** What can be chosen in the form of a purchase */
export function getSparePurchaseOptions(): Promise<
  SafeResult<{ products: SpareProductView[]; sellers: SellerView[] }>
> {
  return safeCmd(async () => {
    const [products, sellers] = await Promise.all([
      commands.getSpareProducts(),
      commands.getSellers()
    ]);
    return { products, sellers };
  });
}
