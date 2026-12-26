import { z } from 'zod';
import * as m from '#lib/paraglide/messages.js';

/** Built when the form is created: the messages follow the language in use */
export function trackedPriceSchema() {
  return z.object({
    sellerId: z.string().min(1, m.wishlist_price_validation_seller()),
    /** Minor units */
    price: z
      .number()
      .nullable()
      .refine((price) => price !== null && price > 0, m.track_purchase_validation_price()),
    observedOn: z.string().regex(/^\d{4}-\d{2}-\d{2}$/, m.wishlist_price_validation_date())
  });
}

export type TrackedPriceForm = z.infer<ReturnType<typeof trackedPriceSchema>>;
