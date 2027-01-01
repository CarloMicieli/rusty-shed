import { describe, expect, it } from 'vitest';
import {
  sceneryProductForm,
  sceneryProductSchema,
  sceneryPurchaseSchema,
  toSceneryProductArgs
} from '#lib/schemas/scenery-forms.ts';
import { makeFullProduct } from '../features/scenery-inventory/fixtures';

const schema = sceneryProductSchema('it');
const valid = sceneryProductForm(makeFullProduct());

function failingPaths(input: unknown): string[] {
  const result = schema.safeParse(input);
  return result.success ? [] : result.error.issues.map((issue) => issue.path.join('.'));
}

describe('scenery product form', () => {
  it('requires a manufacturer, a code, a scale and a description in the shown language', () => {
    expect(failingPaths(sceneryProductForm(null))).toEqual([
      'manufacturerId',
      'productCode',
      'scale',
      'translations.it.description'
    ]);
  });

  it('accepts scenery without a scale only as neutral', () => {
    expect(failingPaths({ ...valid, scale: 'NEUTRAL' })).toEqual([]);
    expect(failingPaths({ ...valid, scale: 'H9' })).toEqual(['scale']);
  });

  it.each(['', '2024', '2024/05', '2024/12', '2024/Q4'])('accepts the date "%s"', (date) => {
    expect(failingPaths({ ...valid, deliveryDate: date })).toEqual([]);
  });

  it.each(['24', '2024-05', '2024/13', '2024/00', '2024/Q5', '2024/05/01'])(
    'refuses the date "%s"',
    (deliveryDate) => {
      expect(failingPaths({ ...valid, deliveryDate })).toEqual(['deliveryDate']);
    }
  );

  it.each([0, -1, 1.5, 3_000_000_000])('refuses a width of %s', (widthMm) => {
    expect(failingPaths({ ...valid, widthMm })).toContain('widthMm');
  });

  it('requires a description where there are details', () => {
    const translations = { ...valid.translations, fr: { description: ' ', details: 'Bois' } };
    expect(failingPaths({ ...valid, translations })).toEqual(['translations.fr.description']);
  });

  it('sends what it was filled with, without the blank languages', () => {
    const { id: _id, ...product } = makeFullProduct();
    expect(toSceneryProductArgs(valid)).toEqual(product);

    const bus = makeFullProduct({ category: 'BUSES' });
    expect(toSceneryProductArgs(sceneryProductForm(bus)).category).toBe('BUSES');
  });
});

describe('scenery purchase form', () => {
  const purchase = {
    sceneryId: 'kit',
    quantity: 1,
    price: 100,
    currency: 'EUR',
    sellerId: '',
    purchaseDate: '2026-01-31'
  };

  it('accepts a purchase without a seller', () => {
    expect(sceneryPurchaseSchema().safeParse(purchase).success).toBe(true);
  });

  it.each([
    ['sceneryId', ''],
    ['quantity', 0],
    ['quantity', 1.5],
    ['quantity', 1_000_001],
    ['quantity', null],
    ['price', 0],
    ['price', null],
    ['purchaseDate', '']
  ])('refuses %s = %s', (field, value) => {
    const result = sceneryPurchaseSchema().safeParse({ ...purchase, [field]: value });
    expect(result.error?.issues.map((issue) => issue.path[0])).toEqual([field]);
  });
});
