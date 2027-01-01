import { describe, expect, it } from 'vitest';
import { sortedBy, toggledSort } from '#lib/utils/sorting.ts';

describe('toggledSort', () => {
  it('sorts by a new column in ascending order, and then reverses it', () => {
    const first = toggledSort(null, 'name');
    expect(first).toEqual({ key: 'name', descending: false });

    const second = toggledSort(first, 'name');
    expect(second).toEqual({ key: 'name', descending: true });
    expect(toggledSort(second, 'name')).toEqual(first);
    expect(toggledSort<string>(second, 'price')).toEqual({ key: 'price', descending: false });
  });
});

describe('sortedBy', () => {
  const sorted = (values: (string | number | null)[], descending = false) =>
    sortedBy(
      values.map((value, index) => ({ value, name: String(index) })),
      descending,
      ({ value }) => value,
      ({ name }) => name
    ).map(({ value }) => value);

  it('compares the numbers inside a text by their value', () => {
    expect(sorted(['E 10', 'e 9', 'E 100'])).toEqual(['e 9', 'E 10', 'E 100']);
  });

  it('compares numbers, also negative ones', () => {
    expect(sorted([100, -5, 20])).toEqual([-5, 20, 100]);
  });

  it('keeps what has no value last in either direction', () => {
    expect(sorted([null, 'b', '', 'a'])).toEqual(['a', 'b', null, '']);
    expect(sorted([null, 'b', '', 'a'], true)).toEqual(['b', 'a', null, '']);
  });

  it('sorts equal ones by name in either direction, without changing the list', () => {
    const items = [
      { scale: 'H0', name: 'B' },
      { scale: 'H0', name: 'A' }
    ];
    for (const descending of [false, true]) {
      const names = sortedBy(
        items,
        descending,
        ({ scale }) => scale,
        ({ name }) => name
      ).map(({ name }) => name);
      expect(names).toEqual(['A', 'B']);
    }
    expect(items[0].name).toBe('B');
  });
});
