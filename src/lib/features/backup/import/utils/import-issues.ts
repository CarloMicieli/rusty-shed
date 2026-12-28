import type {
  ImportIssue,
  ImportIssueReason,
  ImportRecordType,
  RecordCounts
} from '#lib/bindings.ts';
import * as m from '#lib/paraglide/messages.js';
import { recordLabel } from './record-counts';

/** The parts of a record, which the counts do not list by themselves */
const PART_LABELS: Record<Exclude<ImportRecordType, keyof RecordCounts>, () => string> = {
  descriptions: () => m.import_record_descriptions(),
  rollingStocks: () => m.import_record_rolling_stocks(),
  purchases: () => m.import_record_purchases(),
  inventoryItems: () => m.import_record_inventory_items(),
  inventoryPurchases: () => m.import_record_inventory_purchases(),
  maintenanceEvents: () => m.import_record_maintenance_events(),
  usedSpareParts: () => m.import_record_used_spare_parts(),
  formationElements: () => m.import_record_formation_elements(),
  formationSources: () => m.import_record_formation_sources(),
  wishlistItems: () => m.import_record_wishlist_items(),
  wishlistPrices: () => m.import_record_wishlist_prices()
};

const REASONS: Record<ImportIssueReason, () => string> = {
  missingReference: () => m.import_issue_missing_reference(),
  linkRemoved: () => m.import_issue_link_removed(),
  repeatedVehicle: () => m.import_issue_repeated_vehicle(),
  placeWithoutVehicle: () => m.import_issue_place_without_vehicle(),
  unmatchedVehicle: () => m.import_issue_unmatched_vehicle(),
  vehicleKept: () => m.import_issue_vehicle_kept(),
  alreadyExists: () => m.import_issue_already_exists(),
  invalidValue: () => m.import_issue_invalid_value(),
  missingValue: () => m.import_issue_missing_value(),
  rejected: () => m.import_issue_rejected()
};

function typeLabel(type: ImportRecordType): string {
  return type in PART_LABELS
    ? PART_LABELS[type as keyof typeof PART_LABELS]()
    : recordLabel(type as keyof RecordCounts);
}

/** Tells the user which record was left out, and why */
export function describeIssue({ recordType, record, reason, detail }: ImportIssue): {
  message: string;
  detail: string;
} {
  return {
    message: `${typeLabel(recordType)}: ${record}`,
    detail: detail ? `${REASONS[reason]()} (${detail})` : REASONS[reason]()
  };
}
