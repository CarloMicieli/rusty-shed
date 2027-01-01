import * as m from '#lib/paraglide/messages.js';
import type { FilterGroup } from '#lib/utils/filter-groups.ts';

interface Categories<T, C extends string> {
  /** Every category, in the order of the chips */
  values: readonly C[];
  valueOf: (item: T) => C;
  label: (category: C) => string;
}

/**
 * The categories selected in the chips above a list.
 *
 * Only those found in the list are offered, and one that is no longer there doesn't count.
 */
export class CategoryFilter<T, C extends string> {
  readonly #items: () => T[];
  readonly #matching: () => T[];
  readonly #categories: Categories<T, C>;
  #selected = $state.raw<readonly C[]>([]);

  /** `matching` are the items that pass the search and the other filters, to count them */
  constructor(items: () => T[], matching: () => T[], categories: Categories<T, C>) {
    this.#items = items;
    this.#matching = matching;
    this.#categories = categories;
  }

  #offered = $derived.by(() => {
    const { values, valueOf } = this.#categories;
    return values.filter((category) => this.#items().some((item) => valueOf(item) === category));
  });

  #active = $derived.by(() =>
    this.#offered.filter((category) => this.#selected.includes(category))
  );

  /** The chips, with how many items each category would show */
  readonly group: FilterGroup = $derived.by(() => {
    const { valueOf, label } = this.#categories;
    return {
      id: 'categories',
      title: m.controlpanel_section_categories(),
      options: this.#offered.map((category) => ({
        value: category,
        label: label(category),
        count: this.#matching().filter((item) => valueOf(item) === category).length,
        selected: this.#active.includes(category),
        onSelect: () => this.toggle(category)
      }))
    };
  });

  get isActive(): boolean {
    return this.#active.length > 0;
  }

  matches(item: T): boolean {
    return !this.isActive || this.#active.includes(this.#categories.valueOf(item));
  }

  toggle(category: C): void {
    this.#selected = this.#selected.includes(category)
      ? this.#selected.filter((other) => other !== category)
      : [...this.#selected, category];
  }

  clear(): void {
    this.#selected = [];
  }
}
