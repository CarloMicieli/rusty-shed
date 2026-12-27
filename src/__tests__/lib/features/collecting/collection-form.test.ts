import { describe, expect, it } from 'vitest';
import { addCollectionSchema } from '#lib/features/collecting/schemas/collection-form.ts';

function failingPaths(purchase: Record<string, unknown>): string[] {
  const result = addCollectionSchema.safeParse({
    manufacturerId: 'trn:manufacturer:acme',
    productCode: '60100',
    description: 'E 656',
    category: 'LOCOMOTIVES',
    scale: 'H0',
    powerMethod: 'DC',
    epoch: 'IV',
    rollingStocks: [],
    purchase: { purchaseType: 'PREORDER', ...purchase }
  });
  return result.success ? [] : result.error.issues.map((issue) => issue.path.join('.'));
}

describe('addCollectionSchema', () => {
  it.each([
    ['higher', { depositAmount: 40000, preorderTotalAmount: 15000 }],
    ['one cent higher', { depositAmount: 15001, preorderTotalAmount: 15000 }],
    [
      'higher in the currency of the price',
      { depositAmount: 40000, depositCurrency: 'EUR', preorderTotalAmount: 15000 }
    ]
  ])('refuses a deposit that is %s than the total', (_, purchase) => {
    expect(failingPaths(purchase)).toEqual(['purchase.depositAmount']);
  });

  it.each([
    ['equal to the total', { depositAmount: 15000, preorderTotalAmount: 15000 }],
    ['lower than the total', { depositAmount: 5000, preorderTotalAmount: 15000 }],
    ['of an unknown total', { depositAmount: 40000, preorderTotalAmount: null }],
    ['of a total of zero', { depositAmount: 40000, preorderTotalAmount: 0 }],
    [
      'in another currency',
      { depositAmount: 40000, depositCurrency: 'JPY', preorderTotalAmount: 15000 }
    ],
    [
      'hidden by a standard purchase',
      { purchaseType: 'STANDARD', depositAmount: 40000, preorderTotalAmount: 15000 }
    ]
  ])('accepts a deposit %s', (_, purchase) => {
    expect(failingPaths(purchase)).toEqual([]);
  });
});
