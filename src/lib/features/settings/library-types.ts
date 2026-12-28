import type { FormSeller } from '#lib/services/sellerAdapter.ts';

export type LibraryTab = 'manufacturers' | 'sellers';

/** A manufacturer or a seller */
export interface LibraryEntityRow {
  id: string;
  name: string;
  countryCode: string | null;
  websiteUrl?: string | null;
  usageCount: number;
  isSystemSeeded: boolean;
  /** Only sellers can be favourites. */
  isFavourite?: boolean;
  /** All stored values of a seller, so an edit can keep the ones its form doesn't show. */
  seller?: FormSeller;
}
