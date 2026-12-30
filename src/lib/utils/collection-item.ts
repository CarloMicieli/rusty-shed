import type { CollectionItemView, PurchaseInfo } from '#lib/bindings.ts';

export function isSoldItem(purchaseInfo: PurchaseInfo | null | undefined): boolean {
  return purchaseInfo?.kind === 'sold';
}

type ItemLifecycle = Pick<CollectionItemView, 'purchaseInfo' | 'removedDate'>;

/** Deleted by the user. Selling also sets the removed date, but a sold model stays visible. */
export function isDeletedItem(item: ItemLifecycle): boolean {
  return item.removedDate != null && !isSoldItem(item.purchaseInfo);
}

/** Ordered, and not arrived yet */
export function isPreorderedItem(item: ItemLifecycle): boolean {
  return item.removedDate == null && item.purchaseInfo?.kind === 'preOrdered';
}

/** On the shelf: arrived, and neither sold nor deleted */
export function isOwnedItem(item: ItemLifecycle): boolean {
  return (
    item.removedDate == null &&
    !isSoldItem(item.purchaseInfo) &&
    item.purchaseInfo?.kind !== 'preOrdered'
  );
}
