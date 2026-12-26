import { describe, it, expect } from 'vitest';
import { extractPurchaseDate } from '../cardDataMapper';
import { isDeletedItem, isOwnedItem, isSoldItem } from '#lib/utils/collection-item.ts';
import type { PurchaseInfo } from '#lib/bindings.ts';

// ── Helpers ─────────────────────────────────────────────────────────────────

const soldInfo: PurchaseInfo = {
  kind: 'sold',
  data: {
    id: 'trn:purchase-info:aaa',
    purchaseDate: '2024-01-01',
    purchasePrice: null,
    saleDate: '2025-03-10',
    salePrice: { amount: 5000, currency: 'EUR' },
    buyer: null,
    seller: null
  }
};

const purchasedInfo: PurchaseInfo = {
  kind: 'purchased',
  data: {
    id: 'trn:purchase-info:bbb',
    purchaseDate: '2024-06-15',
    price: null,
    seller: null
  }
};

const preOrderedInfo: PurchaseInfo = {
  kind: 'preOrdered',
  data: {
    id: 'trn:purchase-info:ccc',
    orderDate: '2024-02-01',
    deposit: { amount: 1000, currency: 'EUR' },
    totalPrice: { amount: 8000, currency: 'EUR' },
    seller: null,
    expectedDate: null
  }
};

// ── isSoldItem ───────────────────────────────────────────────────────────────

describe('isSoldItem', () => {
  it('is true only for a sale', () => {
    expect(isSoldItem(soldInfo)).toBe(true);
    expect(isSoldItem(purchasedInfo)).toBe(false);
    expect(isSoldItem(preOrderedInfo)).toBe(false);
    expect(isSoldItem(null)).toBe(false);
  });
});

describe('isDeletedItem and isOwnedItem', () => {
  const removed = '2025-01-01';

  it.each([
    ['purchased', purchasedInfo, null, { deleted: false, owned: true }],
    ['without purchase info', null, null, { deleted: false, owned: true }],
    ['preordered', preOrderedInfo, null, { deleted: false, owned: false }],
    ['sold', soldInfo, removed, { deleted: false, owned: false }],
    ['purchased, then deleted', purchasedInfo, removed, { deleted: true, owned: false }],
    ['preordered, then deleted', preOrderedInfo, removed, { deleted: true, owned: false }],
    ['deleted without purchase info', null, removed, { deleted: true, owned: false }]
  ])('%s', (_name, purchaseInfo, removedDate, expected) => {
    const item = { purchaseInfo, removedDate };
    expect({ deleted: isDeletedItem(item), owned: isOwnedItem(item) }).toEqual(expected);
  });
});

// ── extractPurchaseDate ──────────────────────────────────────────────────────

describe('extractPurchaseDate', () => {
  it('returns purchaseDate for purchased items', () => {
    expect(extractPurchaseDate(purchasedInfo)).toBe('2024-06-15');
  });

  it('returns orderDate for preOrdered items', () => {
    expect(extractPurchaseDate(preOrderedInfo)).toBe('2024-02-01');
  });

  it('returns null for sold items', () => {
    expect(extractPurchaseDate(soldInfo)).toBeNull();
  });

  it('returns null when purchaseInfo is null', () => {
    expect(extractPurchaseDate(null)).toBeNull();
  });
});
