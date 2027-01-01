import type { CollectionItemView, MaintenanceCardView, MonetaryAmount } from '#lib/bindings.ts';
import { isOwnedItem, isPreorderedItem } from '#lib/utils/collection-item.ts';
import { maintenanceTitle } from '#lib/features/maintenance/index.ts';
import { toIsoDate } from '#lib/utils/local-date.ts';

/** Preorders expected within this many days are worth a reminder */
const PREORDER_NOTICE_DAYS = 30;

interface AttentionBase {
  id: string;
  title: string;
  /** Date it is due or expected (YYYY-MM-DD), when one is set */
  date: string | null;
}

export interface ServiceAttention extends AttentionBase {
  kind: 'service';
  ownedRollingStockId: string;
}

export interface PreorderAttention extends AttentionBase {
  kind: 'preorder';
  collectionItemId: string;
  isLate: boolean;
  /** What is still to pay, or null when nothing is or it can't be worked out */
  balance: MonetaryAmount | null;
}

export type AttentionItem = ServiceAttention | PreorderAttention;

export const ownedItems = (items: CollectionItemView[]) => items.filter(isOwnedItem);

/** When the model joined the collection: its purchase date, or the day it was recorded */
export function arrivalDate(item: CollectionItemView): string {
  return item.purchaseInfo?.kind === 'purchased'
    ? item.purchaseInfo.data.purchaseDate
    : item.addedDate;
}

export function latestArrivals(items: CollectionItemView[], limit: number): CollectionItemView[] {
  return ownedItems(items)
    .sort(
      (a, b) =>
        arrivalDate(b).localeCompare(arrivalDate(a)) || b.addedDate.localeCompare(a.addedDate)
    )
    .slice(0, limit);
}

/** When the next preorder is expected (YYYY-MM-DD). The late ones have a place among the attention items. */
export function nextPreorderDate(items: CollectionItemView[], today = new Date()): string | null {
  const todayIso = toIsoDate(today);
  const dates = items.flatMap((item) => {
    if (!isPreorderedItem(item) || item.purchaseInfo?.kind !== 'preOrdered') return [];
    const { expectedDate } = item.purchaseInfo.data;
    return expectedDate && expectedDate >= todayIso ? [expectedDate] : [];
  });
  return dates.sort()[0] ?? null;
}

/** Services that are due and preorders about to arrive, earliest first and undated last. */
export function attentionItems(
  items: CollectionItemView[],
  dueCards: MaintenanceCardView[],
  today = new Date()
): AttentionItem[] {
  const itemByVehicle = new Map(
    items.flatMap((item) => item.rollingStocks.map((vehicle) => [vehicle.id, item] as const))
  );

  const services = dueCards.flatMap((card): ServiceAttention[] => {
    const item = itemByVehicle.get(card.ownedRollingStockId);
    // A sold or deleted model keeps its card but no longer needs a service
    if (item && !isOwnedItem(item)) return [];
    return [
      {
        kind: 'service',
        id: card.id,
        title: maintenanceTitle(card, item),
        date: card.nextMaintenanceDate ?? null,
        ownedRollingStockId: card.ownedRollingStockId
      }
    ];
  });

  const todayIso = toIsoDate(today);
  const noticeIso = toIsoDate(
    new Date(today.getFullYear(), today.getMonth(), today.getDate() + PREORDER_NOTICE_DAYS)
  );

  const preorders = items.flatMap((item): PreorderAttention[] => {
    if (item.removedDate !== null || item.purchaseInfo?.kind !== 'preOrdered') return [];
    const { expectedDate, totalPrice, deposit } = item.purchaseInfo.data;
    if (!expectedDate || expectedDate > noticeIso) return [];
    const left = totalPrice.currency === deposit.currency ? totalPrice.amount - deposit.amount : 0;
    return [
      {
        kind: 'preorder',
        id: item.id,
        title: item.railwayModel.description,
        date: expectedDate,
        collectionItemId: item.id,
        isLate: expectedDate < todayIso,
        balance: left > 0 ? { amount: left, currency: totalPrice.currency } : null
      }
    ];
  });

  return [...services, ...preorders].sort((a, b) =>
    (a.date ?? '9999').localeCompare(b.date ?? '9999')
  );
}
