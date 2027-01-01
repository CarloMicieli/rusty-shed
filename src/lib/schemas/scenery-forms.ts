import { currencySchema, MAX_COUNT, purchaseDateSchema } from './common';
import { z } from 'zod';
import type {
  Language,
  SceneryCategory,
  SceneryProduct,
  SceneryProductArgs,
  SceneryScale
} from '#lib/bindings.ts';
import * as m from '#lib/paraglide/messages.js';
import { SCALES } from '#lib/utils/enum-options.ts';

/** The languages a product can be described in, in the order of the form */
export const SCENERY_LANGUAGES = ['en', 'it', 'de', 'fr'] as const satisfies Language[];

const SCENERY_SCALES = ['NEUTRAL', ...SCALES] as SceneryScale[];

const MAX_SIZE = 2_147_483_647;

// Schemas are built when a form is created: their messages follow the language in use.
// They leave the text as typed, since the form takes over what they return while typing.

/** @param shownLanguage The language that gets the error when no text is given at all */
export function sceneryProductSchema(shownLanguage: Language) {
  const size = z
    .number(m.scenery_validation_dimension())
    .int(m.scenery_validation_dimension())
    .positive(m.scenery_validation_dimension())
    .max(MAX_SIZE, m.scenery_validation_dimension())
    .nullable()
    .default(null);
  const text = z.object({
    description: z.string().default(''),
    details: z.string().default('')
  });

  return z.object({
    manufacturerId: z.string().min(1, m.track_product_validation_manufacturer()),
    productCode: z.string().regex(/\S/, m.track_product_validation_code()),
    /** Blank without one */
    category: z.string().default(''),
    scale: z.string().refine((scale) => SCENERY_SCALES.includes(scale as SceneryScale), {
      message: m.scenery_validation_scale()
    }),
    lengthMm: size,
    widthMm: size,
    heightMm: size,
    deliveryDate: z
      .string()
      .regex(
        /^\s*([1-9]\d{3}(\/(0[1-9]|1[0-2]|Q[1-4]))?)?\s*$/,
        m.scenery_validation_delivery_date()
      )
      .default(''),
    translations: z
      .object({ en: text, it: text, de: text, fr: text })
      .superRefine((texts, context) => {
        const missing = (language: Language) =>
          context.addIssue({
            code: 'custom',
            path: [language, 'description'],
            message: m.scenery_validation_description()
          });
        const written = SCENERY_LANGUAGES.filter(
          (language) => texts[language].description.trim() || texts[language].details.trim()
        );
        if (written.length === 0) missing(shownLanguage);
        for (const language of written) {
          if (!texts[language].description.trim()) missing(language);
        }
      })
  });
}

export type SceneryProductForm = z.infer<ReturnType<typeof sceneryProductSchema>>;

/** @param favouriteScale What a new product starts with */
export function sceneryProductForm(
  product: SceneryProduct | null,
  favouriteScale = ''
): SceneryProductForm {
  const text = (lang: Language) => {
    const translation = product?.translations.find((other) => other.lang === lang);
    return {
      description: translation?.description ?? '',
      details: translation?.details ?? ''
    };
  };
  return {
    manufacturerId: product?.manufacturerId ?? '',
    productCode: product?.productCode ?? '',
    category: product?.category ?? '',
    scale: product?.scale ?? favouriteScale,
    lengthMm: product?.lengthMm ?? null,
    widthMm: product?.widthMm ?? null,
    heightMm: product?.heightMm ?? null,
    deliveryDate: product?.deliveryDate ?? '',
    translations: { en: text('en'), it: text('it'), de: text('de'), fr: text('fr') }
  };
}

/** Languages left blank are not sent, which removes the texts they had */
export function toSceneryProductArgs(form: SceneryProductForm): SceneryProductArgs {
  return {
    manufacturerId: form.manufacturerId,
    productCode: form.productCode.trim(),
    category: (form.category || null) as SceneryCategory | null,
    scale: form.scale as SceneryScale,
    lengthMm: form.lengthMm,
    widthMm: form.widthMm,
    heightMm: form.heightMm,
    deliveryDate: form.deliveryDate.trim() || null,
    translations: SCENERY_LANGUAGES.filter((lang) =>
      form.translations[lang].description.trim()
    ).map((lang) => ({
      lang,
      description: form.translations[lang].description.trim(),
      details: form.translations[lang].details.trim() || null
    }))
  };
}

export function sceneryPurchaseSchema() {
  return z.object({
    sceneryId: z.string().min(1, m.track_purchase_validation_product()),
    quantity: z
      .number(m.scenery_validation_quantity())
      .int(m.scenery_validation_quantity())
      .positive(m.scenery_validation_quantity())
      .max(MAX_COUNT, m.spare_parts_validation_count())
      .nullable()
      .refine((quantity) => quantity !== null, m.scenery_validation_quantity()),
    /** Minor units: of one unit when adding, of the whole purchase when editing */
    price: z
      .number()
      .nullable()
      .refine((price) => price !== null && price > 0, m.track_purchase_validation_price()),
    currency: currencySchema,
    sellerId: z.string().default(''),
    purchaseDate: purchaseDateSchema
  });
}

export type SceneryPurchaseForm = z.infer<ReturnType<typeof sceneryPurchaseSchema>>;
