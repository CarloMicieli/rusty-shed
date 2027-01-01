import type { CollectionItemView } from '#lib/bindings.ts';
import * as m from '#lib/paraglide/messages.js';
import { categoryLabel } from '#lib/utils/enum-options.ts';
import { sortedBy, type Sort } from '#lib/utils/sorting.ts';
import { extractPurchasePrice } from './cardDataMapper';
import { itemCompanies, itemStatusLabel } from './item-status';

/** In the order of the menu that chooses one */
export const COLLECTION_SORT_KEYS = [
  'addedDate',
  'model',
  'category',
  'company',
  'epoch',
  'scale',
  'price',
  'status'
] as const;

export type CollectionSortKey = (typeof COLLECTION_SORT_KEYS)[number];

export type CollectionSort = Sort<CollectionSortKey>;

export function collectionSortLabel(key: CollectionSortKey): string {
  switch (key) {
    case 'addedDate':
      return m.collection_table_added_date();
    case 'model':
      return m.collection_table_model();
    case 'category':
      return m.depot_category();
    case 'company':
      return m.collection_table_company();
    case 'epoch':
      return m.depot_era();
    case 'scale':
      return m.depot_scale();
    case 'price':
      return m.collection_item_price();
    case 'status':
      return m.collection_filter_status();
  }
}

function sortValue(item: CollectionItemView, key: CollectionSortKey): string | number | null {
  switch (key) {
    case 'addedDate':
      return item.addedDate;
    case 'model':
      return item.railwayModel.description;
    case 'category':
      return categoryLabel(item.railwayModel.category);
    case 'company':
      return itemCompanies(item);
    case 'epoch':
      return item.railwayModel.epoch;
    case 'scale':
      return item.railwayModel.scale;
    case 'price':
      // Prices in other currencies compare by what they are worth in the one of the user
      return (item.conversion?.value ?? extractPurchasePrice(item.purchaseInfo))?.amount ?? null;
    case 'status':
      return itemStatusLabel(item);
  }
}

/** Without a sort, the items keep the order in which they were recorded */
export function sortCollection(
  items: CollectionItemView[],
  sort: CollectionSort | null
): CollectionItemView[] {
  if (!sort) return items;
  return sortedBy(
    items,
    sort.descending,
    (item) => sortValue(item, sort.key),
    (item) => item.railwayModel.description
  );
}
