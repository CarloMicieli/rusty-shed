/** One choice of a select */
export interface SelectOption {
  value: string;
  label: string;
  /** Tells apart the options with the same label; shown next to it and searched too (optional). */
  detail?: string;
  /** The legally registered company name (optional). */
  registeredCompanyName?: string | null;
  /** The ISO 3166-1 alpha-2 country code (optional). */
  countryCode?: string | null;
  /** Marked with a heart (optional). */
  isFavourite?: boolean;
  /** The heading above the options that share it, which must be next to each other (optional). */
  group?: string;
}

/** Creates an option from its name. A refusal says why. */
export type CreateOption = (
  name: string
) => Promise<{ ok: true; value: string } | { ok: false; message: string }>;
