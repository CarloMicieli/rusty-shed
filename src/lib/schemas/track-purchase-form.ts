import { z } from 'zod';
import * as m from '#lib/paraglide/messages.js';
import { currencySchema, isPastOrToday, MAX_COUNT } from './common';

// ---------------------------------------------------------------------------
// Track purchase form schema
// ---------------------------------------------------------------------------

export const trackPurchaseSchema = z.object({
  selectedProductId: z.string().min(1, { error: () => m.track_purchase_validation_product() }),
  quantity: z
    .number()
    .nullable()
    .refine((v) => v !== null && v >= 1, { error: () => m.track_purchase_validation_quantity() })
    .refine((v) => v === null || v < 1 || (Number.isInteger(v) && v <= MAX_COUNT), {
      error: () => m.spare_parts_validation_count()
    }),
  priceAmount: z
    .number({ error: () => m.track_purchase_validation_price() })
    .nullable()
    .refine((v) => v !== null && v > 0, { error: () => m.track_purchase_validation_price() }),
  priceCurrency: currencySchema.default('EUR'),
  selectedSellerId: z.string().default(''),
  purchaseDate: z
    .string()
    .refine(isPastOrToday, { error: () => m.purchase_validation_future_date() })
    .default('')
});

export type TrackPurchaseFormData = z.infer<typeof trackPurchaseSchema>;
