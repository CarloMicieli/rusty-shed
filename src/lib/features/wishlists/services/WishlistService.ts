import {
  commands,
  type AddRailwayModelResult,
  type AddRailwayModelToWishListArgs,
  type AddToWishlistArgs,
  type CreateWishlistArgs,
  type Manufacturer,
  type MoveWishlistItemArgs,
  type PurchaseWishlistArgs,
  type RailwayModelView,
  type RemoveWishlistPriceArgs,
  type RenameWishlistArgs,
  type SellerView,
  type TrackWishlistPriceArgs,
  type UpdateWishlistItemArgs,
  type WishlistItem,
  type WishlistPreview,
  type WishlistView
} from '#lib/bindings.ts';
import { getLocale } from '#lib/paraglide/runtime.js';
import type { SafeResult } from '#lib/shared/domain/index.ts';
import { safeCmd } from '#lib/shared/services/index.ts';

/** Every wishlist, without its items */
export function getWishlists(): Promise<SafeResult<WishlistView[]>> {
  return safeCmd(() => commands.getWishlists());
}

/** One wishlist with its items, or null when there is none with this id */
export function getWishlist(id: string): Promise<SafeResult<WishlistView | null>> {
  return safeCmd(() => commands.getWishlistById(id));
}

export function createWishlist(args: CreateWishlistArgs): Promise<SafeResult<WishlistPreview>> {
  return safeCmd(() => commands.createWishlist(args));
}

export function renameWishlist(args: RenameWishlistArgs): Promise<SafeResult<null>> {
  return safeCmd(() => commands.renameWishlist(args));
}

export function deleteWishlist(id: string): Promise<SafeResult<null>> {
  return safeCmd(() => commands.deleteWishlist(id));
}

export function setDefaultWishlist(id: string): Promise<SafeResult<null>> {
  return safeCmd(() => commands.setDefaultWishlist(id));
}

export function addItem(args: AddToWishlistArgs): Promise<SafeResult<WishlistItem>> {
  return safeCmd(() => commands.addToWishlist(args));
}

/** Adds a model to the catalogue, unless it is already there, and to a wishlist */
export function addRailwayModel(
  args: AddRailwayModelToWishListArgs
): Promise<SafeResult<AddRailwayModelResult>> {
  return safeCmd(() => commands.addRailwayModelToWishList(args));
}

export function updateItem(args: UpdateWishlistItemArgs): Promise<SafeResult<WishlistItem>> {
  return safeCmd(() => commands.updateWishlistItem(args));
}

export function removeItem(itemId: string): Promise<SafeResult<null>> {
  return safeCmd(() => commands.removeFromWishlist(itemId));
}

export function moveItem(args: MoveWishlistItemArgs): Promise<SafeResult<null>> {
  return safeCmd(() => commands.moveItemToList(args));
}

/** Records the purchase of an item, which adds the model to the collection */
export function purchaseItem(args: PurchaseWishlistArgs): Promise<SafeResult<null>> {
  return safeCmd(() => commands.purchaseWishlistItem(args));
}

export function trackPrice(args: TrackWishlistPriceArgs): Promise<SafeResult<WishlistItem>> {
  return safeCmd(() => commands.trackWishlistPrice(args));
}

export function removePrice(args: RemoveWishlistPriceArgs): Promise<SafeResult<WishlistItem>> {
  return safeCmd(() => commands.removeWishlistPrice(args));
}

/** The model of an item, with its texts in the language of the app */
export function getModel(id: string): Promise<SafeResult<RailwayModelView | null>> {
  return safeCmd(() => commands.getRailwayModelById(id, getLocale()));
}

/** The model of an item with the path of its image; each is null when missing */
export function getModelWithImage(
  id: string
): Promise<SafeResult<{ model: RailwayModelView | null; imagePath: string | null }>> {
  return safeCmd(async () => {
    const [model, imagePath] = await Promise.all([
      commands.getRailwayModelById(id, getLocale()),
      commands.getImage({ kind: 'railwayModel', id })
    ]);
    return { model, imagePath };
  });
}

export function getSellers(): Promise<SafeResult<SellerView[]>> {
  return safeCmd(() => commands.getSellers());
}

export function getManufacturers(): Promise<SafeResult<Manufacturer[]>> {
  return safeCmd(() => commands.getManufacturers());
}
