import type {
  BoxCondition,
  Category,
  Control,
  Currency,
  ModelCondition,
  PowerMethod,
  PurchaseCondition,
  RollingStockCategory,
  Scale
} from '#lib/bindings.ts';
import * as m from '#lib/paraglide/messages.js';

// ── Localized Sort ────────────────────────────────────────────────────────────
// Uses the runtime locale automatically, matching Paraglide's active language.
const collator = new Intl.Collator(undefined, { sensitivity: 'base' });

export function sortLocalized<T>(items: T[], getLabel: (item: T) => string): T[] {
  return [...items].sort((a, b) => collator.compare(getLabel(a), getLabel(b)));
}

// ── Scales ────────────────────────────────────────────────────────────────────
// Technical notation — not locale-sensitive, so no Paraglide keys needed.
export const SCALE_DISPLAY_MAP: Record<Scale, string> = {
  H0: 'H0 (1:87)',
  H0m: 'H0m (1:87)',
  H0e: 'H0e (1:87)',
  N: 'N (1:160)',
  TT: 'TT (1:120)',
  Z: 'Z (1:220)',
  G: 'G (1:22.5)',
  '1': '1 (1:32)',
  '0': '0 (1:43.5)',
  '00': '00 (1:76.2)'
};

export const SCALES: Scale[] = Object.keys(SCALE_DISPLAY_MAP) as Scale[];

function scaleRatioDenominator(scale: Scale): number {
  const label = SCALE_DISPLAY_MAP[scale];
  const match = label.match(/1:([0-9]+(?:\.[0-9]+)?)/);
  return match ? Number.parseFloat(match[1]) : Number.POSITIVE_INFINITY;
}

export function scaleOptions(): { value: Scale; label: string }[] {
  // Bigger model scales have smaller ratio denominators, so sort ascending by denominator.
  return [...SCALES]
    .sort((a, b) => scaleRatioDenominator(a) - scaleRatioDenominator(b))
    .map((s) => ({ value: s, label: SCALE_DISPLAY_MAP[s] }));
}

// ── Currencies ────────────────────────────────────────────────────────────────
// Codes and symbols, the same in every language.
const CURRENCY_DISPLAY_MAP: Record<Currency, string> = {
  EUR: 'EUR (€)',
  USD: 'USD ($)',
  GBP: 'GBP (£)',
  JPY: 'JPY (¥)',
  CHF: 'CHF'
};

export function currencyOptions(): { value: Currency; label: string }[] {
  return (Object.keys(CURRENCY_DISPLAY_MAP) as Currency[]).map((currency) => ({
    value: currency,
    label: CURRENCY_DISPLAY_MAP[currency]
  }));
}

// ── Power Methods ─────────────────────────────────────────────────────────────
// Maps are inside functions so Paraglide functions are only accessed at render
// time, not at module initialization (which would break Vitest mocks).
export const POWER_METHODS: PowerMethod[] = ['AC', 'DC', 'TRIX_EXPRESS'];

export function powerMethodLabel(pm: PowerMethod): string {
  const map: Record<PowerMethod, () => string> = {
    AC: m.enum_power_method_ac,
    DC: m.enum_power_method_dc,
    TRIX_EXPRESS: m.enum_power_method_trix_express
  };
  return map[pm]();
}

export function powerMethodOptions(): { value: PowerMethod; label: string }[] {
  return sortLocalized(
    POWER_METHODS.map((pm) => ({ value: pm, label: powerMethodLabel(pm) })),
    (item) => item.label
  );
}

// ── Categories ────────────────────────────────────────────────────────────────
export const CATEGORIES: Category[] = [
  'LOCOMOTIVES',
  'TRAIN_SETS',
  'STARTER_SETS',
  'FREIGHT_CARS',
  'PASSENGER_CARS',
  'ELECTRIC_MULTIPLE_UNITS',
  'RAILCARS'
];

export function categoryLabel(cat: Category): string {
  const map: Record<Category, () => string> = {
    LOCOMOTIVES: m.enum_category_locomotives,
    TRAIN_SETS: m.enum_category_train_sets,
    STARTER_SETS: m.enum_category_starter_sets,
    FREIGHT_CARS: m.enum_category_freight_cars,
    PASSENGER_CARS: m.enum_category_passenger_cars,
    ELECTRIC_MULTIPLE_UNITS: m.enum_category_electric_multiple_units,
    RAILCARS: m.enum_category_railcars
  };
  return map[cat]();
}

export const ROLLING_STOCK_CATEGORIES: RollingStockCategory[] = [
  'LOCOMOTIVE',
  'ELECTRIC_MULTIPLE_UNIT',
  'RAILCAR',
  'PASSENGER_CAR',
  'FREIGHT_CAR'
];

/** The name of the category for many vehicles, such as "Locomotives" */
export function rollingStockCategoryLabel(category: RollingStockCategory): string {
  return categoryLabel(`${category}S`);
}

export function categoryOptions(): { value: Category; label: string }[] {
  return sortLocalized(
    CATEGORIES.map((cat) => ({ value: cat, label: categoryLabel(cat) })),
    (item) => item.label
  );
}

// ── Control ───────────────────────────────────────────────────────────────────
export function controlLabel(control: Control | null | undefined): string | null {
  switch (control) {
    case 'DCC_READY':
      return m.model_detail_control_dcc_ready();
    case 'DCC_FITTED':
      return m.model_detail_control_dcc_fitted();
    case 'DCC_SOUND':
      return m.model_detail_control_dcc_sound();
    case 'NO_DCC':
      return m.model_detail_control_analogue();
    default:
      return null;
  }
}

// ── Conditions of a model in the collection ───────────────────────────────────
export function purchaseConditionOptions(): { value: PurchaseCondition; label: string }[] {
  return [
    { value: 'NEW', label: m.collection_item_purchase_condition_new() },
    { value: 'PRE_OWNED', label: m.collection_item_purchase_condition_pre_owned() }
  ];
}

export function modelConditionOptions(): { value: ModelCondition; label: string }[] {
  return [
    { value: 'MINT', label: m.collection_item_condition_mint() },
    { value: 'NEAR_MINT', label: m.collection_item_condition_near_mint() },
    { value: 'EXCELLENT', label: m.collection_item_condition_excellent() },
    { value: 'VERY_GOOD', label: m.collection_item_condition_very_good() },
    { value: 'GOOD', label: m.collection_item_condition_good() },
    { value: 'FAIR', label: m.collection_item_condition_fair() },
    { value: 'POOR', label: m.collection_item_condition_poor() },
    { value: 'FOR_PARTS', label: m.collection_item_condition_for_parts() }
  ];
}

export function boxConditionOptions(): { value: BoxCondition; label: string }[] {
  return [
    { value: 'ORIGINAL_MINT', label: m.purchase_dialog_box_condition_original_mint() },
    { value: 'ORIGINAL_GOOD', label: m.purchase_dialog_box_condition_original_good() },
    { value: 'ORIGINAL_WORN', label: m.purchase_dialog_box_condition_original_worn() },
    { value: 'REPLACEMENT_BOX', label: m.purchase_dialog_box_condition_replacement_box() },
    { value: 'NO_BOX', label: m.purchase_dialog_box_condition_no_box() }
  ];
}
