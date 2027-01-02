import { getLocalTimeZone, today } from '@internationalized/date';
import { z } from 'zod';
import type {
  Category,
  Currency,
  PowerMethod,
  PurchaseItemArgs_Deserialize,
  RecordPurchaseArgs_Deserialize,
  Scale
} from '#lib/bindings.ts';
import * as m from '#lib/paraglide/messages.js';
import {
  catalogueArgs,
  catalogueExtrasFor,
  type CatalogueModel
} from '#lib/utils/catalogue-extras.ts';
import { exceedsTotal } from '#lib/utils/preorder.ts';
import { MAX_COUNT, purchaseDateSchema } from './common';

export const PURCHASE_KINDS = [
  'RAILWAY_MODEL',
  'DECODER',
  'PUBLICATION',
  'TRACK',
  'SCENERY',
  'SPARE_PART'
] as const satisfies PurchaseItemArgs_Deserialize['type'][];

export type PurchaseKind = (typeof PURCHASE_KINDS)[number];

/**
 * One product. The fields of every kind are always there, so that the inputs can be bound to
 * them; the kind tells which ones count.
 */
export interface PurchaseItemForm {
  uid: string;
  kind: PurchaseKind;
  /** Minor units: of one unit, or of one package of spare parts. A model can do without. */
  price: number | null;
  quantity: number | null;
  /** The product, unless it is a railway model */
  productId: string;
  /** Where tracks and scenery go: blank until it is chosen, null when there is no choice to make */
  inventoryId: string | null;
  manufacturerId: string;
  productCode: string;
  description: string;
  category: Category | '';
  epoch: string | null;
  /** Set by a catalogue lookup */
  catalogue: CatalogueModel | null;
  /** Those of the catalogue, when they differ from what the other models share */
  own: Pick<PurchaseForm, 'scale' | 'powerMethod'> | null;
  purchaseCondition: string | null;
  modelCondition: string | null;
  boxCondition: string | null;
  notes: string;
  /** A model that has not arrived yet: its price is the one to pay in the end */
  isPreorder: boolean;
  deposit: number | null;
  expectedDate: string | null;
}

export interface PurchaseForm {
  sellerId: string;
  purchaseDate: string;
  /** What all the items were paid in */
  currency: Currency;
  /** Shared by all the railway models */
  scale: Scale | '';
  powerMethod: PowerMethod | '';
  items: PurchaseItemForm[];
}

export function newPurchaseItem(kind: PurchaseKind = 'RAILWAY_MODEL'): PurchaseItemForm {
  return {
    uid: crypto.randomUUID(),
    kind,
    price: null,
    quantity: 1,
    productId: '',
    inventoryId: '',
    manufacturerId: '',
    productCode: '',
    description: '',
    category: '',
    epoch: null,
    catalogue: null,
    own: null,
    purchaseCondition: null,
    modelCondition: null,
    boxCondition: null,
    notes: '',
    isPreorder: false,
    deposit: null,
    expectedDate: null
  };
}

export function newPurchaseForm(
  defaults: Partial<Pick<PurchaseForm, 'currency' | 'scale' | 'powerMethod'>> = {}
): PurchaseForm {
  return {
    sellerId: '',
    purchaseDate: today(getLocalTimeZone()).toString(),
    currency: defaults.currency ?? 'EUR',
    scale: defaults.scale ?? '',
    powerMethod: defaults.powerMethod ?? '',
    items: [newPurchaseItem()]
  };
}

/** The scale and the power method of a model that differ from the shared ones */
export function ownScale(item: PurchaseItemForm): PurchaseItemForm['own'] {
  return catalogueExtrasFor(item) ? item.own : null;
}

/** Publications are bought one at a time, and so are models: each has its own place */
export function hasQuantity(kind: PurchaseKind): boolean {
  return kind !== 'RAILWAY_MODEL' && kind !== 'PUBLICATION';
}

export function needsInventory(kind: PurchaseKind): kind is 'TRACK' | 'SCENERY' {
  return kind === 'TRACK' || kind === 'SCENERY';
}

export function itemAmount({ kind, price, quantity }: PurchaseItemForm): number {
  // Also zero for a price that can't be read
  return (price || 0) * (hasQuantity(kind) ? (quantity ?? 0) : 1);
}

const isBlank = (text: string | null) => !text?.trim();

