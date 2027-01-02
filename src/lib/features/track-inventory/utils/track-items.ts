import type {
  Length,
  TrackCode,
  TrackInventoryItemView,
  TrackProductView,
  TrackType
} from '#lib/bindings.ts';
import { regionalManager } from '#lib/state/regional.svelte.ts';
import * as m from '#lib/paraglide/messages.js';
import { getLocale } from '#lib/paraglide/runtime.js';
import { MAX_COUNT } from '#lib/schemas/common.ts';
import type { SelectOption } from '#lib/types/select-option.ts';
import { InvalidInputError } from '#lib/utils/user-input.ts';

/** The groups of the inventory, in the order to show them, with the types in each */
const TRACK_GROUPS = {
  straight: ['STRAIGHT', 'FLEX_TRACK'],
  curve: ['CURVE'],
  turnout: ['TURNOUT'],
  crossing: ['CROSSING']
} as const satisfies Record<string, readonly TrackType[]>;

export type TrackGroupId = keyof typeof TRACK_GROUPS;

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

export function trackGroupLabel(group: TrackGroupId): string {
  const labels: Record<TrackGroupId, () => string> = {
    straight: m.track_group_straight,
    curve: m.track_group_curve,
    turnout: m.track_group_turnout,
    crossing: m.track_group_crossing
  };
  return labels[group]();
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

/** Reads how many pieces there are, refusing what is not a whole number in the range */
export function parseCount(text: string, min: number): number {
  const trimmed = text.trim();
  const count = Number(trimmed);
  if (!/^\d+$/.test(trimmed) || count < min || count > MAX_COUNT) {
    const max = new Intl.NumberFormat(getLocale()).format(MAX_COUNT);
    throw new InvalidInputError(m.track_validation_count({ min, max }));
  }
  return count;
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

/** Splits the pieces by type, each group with those still to buy first, and without empty groups */
export function groupItems(items: TrackInventoryItemView[]): TrackGroup[] {
  return Object.entries(TRACK_GROUPS)
    .map(([id, types]: [string, readonly TrackType[]]) => {
      const group = items.filter(({ track_product }) => types.includes(track_product.track_type));
      return {
        id: id as TrackGroupId,
        items: [
          ...group.filter((item) => shortage(item) > 0),
          ...group.filter((item) => shortage(item) === 0)
        ]
      };
    })
    .filter((group) => group.items.length > 0);
}
