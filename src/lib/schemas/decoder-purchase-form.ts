import { z } from 'zod';
import * as m from '$lib/paraglide/messages.js';
import { MAX_COUNT } from './common';

// Messages are functions, so that they follow the language in use when the form is checked
const quantity = { error: () => m.track_purchase_validation_quantity() };
const unitPrice = { error: () => m.track_purchase_validation_price() };

export const decoderPurchaseSchema = z.object({
  decoderId: z.string().min(1, { error: () => m.dcc_management_validation_decoder() }),
  quantity: z
    .number(quantity)
    .int(quantity)
    .positive(quantity)
    .max(MAX_COUNT, { error: () => m.spare_parts_validation_count() }),
  /** Minor units, for each decoder */
  unitPrice: z.number(unitPrice).int(unitPrice).positive(unitPrice),
  sellerId: z.string().min(1, { error: () => m.decoder_purchase_validation_seller() }),
  purchaseDate: z
    .string()
    .regex(/^\d{4}-\d{2}-\d{2}$/, { error: () => m.scenery_validation_date() })
});

export type DecoderPurchaseFormData = z.infer<typeof decoderPurchaseSchema>;
