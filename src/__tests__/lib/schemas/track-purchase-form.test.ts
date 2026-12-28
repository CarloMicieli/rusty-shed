import { describe, expect, it } from 'vitest';
import { trackPurchaseSchema } from '#lib/schemas/track-purchase-form.ts';

const purchase = { selectedProductId: 'trn:track:acme:60100', quantity: 1, priceAmount: 250 };

describe('trackPurchaseSchema', () => {
  it.each([1, 1_000_000])('accepts a quantity of %d', (quantity) => {
    expect(trackPurchaseSchema.safeParse({ ...purchase, quantity }).success).toBe(true);
  });

  it.each([
    [null, 'Quantity must be greater than 0'],
    [0, 'Quantity must be greater than 0'],
    [1.5, 'Use a whole number from 1 to 1,000,000'],
    [1_000_001, 'Use a whole number from 1 to 1,000,000'],
    [99_999_999_999, 'Use a whole number from 1 to 1,000,000']
  ])('refuses a quantity of %s', (quantity, message) => {
    const { error } = trackPurchaseSchema.safeParse({ ...purchase, quantity });
    expect(error?.issues.map(({ path, message }) => [path[0], message])).toEqual([
      ['quantity', message]
    ]);
  });
});
