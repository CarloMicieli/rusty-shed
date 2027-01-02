import { getLocalTimeZone, today } from '@internationalized/date';
import type { CatalogueModel } from '#lib/utils/catalogue-extras.ts';
import { describe, expect, it } from 'vitest';
import {
  itemAmount,
  newPurchaseForm,
  newPurchaseItem,
  purchaseErrors,
  toRecordPurchaseArgs,
  type PurchaseForm,
  type PurchaseItemForm,
  type PurchaseKind
} from '../purchase-form';

function model(overrides: Partial<PurchaseItemForm> = {}): PurchaseItemForm {
  return {
    ...newPurchaseItem(),
    manufacturerId: 'trn:manufacturer:roco',
    productCode: '37858',
    description: 'Diesel locomotive',
    category: 'LOCOMOTIVES',
    epoch: 'IV',
    ...overrides
  };
}

function product(kind: PurchaseKind, overrides: Partial<PurchaseItemForm> = {}): PurchaseItemForm {
  return {
    ...newPurchaseItem(kind),
    productId: 'product',
    inventoryId: 'inventory',
    price: 500,
    quantity: 3,
    ...overrides
  };
}

function form(items: PurchaseItemForm[], overrides: Partial<PurchaseForm> = {}): PurchaseForm {
  return {
    sellerId: 'trn:seller:shop',
    purchaseDate: '2026-01-15',
    currency: 'EUR',
    scale: 'H0',
    powerMethod: 'DC',
    items,
    ...overrides
  };
}

const paths = (value: PurchaseForm) => Object.keys(purchaseErrors(value)).sort();

describe('new purchase', () => {
  it('starts today with an empty model and the favourite settings', () => {
    const purchase = newPurchaseForm({ scale: 'N', powerMethod: 'AC' });
    expect(purchase).toMatchObject({
      sellerId: '',
      purchaseDate: today(getLocalTimeZone()).toString(),
      scale: 'N',
      powerMethod: 'AC'
    });
    expect(purchase.items).toEqual([
      expect.objectContaining({ kind: 'RAILWAY_MODEL', price: null, quantity: 1, productCode: '' })
    ]);
    expect(newPurchaseForm()).toMatchObject({ scale: '', powerMethod: '' });
  });

  it('gives every item an id of its own', () => {
    expect(newPurchaseItem().uid).not.toBe(newPurchaseItem().uid);
  });
});

describe('purchaseErrors', () => {
  it('accepts products of every kind together', () => {
    const items = [
      model(),
      product('DECODER'),
      product('PUBLICATION'),
      product('TRACK'),
      product('SCENERY'),
      product('SPARE_PART')
    ];
    expect(purchaseErrors(form(items))).toEqual({});
  });

  it('asks for what a model needs, except the price', () => {
    expect(paths(form([newPurchaseItem()]))).toEqual([
      'items.0.category',
      'items.0.description',
      'items.0.epoch',
      'items.0.manufacturerId',
      'items.0.productCode'
    ]);
    expect(paths(form([model({ productCode: 'x'.repeat(21) })]))).toEqual(['items.0.productCode']);
    expect(paths(form([model({ price: -100 })]))).toEqual(['items.0.price']);
    expect(paths(form([model({ price: 0 })]))).toEqual([]);
  });

  it('compares the deposit of a preorder with its price', () => {
    const preorder = { isPreorder: true, price: 9000 };
    expect(paths(form([model({ ...preorder, deposit: 9001 })]))).toEqual(['items.0.deposit']);
    expect(paths(form([model({ ...preorder, deposit: NaN })]))).toEqual(['items.0.deposit']);
    expect(paths(form([model({ ...preorder, deposit: 9000 })]))).toEqual([]);
    // The total may not be known yet
    expect(paths(form([model({ ...preorder, price: null, deposit: 9000 })]))).toEqual([]);
    expect(paths(form([model({ price: 9000, deposit: NaN })]))).toEqual([]);
  });

  it.each<[PurchaseKind, string[]]>([
    ['DECODER', ['price', 'productId', 'quantity']],
    ['PUBLICATION', ['price', 'productId']],
    ['TRACK', ['inventoryId', 'price', 'productId', 'quantity']],
    ['SCENERY', ['inventoryId', 'price', 'productId', 'quantity']],
    ['SPARE_PART', ['price', 'productId', 'quantity']]
  ])('asks for what a product needs: %s', (kind, fields) => {
    const empty = { ...newPurchaseItem(kind), quantity: null };
    expect(paths(form([model(), empty]))).toEqual(fields.map((field) => `items.1.${field}`));
  });

  it.each([0, 1.5, 1_000_001])('refuses the quantity %s', (quantity) => {
    expect(paths(form([product('TRACK', { quantity })]))).toEqual(['items.0.quantity']);
  });

  it('never asks for a seller', () => {
    const kinds = ['PUBLICATION', 'TRACK', 'SCENERY', 'DECODER', 'SPARE_PART'] as const;
    const items = [model(), ...kinds.map((kind) => product(kind))];
    expect(paths(form(items, { sellerId: '' }))).toEqual([]);
  });

  it('asks for scale and power method only with models', () => {
    const missing = { scale: '', powerMethod: '' } as const;
    expect(paths(form([model()], missing))).toEqual(['powerMethod', 'scale']);
    expect(paths(form([product('TRACK')], missing))).toEqual([]);
  });

  it('shows the errors of the items and of the purchase at once', () => {
    const items = [product('DECODER', { price: null })];
    expect(paths(form(items, { purchaseDate: '' }))).toEqual(['items.0.price', 'purchaseDate']);
  });

  it('refuses an empty purchase, a missing date and a future one', () => {
    expect(paths(form([]))).toEqual(['items']);
    expect(paths(form([model()], { purchaseDate: '' }))).toEqual(['purchaseDate']);
    const tomorrow = today(getLocalTimeZone()).add({ days: 1 }).toString();
    expect(paths(form([model()], { purchaseDate: tomorrow }))).toEqual(['purchaseDate']);
  });
});

