import { z } from 'zod';
import * as m from '#lib/paraglide/messages.js';
import { powerMethodSchema, scaleSchema } from './railway-model';
import { currencySchema, languageSchema, measureUnitSchema, appThemeSchema } from './common';

/** Tells whether models can be looked up below the given address, as the backend does. */
function isCatalogueUrl(value: string): boolean {
  if (!URL.canParse(value)) return false;
  const url = new URL(value);
  return (
    /^https?:\/\//i.test(value) &&
    !url.username &&
    !url.password &&
    !value.includes('?') &&
    !value.includes('#')
  );
}

/**
 * Settings Form Schema
 * Validates user settings form
 */
export const settingsSchema = z.object({
  currency: currencySchema,
  measureUnit: measureUnitSchema,
  theme: appThemeSchema,
  favouriteScale: scaleSchema,
  powerMethod: powerMethodSchema,
  language: languageSchema,
  catalogueBaseUrl: z
    .string()
    .trim()
    .max(500, { error: () => m.settings_catalogue_url_invalid() })
    .refine(isCatalogueUrl, { error: () => m.settings_catalogue_url_invalid() }),
  developerMode: z.boolean()
});

export type SettingsFormData = z.infer<typeof settingsSchema>;
