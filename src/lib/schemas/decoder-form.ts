import { z } from 'zod';
import type { DccInterface, DecoderType, DigitalProtocol, NewDecoderArgs } from '#lib/bindings.ts';
import * as m from '#lib/paraglide/messages.js';

export interface DecoderForm {
  /** Empty until one is chosen, like the interface */
  manufacturerId: string;
  productCode: string;
  decoderType: DecoderType;
  protocol: DigitalProtocol;
  decoderInterface: DccInterface | '';
}

// Messages are functions, so that they follow the language in use when the form is checked
const decoderSchema = z.object({
  manufacturerId: z.string().min(1, { error: () => m.track_product_validation_manufacturer() }),
  productCode: z
    .string()
    .max(100)
    .regex(/[\p{L}\p{N}]/u, { error: () => m.track_product_validation_code() }),
  decoderInterface: z.string().min(1, { error: () => m.decoder_interface_required() })
});

export type DecoderFormErrors = Partial<Record<keyof DecoderForm, string>>;

export function decoderFormErrors(form: DecoderForm): DecoderFormErrors {
  const issues = decoderSchema.safeParse(form).error?.issues ?? [];
  const messageFor = (field: keyof DecoderForm) =>
    issues.find((issue) => issue.path[0] === field)?.message;
  return {
    manufacturerId: messageFor('manufacturerId'),
    productCode: messageFor('productCode'),
    decoderInterface: messageFor('decoderInterface')
  };
}

/** Null while the interface is missing */
export function toNewDecoderArgs(form: DecoderForm): NewDecoderArgs | null {
  const { decoderInterface, productCode, ...others } = form;
  if (!decoderInterface) return null;
  return { ...others, decoderInterface, productCode: productCode.trim() };
}
