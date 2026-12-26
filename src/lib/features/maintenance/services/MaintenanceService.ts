import {
  commands,
  type AddMaintenanceArgs,
  type CollectionItemView,
  type LogMaintenanceArgs,
  type MaintenanceCardId,
  type MaintenanceCardView,
  type OwnedRollingStockId,
  type SpareProductView
} from '#lib/bindings.ts';
import { getLocale } from '#lib/paraglide/runtime.js';
import type { SafeResult } from '#lib/shared/domain/index.ts';
import { safeCmd } from '#lib/shared/services/index.ts';

/** Every maintenance card, whether due or not */
export function getCards(): Promise<SafeResult<MaintenanceCardView[]>> {
  return safeCmd(() => commands.getMaintenanceCards());
}

/** One card, or null when there is none with this id */
export function getCard(id: MaintenanceCardId): Promise<SafeResult<MaintenanceCardView | null>> {
  return safeCmd(() => commands.getMaintenanceCard(id));
}

export function createCard(
  ownedRollingStockId: OwnedRollingStockId
): Promise<SafeResult<MaintenanceCardId>> {
  return safeCmd(() => commands.addMaintenanceCard(ownedRollingStockId));
}

/** Adds a service to a card and updates its next due date */
export function addEvent(args: AddMaintenanceArgs): Promise<SafeResult<null>> {
  return safeCmd(() => commands.addMaintenanceEvent(args));
}

export function deleteEvent(eventId: string): Promise<SafeResult<null>> {
  return safeCmd(() => commands.deleteMaintenanceEvent(eventId));
}

/** Logs a service of a vehicle, and creates its card when it has none */
export function logMaintenance(args: LogMaintenanceArgs): Promise<SafeResult<MaintenanceCardId>> {
  return safeCmd(() => commands.logMaintenance(args));
}

/** The models of the collection, whose vehicles can be serviced */
export function getCollectionItems(): Promise<SafeResult<CollectionItemView[]>> {
  return safeCmd(async () => (await commands.getCollection(getLocale())).items);
}

export interface ServiceFormData {
  items: CollectionItemView[];
  cards: MaintenanceCardView[];
}

/** The models with every card, as a vehicle can be serviced ahead of its date */
export function getServiceFormData(): Promise<SafeResult<ServiceFormData>> {
  return safeCmd(async () => {
    const [collection, cards] = await Promise.all([
      commands.getCollection(getLocale()),
      commands.getMaintenanceCards()
    ]);
    return { items: collection.items, cards };
  });
}

export function getSpareProducts(): Promise<SafeResult<SpareProductView[]>> {
  return safeCmd(() => commands.getSpareProducts());
}