const purchaseItemSchema = z.custom<PurchaseItemForm>().superRefine((item, context) => {
  const issue = (field: keyof PurchaseItemForm, message: string) =>
    context.addIssue({ code: 'custom', path: [field], message });

  if (item.kind === 'RAILWAY_MODEL') {
    if (!item.manufacturerId) issue('manufacturerId', m.purchase_validation_manufacturer());
    if (isBlank(item.productCode)) issue('productCode', m.purchase_validation_product_code());
    if (item.productCode.trim().length > 20) {
      issue('productCode', m.purchase_validation_product_code_length());
    }
    if (isBlank(item.description)) issue('description', m.purchase_validation_description());
    if (!item.category) issue('category', m.purchase_validation_category());
    if (!item.epoch) issue('epoch', m.purchase_validation_epoch());
    if (item.price !== null && !(item.price >= 0)) {
      issue('price', m.track_purchase_validation_price());
    }
    if (item.isPreorder) {
      if (Number.isNaN(item.deposit)) issue('deposit', m.input_invalid_amount());
      if (exceedsTotal(item.deposit, item.price)) {
        issue('deposit', m.add_model_deposit_above_total());
      }
    }
    return;
  }
  if (!item.productId) issue('productId', m.track_purchase_validation_product());
  if (needsInventory(item.kind) && item.inventoryId === '') {
    issue('inventoryId', m.purchase_validation_inventory());
  }
  if (item.price === null || !(item.price > 0)) {
    issue('price', m.track_purchase_validation_price());
  }
  const { quantity } = item;
  if (
    hasQuantity(item.kind) &&
    !(quantity !== null && Number.isInteger(quantity) && quantity >= 1 && quantity <= MAX_COUNT)
  ) {
    issue('quantity', m.spare_parts_validation_count());
  }
});

export const purchaseSchema = z
  .object({
    sellerId: z.string(),
    purchaseDate: purchaseDateSchema,
    scale: z.string(),
    powerMethod: z.string(),
    items: z.array(purchaseItemSchema).min(1, { error: () => m.purchase_validation_empty_items() })
  })
  .superRefine(({ scale, powerMethod, items }, context) => {
    const issue = (field: string, message: string) =>
      context.addIssue({ code: 'custom', path: [field], message });
    if (items.some(({ kind }) => kind === 'RAILWAY_MODEL')) {
      if (!scale) issue('scale', m.purchase_validation_scale());
      if (!powerMethod) issue('powerMethod', m.purchase_validation_power_method());
    }
  });

/** The first message of every wrong field, by its path, such as `items.0.price` */
export type PurchaseErrors = Record<string, string | undefined>;

export function purchaseErrors(form: PurchaseForm): PurchaseErrors {
  const errors: PurchaseErrors = {};
  for (const { path, message } of purchaseSchema.safeParse(form).error?.issues ?? []) {
    errors[path.join('.')] ??= message;
  }
  return errors;
}

/** The inventory of an item, or the name for the one that is created when there is none yet */
function inventoryArgs({ inventoryId }: PurchaseItemForm, newInventoryName: string) {
  return inventoryId ? { inventoryId } : { inventoryId: null, newInventoryName };
}

function toItemArgs(
  item: PurchaseItemForm,
  { currency, scale, powerMethod }: PurchaseForm
): PurchaseItemArgs_Deserialize {
  const quantity = item.quantity ?? 0;
  const unitPrice = { amount: item.price ?? 0, currency };
  // Tracks and scenery keep the whole amount paid
  const total = { amount: itemAmount(item), currency };
  switch (item.kind) {
    case 'RAILWAY_MODEL':
      return {
        type: item.kind,
        railwayModel: {
          manufacturerId: item.manufacturerId,
          productCode: item.productCode.trim(),
          category: item.category,
          epoch: item.epoch ?? '',
          ...(ownScale(item) ?? { scale, powerMethod }),
          ...catalogueArgs(item)
        },
        // Zero means that the price is not known
        priceAmount: item.price ?? 0,
        priceCurrency: currency,
        purchaseCondition: item.purchaseCondition,
        modelCondition: item.modelCondition,
        boxCondition: item.boxCondition,
        notes: item.notes.trim() || null,
        preorder: item.isPreorder
          ? { depositAmount: item.deposit ?? 0, expectedDate: item.expectedDate }
          : null
      };
    case 'DECODER':
      return { type: item.kind, decoderId: item.productId, quantity, unitPrice };
    case 'PUBLICATION':
      return { type: item.kind, publicationId: item.productId, price: unitPrice };
    case 'TRACK':
      return {
        type: item.kind,
        ...inventoryArgs(item, m.track_default_inventory()),
        trackId: item.productId,
        quantity,
        price: total
      };
    case 'SCENERY':
      return {
        type: item.kind,
        ...inventoryArgs(item, m.scenery_default_inventory()),
        sceneryId: item.productId,
        quantity,
        price: total
      };
    case 'SPARE_PART':
      return { type: item.kind, spareProductId: item.productId, quantity, unitPrice };
  }
}

/** The arguments of a valid form */
export function toRecordPurchaseArgs(form: PurchaseForm): RecordPurchaseArgs_Deserialize {
  return {
    sellerId: form.sellerId || null,
    purchaseDate: form.purchaseDate,
    items: form.items.map((item) => toItemArgs(item, form))
  };
}
