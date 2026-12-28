/** One choice of a select */
export interface SelectOption {
  value: string;
  label: string;
  /** The legally registered company name (optional). */
  registeredCompanyName?: string | null;
  /** The ISO 3166-1 alpha-2 country code (optional). */
  countryCode?: string | null;
  /** Marked with a heart (optional). */
  isFavourite?: boolean;
  /** The heading above the options that share it, which must be next to each other (optional). */
  group?: string;
}
