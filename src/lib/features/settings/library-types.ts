import type { FormSeller } from '#lib/services/sellerAdapter.ts';

export type LibraryTab = 'manufacturers' | 'railwayCompanies' | 'sellers';

/** A manufacturer, a railway company or a seller */
export interface LibraryEntityRow {
  id: string;
  name: string;
  countryCode: string | null;
  websiteUrl?: string | null;
  usageCount: number;
  isSystemSeeded: boolean;
  isFavourite?: boolean;
  /** False when it can't be merged into another one, as for the railway companies */
  isMergeable?: boolean;
  /** All stored values of a seller, so an edit can keep the ones its form doesn't show. */
  seller?: FormSeller;
}
