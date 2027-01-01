import type {
  Length,
  TrackCode,
  TrackInventoryItemView,
  TrackProductView,
  TrackType
} from '#lib/bindings.ts';
import { regionalManager } from '#lib/state/regional.svelte.ts';
import * as m from '#lib/paraglide/messages.js';
import type { SelectOption } from '#lib/types/select-option.ts';

/** What is still to buy comes first */
export const TRACK_GROUPS = ['missing', 'inStock'] as const;

export type TrackGroupId = (typeof TRACK_GROUPS)[number];

export interface TrackGroup {
  id: TrackGroupId;
  items: TrackInventoryItemView[];
}

export function trackOption(product: TrackProductView): SelectOption {
  const { track_id, manufacturer_name, description, product_code } = product;
  return { value: track_id, label: `${manufacturer_name} • ${description || product_code}` };
}

export function trackTypeLabel(type: TrackType): string {
  switch (type) {
    case 'STRAIGHT':
      return m.enum_track_type_straight();
    case 'CURVE':
      return m.enum_track_type_curve();
    case 'TURNOUT':
      return m.enum_track_type_turnout();
    case 'CROSSING':
      return m.enum_track_type_crossing();
    case 'FLEX_TRACK':
      return m.enum_track_type_flex_track();
    default:
      return type;
  }
}

export function trackCodeLabel(code: TrackCode): string {
  switch (code) {
    case 'CODE_70':
      return m.enum_track_code_70();
    case 'CODE_75':
      return m.enum_track_code_75();
    case 'CODE_83':
      return m.enum_track_code_83();
    case 'CODE_100':
      return m.enum_track_code_100();
    default:
      return code;
  }
}

const MILLIMETERS = {
  Millimeters: 1,
  Meters: 1_000,
  Kilometers: 1_000_000,
  Inches: 25.4,
  Miles: 1_609_344
} as const;

/** Null when the length is not known */
export function toMillimeters(length: Length | null | undefined): number | null {
  if (!length) return null;
  for (const [unit, factor] of Object.entries(MILLIMETERS)) {
    const value = length[unit as keyof typeof MILLIMETERS];
    if (value !== undefined) return Number(value) * factor;
  }
  return null;
}

/** The length in the unit the user prefers; null when it is not known */
export function trackLength(length: Length | null | undefined): string | null {
  const millimeters = toMillimeters(length);
  return millimeters === null ? null : regionalManager.formatLength(Number(millimeters.toFixed(2)));
}

export function trackTitle(product: TrackProductView): string {
  return product.description || `${product.manufacturer_name} ${product.product_code}`;
}

/** How many pieces are still to buy */
export function shortage(item: TrackInventoryItemView): number {
  return Math.max(0, item.required - item.quantity);
}

/** Looks for the text in everything the table shows about a piece */
export function matchesQuery({ track_product: product }: TrackInventoryItemView, query: string) {
  const q = query.trim().toLowerCase();
  return [
    trackTitle(product),
    `${product.manufacturer_name} ${product.product_code}`,
    trackTypeLabel(product.track_type)
  ].some((value) => value.toLowerCase().includes(q));
}

/** Splits the pieces by whether some are still to buy, leaving out empty groups. */
export function groupItems(items: TrackInventoryItemView[]): TrackGroup[] {
  const isMissing = (item: TrackInventoryItemView) => shortage(item) > 0;
  return [
    { id: 'missing' as const, items: items.filter(isMissing) },
    { id: 'inStock' as const, items: items.filter((item) => !isMissing(item)) }
  ].filter((group) => group.items.length > 0);
}
