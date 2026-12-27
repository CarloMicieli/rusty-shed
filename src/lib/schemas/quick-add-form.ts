import * as m from '#lib/paraglide/messages.js';
import { z } from 'zod';
import { isCountryCode } from '#lib/utils/countries.ts';

export const quickAddFormSchema = z.object({
  name: z
    .string()
    .trim()
    .min(1, { error: () => m.quick_add_name_required() }),
  websiteUrl: z
    .string()
    .url({ error: () => m.seller_form_validation_website_invalid() })
    .optional()
    .or(z.literal('')),
  countryCode: z
    .string()
    .trim()
    .refine((code) => code === '' || isCountryCode(code), {
      error: () => m.quick_add_country_unknown()
    })
    .optional()
});

export type QuickAddFormValues = z.infer<typeof quickAddFormSchema>;
