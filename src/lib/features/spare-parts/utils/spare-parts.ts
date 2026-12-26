import type {
  CommandError,
  MaintenanceType,
  SparePartType,
  SpareProductView
} from '#lib/bindings.ts';
import * as m from '#lib/paraglide/messages.js';
import { getErrorMessage, normalizeError } from '#lib/services/index.ts';

const PART_TYPES: Record<SparePartType, () => string> = {
  COUPLERS: () => m.spare_parts_type_couplers()
};

export const SPARE_PART_TYPES = Object.keys(PART_TYPES) as SparePartType[];

/** The spare parts each kind of service can use; the backend refuses any other */
const ACCEPTED_PARTS: Partial<Record<MaintenanceType, SparePartType>> = {
  COUPLER_CHANGE: 'COUPLERS'
};

export function acceptedSparePart(maintenanceType: string | null): SparePartType | null {
  return ACCEPTED_PARTS[maintenanceType as MaintenanceType] ?? null;
}

export function sparePartTypeLabel(type: SparePartType): string {
  return PART_TYPES[type]();
}

export function sparePartTypeOptions(): { value: SparePartType; label: string }[] {
  return SPARE_PART_TYPES.map((value) => ({ value, label: sparePartTypeLabel(value) }));
}

export function spareProductTitle(product: SpareProductView): string {
  return `${product.name} · ${product.manufacturerName}`;
}

/** The products that have every word of the query in their name or manufacturer */
export function filterSpareProducts(
  products: SpareProductView[],
  query: string
): SpareProductView[] {
  const words = query.toLocaleLowerCase().split(/\s+/).filter(Boolean);
  return products.filter((product) => {
    const text = spareProductTitle(product).toLocaleLowerCase();
    return words.every((word) => text.includes(word));
  });
}

export function isConflict(error: unknown): boolean {
  return typeof error === 'object' && error !== null && 'Conflict' in error;
}

/** Explains a stock that is not enough in the language of the app, and any other error as it is */
export function sparePartsErrorMessage(error: unknown, fallback: string): string {
  if (typeof error === 'object' && error !== null && 'ValidationError' in error) {
    const fields = (error as CommandError).ValidationError?.fields;
    const issue = fields?.quantity?.[0];
    const amount = (name: string) => Number(issue?.params?.[name]?.value ?? 0);
    if (issue?.code === 'error_insufficient_stock') {
      return m.spare_parts_shortage({
        available: amount('available'),
        missing: amount('missing')
      });
    }
    if (issue?.code === 'error_pieces_already_used') {
      return m.spare_parts_pieces_in_use({ missing: amount('missing') });
    }
  }
  return `${fallback}: ${getErrorMessage(normalizeError(error))}`;
}
