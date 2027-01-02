import { z } from 'zod';
import * as m from '#lib/paraglide/messages.js';
import type { NewPrototype, PurchaseFormState } from '../types/AddModelFormTypes';
import type { CatalogueExtras } from '#lib/utils/catalogue-extras.ts';
import type { RollingStockCategory, RollingStockDetails_Serialize } from '#lib/bindings.ts';
import {
  currencySchema,
  purchaseConditionSchema,
  modelConditionSchema,
  boxConditionSchema
} from '#lib/schemas/common.ts';
import { exceedsTotal } from '#lib/utils/preorder.ts';
import { serviceLevelSchema } from '#lib/schemas/railway-model.ts';

// ---------------------------------------------------------------------------
// Helper: nullable field that is required on submit.
// Accepts `string | null` from the form state; fails when null or empty.
// ---------------------------------------------------------------------------
const nullableRequired = (message: () => string) =>
  z
    .string()
    .nullable()
    .refine((v) => v !== null && v.trim().length > 0, { error: message });

// ---------------------------------------------------------------------------
// Rolling stock entry inside the Add Collection form
// ---------------------------------------------------------------------------

export const rollingStockEntrySchema = z
  .object({
    uid: z.string(),
    prototypeId: z.string().nullable().default(null),
    newPrototype: z.custom<NewPrototype>().nullable().default(null),
    category: z.custom<RollingStockCategory>().nullable().default(null),
    liveryId: z.string().nullable().default(null),
    newLivery: z.string().nullable().default(null),
    type: z.string().default(''),
    serviceLevel: z.union([serviceLevelSchema, z.literal('')]).default(''),
    friendlyName: z.string().default(''),
    roadNumber: z.string().default(''),
    // Passed through as received: the backend checks it when saving
    details: z.custom<RollingStockDetails_Serialize>().nullable().default(null)
  })
  .refine((entry) => !!entry.prototypeId || !!entry.newPrototype, {
    path: ['prototypeId'],
    error: () => m.prototypes_validation_required()
  })
  // A prototype of the library has them already
  .refine((entry) => !!entry.prototypeId || !entry.newPrototype || !!entry.category, {
    path: ['category'],
    error: () => m.add_model_validation_rs_category()
  })
  .refine((entry) => !!entry.prototypeId || entry.category !== 'LOCOMOTIVE' || !!entry.type, {
    path: ['type'],
    error: () => m.add_model_validation_rs_locomotive_type()
  });

// ---------------------------------------------------------------------------
// Optional purchase section (all fields optional)
// ---------------------------------------------------------------------------

/**
 * Whether the deposit of a pre-order is higher than its total price. As in the backend, a total
 * of zero is not known, and amounts in different currencies can't be compared.
 */
export function isDepositAboveTotal(
  purchase: Pick<
    PurchaseFormState,
    | 'purchaseType'
    | 'priceCurrency'
    | 'depositAmount'
    | 'depositCurrency'
    | 'preorderTotalAmount'
    | 'preorderTotalCurrency'
  >
): boolean {
  const { purchaseType, priceCurrency, depositAmount, preorderTotalAmount } = purchase;
  if (purchaseType !== 'PREORDER') return false;
  const depositCurrency = purchase.depositCurrency ?? priceCurrency;
  const totalCurrency = purchase.preorderTotalCurrency ?? priceCurrency;
  return depositCurrency === totalCurrency && exceedsTotal(depositAmount, preorderTotalAmount);
}

const purchaseFields = z.object({
  sellerId: z.string().nullable().default(null),
  priceAmount: z.number().nullable().default(null),
  priceCurrency: currencySchema.default('EUR'),
  purchaseCondition: purchaseConditionSchema.nullable().default(null),
  modelCondition: modelConditionSchema.nullable().default(null),
  boxCondition: boxConditionSchema.nullable().default(null),
  notes: z.string().default(''),
  purchaseDate: z.string().default(''),
  purchaseType: z.enum(['STANDARD', 'PREORDER']).default('STANDARD'),
  depositAmount: z.number().nullable().default(null),
  depositCurrency: currencySchema.nullable().default(null),
  preorderTotalAmount: z.number().nullable().default(null),
  preorderTotalCurrency: currencySchema.nullable().default(null),
  expectedDate: z.string().nullable().default(null)
});

const purchaseSchema = purchaseFields.refine((purchase) => !isDepositAboveTotal(purchase), {
  path: ['depositAmount'],
  error: () => m.add_model_deposit_above_total()
});

// ---------------------------------------------------------------------------
// Top-level schema for the Add Collection Item drawer
// ---------------------------------------------------------------------------

export const addCollectionSchema = z.object({
  manufacturerId: nullableRequired(() => m.add_model_validation_manufacturer()),
  productCode: z.string().min(1, { error: () => m.add_model_validation_product_code() }),
  description: z
    .string()
    .min(1, { error: () => m.add_model_validation_description() })
    .max(500, { error: () => m.add_model_validation_description_length() }),
  category: nullableRequired(() => m.add_model_validation_category()),
  scale: nullableRequired(() => m.add_model_validation_scale()),
  powerMethod: nullableRequired(() => m.add_model_validation_power()),
  epoch: nullableRequired(() => m.add_model_validation_epoch()),
  rollingStocks: z.array(rollingStockEntrySchema),
  catalogue: z.custom<CatalogueExtras>().nullable().default(null),
  purchase: purchaseSchema
});

export type AddCollectionFormData = z.infer<typeof addCollectionSchema>;
