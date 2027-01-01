import type { MaintenanceType, SparePartType, SpareProductView } from '#lib/bindings.ts';
import * as m from '#lib/paraglide/messages.js';
import { getErrorMessage, type NormalizedError } from '#lib/shared/domain/index.ts';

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

/** The manufacturer, with the code of the product when it is known */
export function spareProductMaker(product: SpareProductView): string {
  return [product.manufacturerName, product.productCode].filter(Boolean).join(' ');
}

export function spareProductTitle(product: SpareProductView): string {
  return `${product.name} · ${spareProductMaker(product)}`;
}

/** The products that have every word of the query in their name, manufacturer or code */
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

/** Explains a stock that is not enough with its numbers, and any other error after the fallback */
export function sparePartsErrorMessage(error: NormalizedError, fallback: string): string {
  const issue = error.issues?.quantity?.[0];
  const amount = (name: string) => Number(issue?.params[name] ?? 0);
  if (issue?.code === 'error_insufficient_stock') {
    return m.spare_parts_shortage({ available: amount('available'), missing: amount('missing') });
  }
  if (issue?.code === 'error_pieces_already_used') {
    return m.spare_parts_pieces_in_use({ missing: amount('missing') });
  }
  return `${fallback}: ${getErrorMessage(error)}`;
}
