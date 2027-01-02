import type { FilterGroup } from '#lib/utils/filter-groups.ts';

/** Something the items of a list can be filtered by */
export interface Facet<T> {
  id: string;
  /** A function, as the language may change */
  title: () => string;
  valueOf: (item: T) => string | null;
  /** The value itself when missing */
  label?: (value: string) => string;
  /** What to call a selected value on its own; the label when missing */
  chip?: (value: string) => string;
  /** The order of the options, as a function when it depends on the language; by label when missing */
  order?: readonly string[] | (() => readonly string[]);
  /** Turns the order by label around, such as for years with the newest first */
  descending?: boolean;
}

// Numeric, so that E.9 comes before E.10
const collator = new Intl.Collator(undefined, { sensitivity: 'base', numeric: true });

/**
 * What is selected in the filters of a list.
 *
 * An item matches when it has one of the selected values of every filter in use. Only the values
 * found in the list are offered, and one that is no longer there doesn't count.
 */
export class FacetFilters<T> {
  readonly #items: () => T[];
  readonly #facets: readonly Facet<T>[];
  #selected = $state.raw<Readonly<Record<string, readonly string[]>>>({});

  constructor(items: () => T[], facets: readonly Facet<T>[]) {
    this.#items = items;
    this.#facets = facets;
  }

  /** The filters with something to choose */
  readonly groups: FilterGroup[] = $derived.by(() =>
    this.#facets
      .map((facet) => ({
        id: facet.id,
        title: facet.title(),
        options: this.#valuesOf(facet).map((value) => ({
          value,
          label: facet.label?.(value) ?? value,
          chip: facet.chip?.(value),
          selected: this.#selected[facet.id]?.includes(value) ?? false,
          onSelect: () => this.toggle(facet.id, value)
        }))
      }))
      .filter((group) => group.options.length > 0)
  );

  #active = $derived.by(() =>
    this.#facets.flatMap((facet) => {
      const options = this.groups.find((group) => group.id === facet.id)?.options ?? [];
      const values = options.filter((option) => option.selected).map((option) => option.value);
      return values.length > 0 ? [{ facet, values }] : [];
    })
  );

  get isActive(): boolean {
    return this.#active.length > 0;
  }

  matches(item: T): boolean {
    return this.#active.every(({ facet, values }) => {
      const value = facet.valueOf(item);
      return value !== null && values.includes(value);
    });
  }

  toggle(facetId: string, value: string): void {
    const values = this.#selected[facetId] ?? [];
    this.#selected = {
      ...this.#selected,
      [facetId]: values.includes(value)
        ? values.filter((other) => other !== value)
        : [...values, value]
    };
  }

  clear(): void {
    this.#selected = {};
  }

  #valuesOf({ valueOf, label, order, descending }: Facet<T>): string[] {
    const found = this.#items()
      .map(valueOf)
      .filter((value) => value !== null)
      .filter((value, index, all) => all.indexOf(value) === index);
    const name = (value: string) => label?.(value) ?? value;
    if (order) {
      const ordered = typeof order === 'function' ? order() : order;
      return ordered.filter((value) => found.includes(value));
    }
    const direction = descending ? -1 : 1;
    return found.sort((a, b) => direction * collator.compare(name(a), name(b)));
  }
}
