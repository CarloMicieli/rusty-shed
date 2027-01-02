import type { RecordCounts } from '#lib/bindings.ts';
import * as m from '#lib/paraglide/messages.js';

export interface RecordCountLine {
  key: keyof RecordCounts;
  label: string;
  count: number;
}

const LABELS: Record<keyof RecordCounts, () => string> = {
  railwayModels: () => m.import_record_railway_models(),
  collectionItems: () => m.import_record_collection_items(),
  ownedRollingStocks: () => m.import_record_owned_rolling_stocks(),
  manufacturers: () => m.settings_library_tab_manufacturers(),
  railwayCompanies: () => m.import_record_railway_companies(),
  sellers: () => m.settings_library_tab_sellers(),
  wishlists: () => m.app_wishlists(),
  wishlistItems: () => m.import_record_wishlist_items(),
  maintenanceCards: () => m.import_record_maintenance_cards(),
  decoders: () => m.import_record_decoders(),
  decoderPurchases: () => m.import_record_decoder_purchases(),
  digitalRollingStocks: () => m.import_record_digital_rolling_stocks(),
  trackProducts: () => m.import_record_track_products(),
  trackInventories: () => m.import_record_track_inventories(),
  sceneryProducts: () => m.import_record_scenery_products(),
  sceneryInventories: () => m.import_record_scenery_inventories(),
  inventoryItems: () => m.import_record_inventory_items(),
  inventoryPurchases: () => m.import_record_inventory_purchases(),
  spareProducts: () => m.import_record_spare_products(),
  publications: () => m.import_record_publications(),
  trainFormations: () => m.app_train_formations(),
  formationCategories: () => m.import_record_formation_categories(),
  prototypes: () => m.import_record_prototypes(),
  liveries: () => m.import_record_liveries(),
  budget: () => m.import_record_budget(),
  extraBudgets: () => m.import_record_extra_budgets()
};

const KEYS = Object.keys(LABELS) as (keyof RecordCounts)[];

export function recordLabel(key: keyof RecordCounts): string {
  return LABELS[key]();
}

/** The kinds of record an archive holds, leaving out the empty ones */
export function recordCountLines(counts: RecordCounts): RecordCountLine[] {
  return KEYS.filter((key) => counts[key] > 0).map((key) => ({
    key,
    label: recordLabel(key),
    count: counts[key]
  }));
}

export function totalRecords(counts: RecordCounts): number {
  return KEYS.reduce((sum, key) => sum + (counts[key] ?? 0), 0);
}
