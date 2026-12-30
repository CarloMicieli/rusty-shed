import { describe, expect, it } from 'vitest';
import { decoderPurchaseSchema } from '#lib/schemas/decoder-purchase-form.ts';

const valid = {
  decoderId: 'trn:decoder:esu:59020',
  quantity: 3,
  unitPrice: 2500,
  sellerId: 'trn:seller:shop',
  purchaseDate: '2026-03-01'
};

describe('decoderPurchaseSchema', () => {
  it('accepts a complete purchase', () => {
    expect(decoderPurchaseSchema.parse(valid)).toEqual(valid);
  });

  it('accepts a purchase without a seller', () => {
    expect(decoderPurchaseSchema.safeParse({ ...valid, sellerId: '' }).success).toBe(true);
  });

  it.each([
    ['decoderId', ''],
    ['quantity', 0],
    ['quantity', 1.5],
    ['quantity', 1_000_001],
    ['quantity', null],
    ['unitPrice', 0],
    ['unitPrice', null],
    ['purchaseDate', '01/03/2026']
  ])('refuses %s when it is %j', (field, value) => {
    const { error } = decoderPurchaseSchema.safeParse({ ...valid, [field]: value });
    expect(error?.issues.map(({ path }) => path[0])).toEqual([field]);
  });
});