describe('toRecordPurchaseArgs', () => {
  it('sends what the items share once', () => {
    const args = toRecordPurchaseArgs(form([model()], { sellerId: '' }));
    expect(args).toMatchObject({ sellerId: null, purchaseDate: '2026-01-15' });
  });

  it('sends the models with the shared scale and power method', () => {
    const items = [model({ productCode: ' 1 ', price: 20000 }), model({ price: null })];
    const args = toRecordPurchaseArgs(form(items, { currency: 'GBP' }));
    expect(args.items).toEqual([
      {
        type: 'RAILWAY_MODEL',
        railwayModel: {
          manufacturerId: 'trn:manufacturer:roco',
          productCode: '1',
          description: { en: 'Diesel locomotive', de: null, fr: null, it: null },
          category: 'LOCOMOTIVES',
          scale: 'H0',
          epoch: 'IV',
          powerMethod: 'DC',
          details: undefined,
          deliveryDate: null,
          availabilityStatus: null,
          rollingStocks: []
        },
        priceAmount: 20000,
        priceCurrency: 'GBP',
        purchaseCondition: null,
        modelCondition: null,
        boxCondition: null,
        notes: null,
        preorder: null
      },
      // Without a price
      expect.objectContaining({
        railwayModel: expect.objectContaining({ productCode: '37858' }) as unknown,
        priceAmount: 0
      })
    ]);
  });

  it('sends what was told of each model', () => {
    const conditions = {
      purchaseCondition: 'PRE_OWNED',
      modelCondition: 'GOOD',
      boxCondition: 'NO_BOX'
    };
    const items = [
      model({ ...conditions, notes: ' One buffer is missing ', deposit: 500 }),
      model({ isPreorder: true, price: 9000, deposit: 500, expectedDate: '2030-05-01' }),
      model({ isPreorder: true })
    ];
    expect(toRecordPurchaseArgs(form(items)).items).toMatchObject([
      // What was typed for a preorder is not sent once it is a purchase
      { ...conditions, notes: 'One buffer is missing', preorder: null },
      { priceAmount: 9000, preorder: { depositAmount: 500, expectedDate: '2030-05-01' } },
      { priceAmount: 0, preorder: { depositAmount: 0, expectedDate: null } }
    ]);
  });

  it('sends what the catalogue knows, until the model is another', () => {
    const catalogue: CatalogueModel = {
      manufacturerId: 'trn:manufacturer:roco',
      productCode: '37858',
      description: 'Diesel locomotive',
      descriptions: { en: 'Diesel locomotive', it: 'Locomotiva diesel', de: null, fr: null },
      details: { en: 'With sound', it: null, de: null, fr: null },
      deliveryDate: '2026',
      availabilityStatus: 'AVAILABLE',
      rollingStocks: [
        { prototype: { kind: 'existing', id: 'trn:prototype:br-218' }, roadNumber: '218 001-1' }
      ],
      incompleteCount: 0
    };
    const own = { scale: 'N', powerMethod: 'AC' } as const;
    const items = [model({ catalogue, own }), model({ catalogue, own, productCode: '1' })];
    const [found, other] = toRecordPurchaseArgs(form(items)).items;

    expect(found).toMatchObject({
      railwayModel: {
        ...own,
        description: catalogue.descriptions,
        details: catalogue.details,
        deliveryDate: '2026',
        rollingStocks: catalogue.rollingStocks
      }
    });
    expect(other).toMatchObject({
      railwayModel: { scale: 'H0', powerMethod: 'DC', deliveryDate: null, rollingStocks: [] }
    });
  });

  it('sends the total of tracks and scenery, and the unit price of the others', () => {
    const items = (['DECODER', 'PUBLICATION', 'TRACK', 'SCENERY', 'SPARE_PART'] as const).map(
      (kind) => product(kind)
    );
    const unit = { amount: 500, currency: 'EUR' };
    const total = { amount: 1500, currency: 'EUR' };
    expect(toRecordPurchaseArgs(form(items)).items).toEqual([
      { type: 'DECODER', decoderId: 'product', quantity: 3, unitPrice: unit },
      { type: 'PUBLICATION', publicationId: 'product', price: unit },
      { type: 'TRACK', inventoryId: 'inventory', trackId: 'product', quantity: 3, price: total },
      {
        type: 'SCENERY',
        inventoryId: 'inventory',
        sceneryId: 'product',
        quantity: 3,
        price: total
      },
      { type: 'SPARE_PART', spareProductId: 'product', quantity: 3, unitPrice: unit }
    ]);
    const first = (['TRACK', 'SCENERY'] as const).map((kind) =>
      product(kind, { inventoryId: null })
    );
    expect(paths(form(first))).toEqual([]);
    expect(toRecordPurchaseArgs(form(first)).items).toMatchObject([
      { inventoryId: null, newInventoryName: 'My track' },
      { inventoryId: null, newInventoryName: 'My scenery' }
    ]);
    // A publication has no quantity
    expect(items.map(itemAmount)).toEqual([1500, 500, 1500, 1500, 1500]);
  });
});

describe('a price that could not be read', () => {
  it.each([model({ price: NaN }), product('TRACK', { price: NaN })])(
    'is refused, and adds nothing to the total ($kind)',
    (item) => {
      expect(paths(form([item]))).toEqual(['items.0.price']);
      expect(itemAmount(item)).toBe(0);
    }
  );
});
