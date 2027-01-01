import { z } from 'zod';
import * as m from '#lib/paraglide/messages.js';
import { wishlistPrioritySchema } from './common';
import { scaleSchema, powerMethodSchema, categorySchema } from './railway-model';

// ---------------------------------------------------------------------------
// Helper: nullable field that is required on submit.
// ---------------------------------------------------------------------------
const nullableRequired = (message: () => string) =>
  z
    .string()
    .nullable()
    .refine((v): v is string => v !== null && v.trim().length > 0, { error: message });

// ---------------------------------------------------------------------------
// Wishlist item form schema
// ---------------------------------------------------------------------------

export const wishlistFormSchema = z
  .object({
    wishlistId: z.string().default(''),
    newListName: z.string().default(''),
    manufacturerId: nullableRequired(() => m.wishlist_modal_missing_manufacturer()),
    productCode: z.string().min(1, { error: () => m.wishlist_modal_missing_product_code() }),
    description: z.string().min(1, { error: () => m.wishlist_modal_missing_description() }),
    category: categorySchema
      .nullable()
      .default(null)
      .refine((category) => category !== null, { error: () => m.add_model_validation_category() }),
    scale: z.union([scaleSchema, z.literal('')]).default(''),
    powerMethod: z.union([powerMethodSchema, z.literal('')]).default(''),
    epoch: nullableRequired(() => m.add_model_validation_epoch()),
    priority: wishlistPrioritySchema.default('NORMAL'),
    desiredPrice: z
      .number()
      .positive({ error: () => m.wishlist_modal_invalid_price() })
      .nullable()
      .default(null)
  })
  .refine(({ wishlistId, newListName }) => wishlistId !== '' || newListName.trim() !== '', {
    path: ['wishlistId'],
    error: () => m.wishlist_modal_select_list_error(),
    // Zod skips it otherwise while another field is wrong
    when: () => true
  });

export type WishlistFormData = z.infer<typeof wishlistFormSchema>;

/** What the form holds while it is being filled in, when a required choice can still be missing */
export type WishlistFormValues = Required<z.input<typeof wishlistFormSchema>>;
