import { currencySchema, MAX_COUNT, purchaseDateSchema } from './common';
import { z } from 'zod';
import type {
  SparePartType,
  SpareProductArgs,
  SpareProductView,
  SparePurchaseArgs
} from '#lib/bindings.ts';
import * as m from '#lib/paraglide/messages.js';

export function isSparePartCount(value: number | null): value is number {
  return value !== null && Number.isInteger(value) && value >= 1 && value <= MAX_COUNT;
}

// Schemas are built when a form is created: their messages follow the language in use

/** A number of packages or pieces; empty while it is being typed */
const count = () =>
  z
    .number(m.spare_parts_validation_count())
    .nullable()
    .refine((value): boolean => isSparePartCount(value), m.spare_parts_validation_count());

export function spareProductSchema() {
  return z.object({
    name: z
      .string()
      .regex(/\S/, m.spare_parts_validation_name())
      .max(200, m.spare_parts_validation_name_length()),
    manufacturerId: z.string().min(1, m.track_product_validation_manufacturer()),
    productCode: z.string().trim().max(20, m.purchase_validation_product_code_length()).default(''),
    description: z.string().max(2000, m.spare_parts_validation_description_length()).default(''),
    partType: z.string().min(1),
    packageSize: count()
  });
}

export type SpareProductForm = z.infer<ReturnType<typeof spareProductSchema>>;

export function spareProductForm(product: SpareProductView | null): SpareProductForm {
  return {
    name: product?.name ?? '',
    manufacturerId: product?.manufacturerId ?? '',
    productCode: product?.productCode ?? '',
    description: product?.description ?? '',
    partType: product?.partType ?? ('COUPLERS' satisfies SparePartType),
    packageSize: product?.packageSize ?? null
  };
}

/** The arguments of a valid form; null while a number is missing */
export function toSpareProductArgs(form: SpareProductForm): SpareProductArgs | null {
  if (form.packageSize === null) return null;
  return {
    name: form.name.trim(),
    manufacturerId: form.manufacturerId,
    productCode: form.productCode.trim() || null,
    description: form.description.trim() || null,
    partType: form.partType as SparePartType,
    packageSize: form.packageSize
  };
}

export function sparePurchaseSchema() {
  return z.object({
    spareProductId: z.string().min(1, m.track_purchase_validation_product()),
    /** Number of packages */
    quantity: count(),
    /** Price of one package, in minor units */
    unitPrice: z
      .number()
      .nullable()
      .refine((price) => price !== null && price > 0, m.track_purchase_validation_price()),
    currency: currencySchema,
    /** Empty when it is not known */
    sellerId: z.string(),
    purchaseDate: purchaseDateSchema
  });
}

export type SparePurchaseForm = z.infer<ReturnType<typeof sparePurchaseSchema>>;

/** The arguments of a valid form; null while a number is missing */
export function toSparePurchaseArgs(form: SparePurchaseForm): SparePurchaseArgs | null {
  if (form.quantity === null || form.unitPrice === null) return null;
  return {
    sellerId: form.sellerId || null,
    quantity: form.quantity,
    unitPrice: { amount: form.unitPrice, currency: form.currency },
    purchaseDate: form.purchaseDate
  };
}
