import { describe, expect, it } from 'vitest';
import {
  acceptedSparePart,
  filterSpareProducts,
  spareProductTitle,
  sparePartsErrorMessage
} from '#lib/features/spare-parts/utils/spare-parts.ts';
import { maintenanceSchema } from '#lib/features/maintenance/schemas/maintenance-form.ts';
import {
  sparePurchaseSchema,
  spareProductSchema,
  toSpareProductArgs,
  toSparePurchaseArgs
} from '#lib/schemas/spare-parts-forms.ts';
import { normalizeError } from '#lib/shared/services/index.ts';
import { makeSpareProduct, stockError } from './fixtures';

const product = {
  name: ' Close couplers ',
  manufacturerId: 'roco',
  productCode: ' 40270 ',
  description: ' ',
  partType: 'COUPLERS',
  packageSize: 50
};
const purchase = {
  spareProductId: 'close',
  quantity: 2,
  unitPrice: 800,
  currency: 'EUR',
  sellerId: 'shop',
  purchaseDate: '2026-01-10'
};

describe('spare parts utilities', () => {
  it('uses couplers only when they are replaced', () => {
    expect(acceptedSparePart('COUPLER_CHANGE')).toBe('COUPLERS');
    expect(acceptedSparePart('COUPLER_ADJUSTMENT')).toBeNull();
    expect(acceptedSparePart(null)).toBeNull();
  });

  it('finds every word in the name, the manufacturer or the code', () => {
    const products = [
      makeSpareProduct('a', { name: 'Close couplers', productCode: '40270' }),
      makeSpareProduct('b', { name: 'Loop couplers', manufacturerName: 'Fleischmann' })
    ];
    const find = (query: string) => filterSpareProducts(products, query).map(({ id }) => id);
    expect(find('')).toEqual(['a', 'b']);
    expect(find('COUPLERS fleisch')).toEqual(['b']);
    expect(find('close fleisch')).toEqual([]);
    expect(find('roco 402')).toEqual(['a']);
  });

  it('shows the code of a product when it is known', () => {
    const title = (productCode: string | null) =>
      spareProductTitle(makeSpareProduct('a', { productCode }));
    expect(title('40270')).toBe('Couplers a · Roco 40270');
    expect(title(null)).toBe('Couplers a · Roco');
  });

  it('accepts a product without a code', () => {
    const { data } = spareProductSchema().safeParse({ ...product, productCode: ' ' });
    expect(toSpareProductArgs(data!)?.productCode).toBeNull();
  });

  it('explains a stock that is not enough', () => {
    const message = (error: unknown) => sparePartsErrorMessage(normalizeError(error), 'Failed');
    expect(message(stockError('error_insufficient_stock', 3, 1))).toBe(
      'Not enough in stock: 3 available, 1 more needed'
    );
    expect(message(stockError('error_pieces_already_used', 3, 47))).toBe(
      'These pieces were already used by a service: 47 would be missing'
    );
    expect(message(new Error('Disk full'))).toBe('Failed: An unexpected error occurred.');
  });
});

describe('spare parts forms', () => {
  it('trims the texts of a product', () => {
    const { data } = spareProductSchema().safeParse(product);
    expect(toSpareProductArgs(data!)).toEqual({
      ...product,
      name: 'Close couplers',
      productCode: '40270',
      description: null
    });
  });

  it.each([
    ['name', '  '],
    ['manufacturerId', ''],
    ['productCode', 'x'.repeat(21)],
    ['packageSize', null],
    ['packageSize', 0],
    ['packageSize', 1.5],
    ['packageSize', 1_000_001]
  ])('refuses a product with %s "%s"', (field, value) => {
    const { error } = spareProductSchema().safeParse({ ...product, [field]: value });
    expect(error?.issues.map(({ path }) => path[0])).toEqual([field]);
  });

  it('sends the price of one package', () => {
    const { data } = sparePurchaseSchema().safeParse(purchase);
    expect(toSparePurchaseArgs(data!)).toEqual({
      sellerId: 'shop',
      quantity: 2,
      unitPrice: { amount: 800, currency: 'EUR' },
      purchaseDate: '2026-01-10'
    });
  });

  it('sends a purchase without a seller', () => {
    const { data } = sparePurchaseSchema().safeParse({ ...purchase, sellerId: '' });
    expect(toSparePurchaseArgs(data!)).toMatchObject({ sellerId: null });
  });

  it.each([
    ['spareProductId', ''],
    ['quantity', 0],
    ['quantity', null],
    ['unitPrice', 0],
    ['unitPrice', null],
    ['purchaseDate', '']
  ])('refuses a purchase with %s "%s"', (field, value) => {
    const { error } = sparePurchaseSchema().safeParse({ ...purchase, [field]: value });
    expect(error?.issues.map(({ path }) => path[0])).toEqual([field]);
  });

  it.each([
    ['COUPLER_CHANGE', 'close', null, false],
    ['COUPLER_CHANGE', 'close', 2, true],
    ['COUPLER_CHANGE', '', null, true],
    ['LUBRICATION', 'close', null, true]
  ])('checks the pieces of a %s with "%s" and %s', (maintenanceType, id, pieces, valid) => {
    const service = {
      selectedLocoId: 'owned',
      datePerformed: '2026-02-01',
      maintenanceType,
      spareProductId: id,
      sparePieces: pieces
    };
    expect(maintenanceSchema.safeParse(service).success).toBe(valid);
  });
});
