import type { Language, LocalizedText, LocalizedText_Serialize } from '#lib/bindings.ts';
import * as m from '#lib/paraglide/messages.js';

export const LANGUAGES = ['en', 'it', 'de', 'fr'] as const satisfies readonly Language[];

/** The longest description a model can have, in characters */
export const MAX_DESCRIPTION_LENGTH = 500;

export function isDescriptionTooLong(text: string): boolean {
  return [...text.trim()].length > MAX_DESCRIPTION_LENGTH;
}

export function languageName(language: Language): string {
  switch (language) {
    case 'en':
      return m.language_name_en();
    case 'it':
      return m.language_name_it();
    case 'de':
      return m.language_name_de();
    case 'fr':
      return m.language_name_fr();
  }
}

export function localizedText(text?: LocalizedText | null): LocalizedText_Serialize {
  return {
    en: text?.en ?? null,
    it: text?.it ?? null,
    de: text?.de ?? null,
    fr: text?.fr ?? null
  };
}

/** A text to look at while writing the one in another language */
export interface ReferenceText {
  lang: Language;
  text: string;
}
