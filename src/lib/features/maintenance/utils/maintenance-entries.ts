import type { CollectionItemView, MaintenanceCardView, OwnedRollingStockView } from '$lib/bindings';
import { isOwnedItem, isSoldItem } from '$lib/features/collection/utils/cardDataMapper';
import { vehicleName } from '$lib/utils/vehicle-name';

/** A maintenance card together with what is needed to recognise its vehicle */
export interface MaintenanceEntry {
  card: MaintenanceCardView;
  title: string;
  /** Series and running number, when the title doesn't already show them */
  vehicle: string | null;
  /** The model the vehicle belongs to, when it is in the collection */
  item: CollectionItemView | null;
}

export interface MaintenanceGroups {
  due: MaintenanceEntry[];
  upcoming: MaintenanceEntry[];
  unscheduled: MaintenanceEntry[];
}

/** Local calendar date as YYYY-MM-DD, which sorts and compares as text */
function toIsoDate(date: Date): string {
  const pad = (n: number) => String(n).padStart(2, '0');
  return `${date.getFullYear()}-${pad(date.getMonth() + 1)}-${pad(date.getDate())}`;
}

export function isDue(card: MaintenanceCardView, today = new Date()): boolean {
  return !!card.nextMaintenanceDate && card.nextMaintenanceDate <= toIsoDate(today);
}

/** The most recognisable name available for the vehicle of a card */
export function maintenanceTitle(
  card: MaintenanceCardView,
  item: CollectionItemView | null | undefined
): string {
  const info = card.displayInfo;
  const vehicle = [info?.seriesCode, info?.roadNumber].filter(Boolean).join(' ');
  const product = [info?.manufacturerName, info?.productCode].filter(Boolean).join(' ');
  return item?.railwayModel.description || vehicle || product || card.ownedRollingStockId;
}

export function toMaintenanceEntry(
  card: MaintenanceCardView,
  item: CollectionItemView | null
): MaintenanceEntry {
  // Without a model description the title is already the vehicle itself
  const vehicle = item?.railwayModel.description
    ? vehicleName(card.displayInfo?.seriesCode, card.displayInfo?.roadNumber)
    : null;
  return { card, title: maintenanceTitle(card, item), vehicle, item };
}

export function findVehicleItem(
  items: CollectionItemView[],
  ownedRollingStockId: string
): CollectionItemView | null {
  return (
    items.find((item) => item.rollingStocks.some((rs) => rs.id === ownedRollingStockId)) ?? null
  );
}

/**
 * The vehicles that can be chosen for a service: those on the shelf, plus the one already
 * selected, whose card can outlive the model.
 */
export function serviceableVehicles(
  items: CollectionItemView[],
  selectedId: string | null = null
): OwnedRollingStockView[] {
  return items.flatMap((item) =>
    isOwnedItem(item) ? item.rollingStocks : item.rollingStocks.filter((rs) => rs.id === selectedId)
  );
}

/** Splits the cards by what they ask of the user, earliest date first in each group. */
export function groupMaintenance(
  cards: MaintenanceCardView[],
  items: CollectionItemView[],
  today = new Date()
): MaintenanceGroups {
  const itemByVehicle = new Map(
    items.flatMap((item) => item.rollingStocks.map((vehicle) => [vehicle.id, item] as const))
  );
  const groups: MaintenanceGroups = { due: [], upcoming: [], unscheduled: [] };

  for (const card of cards) {
    const item = itemByVehicle.get(card.ownedRollingStockId) ?? null;
    // A sold or deleted model keeps its card but no longer needs a service
    if (item && (item.removedDate !== null || isSoldItem(item.purchaseInfo))) continue;

    const entry = toMaintenanceEntry(card, item);
    if (!card.nextMaintenanceDate) groups.unscheduled.push(entry);
    else if (isDue(card, today)) groups.due.push(entry);
    else groups.upcoming.push(entry);
  }

  const byDate = (a: MaintenanceEntry, b: MaintenanceEntry) =>
    (a.card.nextMaintenanceDate ?? '').localeCompare(b.card.nextMaintenanceDate ?? '');
  groups.due.sort(byDate);
  groups.upcoming.sort(byDate);
  groups.unscheduled.sort((a, b) => a.title.localeCompare(b.title));
  return groups;
}
