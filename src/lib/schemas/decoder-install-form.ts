import { z } from 'zod';
import * as m from '#lib/paraglide/messages.js';

// Messages are functions, so that they follow the language in use when the form is checked
const addressRange = { error: () => m.dcc_management_address_range() };

export const decoderInstallSchema = z.object({
  vehicleId: z.string({ error: () => m.dcc_management_validation_rolling_stock() }),
  decoderId: z.string({ error: () => m.dcc_management_validation_decoder() }),
  address: z.number(addressRange).int(addressRange).min(1, addressRange).max(9999, addressRange)
});

/** For a vehicle that came with a decoder, which the user may not know */
export const factoryDecoderSchema = decoderInstallSchema.extend({
  decoderId: z.string().nullable()
});

/** For a vehicle that has an address, which can be cleared */
export function withOptionalAddress<
  T extends typeof decoderInstallSchema | typeof factoryDecoderSchema
>(schema: T) {
  return schema.extend({ address: decoderInstallSchema.shape.address.nullable() });
}

export type DecoderInstallFormData = z.infer<typeof decoderInstallSchema>;
