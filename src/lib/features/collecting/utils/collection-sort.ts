import type { CollectionItemView } from '#lib/bindings.ts';
import * as m from '#lib/paraglide/messages.js';
import { categoryLabel } from '#lib/utils/enum-options.ts';
import { sortedBy, type Sort } from '#lib/utils/sorting.ts';
import { itemCompanies, itemStatusLabel } from './item-status';

/** The columns of the table */
export type CollectionSortKey =
  'model' | 'category' | 'company' | 'epoch' | 'scale' | 'addedDate' | 'status';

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
