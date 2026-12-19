import type { CollectionItemView, MaintenanceCardView, MonetaryAmount } from '$lib/bindings';
import { isSoldItem } from '$lib/features/collection/utils/cardDataMapper';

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

/** Local calendar date as YYYY-MM-DD, which sorts and compares as text */
function toIsoDate(date: Date): string {
  const pad = (n: number) => String(n).padStart(2, '0');
  return `${date.getFullYear()}-${pad(date.getMonth() + 1)}-${pad(date.getDate())}`;
}

const isOwned = (item: CollectionItemView) =>
  item.purchaseInfo?.kind !== 'preOrdered' && !isSoldItem(item.purchaseInfo, item.removedDate);

export const ownedItems = (items: CollectionItemView[]) => items.filter(isOwned);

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

function serviceTitle(card: MaintenanceCardView, item: CollectionItemView | undefined): string {
  const info = card.displayInfo;
  const vehicle = [info?.seriesCode, info?.roadNumber].filter(Boolean).join(' ');
  const product = [info?.manufacturerName, info?.productCode].filter(Boolean).join(' ');
  return item?.railwayModel.description || vehicle || product || card.ownedRollingStockId;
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
    // A sold model keeps its card but no longer needs a service
    if (item && !isOwned(item)) return [];
    return [
      {
        kind: 'service',
        id: card.id,
        title: serviceTitle(card, item),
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
