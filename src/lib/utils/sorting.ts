/** The column that a list is sorted by, and its direction */
export interface Sort<K extends string> {
  key: K;
  descending: boolean;
}

type SortValue = string | number | null | undefined;

// Numeric, so that road number 9 comes before 10
const collator = new Intl.Collator(undefined, { sensitivity: 'base', numeric: true });

/** What pressing the header of a column does: sort by it, or reverse it when it is in use */
export function toggledSort<K extends string>(sort: Sort<K> | null, key: K): Sort<K> {
  return { key, descending: sort?.key === key && !sort.descending };
}

const isMissing = (value: SortValue): value is null | undefined | '' =>
  value === null || value === undefined || value === '';

function compare(left: string | number, right: string | number): number {
  return typeof left === 'number' && typeof right === 'number'
    ? left - right
    : collator.compare(String(left), String(right));
}

/**
 * Sorts a copy of the items. Those without a value go last in either direction, and equal ones
 * are sorted by name.
 */
export function sortedBy<T>(
  items: T[],
  descending: boolean,
  valueOf: (item: T) => SortValue,
  nameOf: (item: T) => string
): T[] {
  const direction = descending ? -1 : 1;
  return items
    .map((item) => ({ item, value: valueOf(item) }))
    .sort((a, b) => {
      if (!isMissing(a.value) && !isMissing(b.value)) {
        const order = compare(a.value, b.value);
        if (order !== 0) return order * direction;
      } else if (isMissing(a.value) !== isMissing(b.value)) {
        return isMissing(a.value) ? 1 : -1;
      }
      return collator.compare(nameOf(a.item), nameOf(b.item));
    })
    .map(({ item }) => item);
}
