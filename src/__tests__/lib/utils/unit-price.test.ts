import { describe, expect, it } from 'vitest';
import { totalPriceOf, unitPriceOf } from '#lib/utils/unit-price.ts';

describe('unit price', () => {
  // Three for 10.00
  const paid = { quantity: 3, total: 1000 };

  it('is rounded when the total is not a multiple of the quantity', () => {
    expect(unitPriceOf(paid)).toBe(333);
    expect(unitPriceOf({ quantity: 4, total: 1000 })).toBe(250);
  });

  it('keeps what was paid until the price or the quantity changes', () => {
    expect(totalPriceOf(333, 3, paid)).toBe(1000);
    expect(totalPriceOf(334, 3, paid)).toBe(1002);
    expect(totalPriceOf(333, 4, paid)).toBe(1332);
    expect(totalPriceOf(333, 3)).toBe(999);
  });
});
