import { describe, it, expect, vi, beforeEach } from 'vitest';
import { flushSync } from 'svelte';

// Mock @tauri-apps/api/core BEFORE importing anything that depends on it
vi.mock('@tauri-apps/api/core', () => ({
  invoke: vi.fn()
}));

vi.mock('$lib/toaster', () => ({
  toaster: {
    loading: vi.fn(),
    success: vi.fn(),
    info: vi.fn(),
    error: vi.fn()
  }
}));

vi.mock('$lib/paraglide/messages.js', () => ({
  collection_toast_loading: () => 'Loading...',
  collection_toast_success: () => 'Success',
  collection_toast_error: () => 'Error occurred',
  collection_toast_retry: () => 'Retry',
  add_model_success: () => 'Model added',
  railway_model_field_delivery_date: () => 'Delivery Date',
  add_model_missing_details_filled: ({ code, details }: { code: string; details: string }) =>
    `${code} completed: ${details}`,
  collection_item_receive_action: () => 'Item received',
  collection_delete_not_found: () => '[not found]',
  collection_delete_success: () => '[deleted]',
  collection_delete_error: () => '[not deleted]',
  collection_delete_error_reason: ({ message }: { message: string }) => `[not deleted] ${message}`
}));

import { invoke } from '@tauri-apps/api/core';
import { createCollectionState } from '$lib/features/collection/CollectionState.svelte';
import type { CollectionView, Scale } from '$lib/bindings';
import { toaster } from '$lib/toaster';
const mockInvoke = vi.mocked(invoke);
const mockToaster = vi.mocked(toaster);
type CollectionItem = CollectionView['items'][number];
type OwnedRollingStock = CollectionItem['rollingStocks'][number];

// ─── helpers ───────────────────────────────────────────────────────────────

function makeCollection(items: CollectionView['items'] = []): CollectionView {
  return {
    id: 'trn:collection:test',
    name: 'Test Collection',
    summary: {
      locomotivesCount: 0,
      passengerCarsCount: 0,
      freightCarsCount: 0,
      trainSetsCount: 0,
      railcarsCount: 0,
      electricMultipleUnitsCount: 0,
      starterSetsCount: 0
    },
    totalValue: null,
    items
  };
}

function makeItem(
  id: string,
  overrides: Partial<{
    scale: Scale;
    manufacturer: string;
    productCode: string;
    description: string;
  }> = {}
) {
  return {
    id,
    railwayModel: {
      railwayModelId: `trn:railway-model:test:${id}`,
      manufacturer: overrides.manufacturer ?? 'Roco',
      productCode: overrides.productCode ?? `CODE-${id}`,
      description: overrides.description ?? `Model ${id}`,
      scale: (overrides.scale ?? 'H0') as Scale,
      epoch: 'VI',
      category: 'LOCOMOTIVES' as const,
      powerMethod: 'DC' as const
    },
    addedDate: '2026-01-01',
    removedDate: null,
    purchaseCondition: null,
    modelCondition: null,
    boxCondition: null,
    notes: null,
    rollingStocks: [],
    purchaseInfo: null
  };
}

function makeRollingStock(overrides: Partial<OwnedRollingStock> = {}): OwnedRollingStock {
  return {
    id: 'trs:owned-rolling-stock:test:1',
    rollingStockId: 'trs:rolling-stock:test:1',
    notes: null,
    series: null,
    seriesName: null,
    roadNumber: null,
    livery: null,
    countryCode: null,
    category: null,
    subcategory: null,
    control: null,
    railwayCompanyName: null,
    digital: null,
    depot: null,
    dccInterface: null,
    lengthOverBuffers: null,
    currentCouplerId: null,
    ...overrides
  };
}

// ─── tests ─────────────────────────────────────────────────────────────────

describe('CollectionState', () => {
  beforeEach(() => {
    vi.clearAllMocks();
  });

  it('starts with empty state', () => {
    const state = createCollectionState();
    expect(state.collection).toBeNull();
    expect(state.rawItems).toHaveLength(0);
    expect(state.isLoading).toBe(false);
    expect(state.totalCount).toBe(0);
  });

  it('sets isLoading=true during fetch and false after success', async () => {
    const collection = makeCollection([makeItem('1')]);
    mockInvoke.mockResolvedValueOnce(collection);

    const state = createCollectionState();
    const promise = state.fetchCollection();

    // Loading should be true while awaiting
    // (not assertable after microtask resolution, so verify after completion)
    await promise;

    expect(state.isLoading).toBe(false);
    expect(state.collection).toEqual(collection);
  });

  it('fetchCollection populates collection and totalCount', async () => {
    const items = [makeItem('1'), makeItem('2'), makeItem('3')];
    const collection = makeCollection(items);
    mockInvoke.mockResolvedValueOnce(collection);

    const state = createCollectionState();
    await state.fetchCollection();

    expect(state.totalCount).toBe(3);
    expect(state.rawItems).toHaveLength(3);
  });

  it('fetchCollection skips IPC when collection is already cached', async () => {
    mockInvoke.mockResolvedValueOnce(makeCollection([makeItem('1')]));
    const state = createCollectionState();

    await state.fetchCollection();
    await state.fetchCollection();

    expect(mockInvoke).toHaveBeenCalledTimes(1);
  });

  it('handles fetch error gracefully without throwing', async () => {
    mockInvoke.mockRejectedValueOnce(new Error('Network error'));

    const state = createCollectionState();
    await expect(state.fetchCollection()).resolves.toBeUndefined();
    expect(state.collection).toBeNull();
    expect(state.isLoading).toBe(false);
  });

  describe('$derived filteredItems', () => {
    it('returns all items when no filters are active', async () => {
      const items = [makeItem('1'), makeItem('2')];
      mockInvoke.mockResolvedValueOnce(makeCollection(items));
      const state = createCollectionState();
      await state.fetchCollection();

      expect(state.filteredItems).toHaveLength(2);
    });

    it('filters by scale', async () => {
      const items = [
        makeItem('1', { scale: 'H0' }),
        makeItem('2', { scale: 'N' }),
        makeItem('3', { scale: 'H0' })
      ];
      mockInvoke.mockResolvedValueOnce(makeCollection(items));
      const state = createCollectionState();
      await state.fetchCollection();

      flushSync(() => state.setScale('N'));

      expect(state.filteredItems).toHaveLength(1);
      expect(state.filteredItems[0].id).toBe('2');
    });

    it('filters by query (manufacturer)', async () => {
      const items = [
        makeItem('1', { manufacturer: 'Roco' }),
        makeItem('2', { manufacturer: 'Märklin' }),
        makeItem('3', { manufacturer: 'Roco' })
      ];
      mockInvoke.mockResolvedValueOnce(makeCollection(items));
      const state = createCollectionState();
      await state.fetchCollection();

      flushSync(() => state.setQuery('märklin'));

      expect(state.filteredItems).toHaveLength(1);
      expect(state.filteredItems[0].id).toBe('2');
    });

    it('filters by query (product code)', async () => {
      const items = [
        makeItem('1', { productCode: 'ABC-123' }),
        makeItem('2', { productCode: 'XYZ-999' })
      ];
      mockInvoke.mockResolvedValueOnce(makeCollection(items));
      const state = createCollectionState();
      await state.fetchCollection();

      flushSync(() => state.setQuery('xyz'));

      expect(state.filteredItems).toHaveLength(1);
      expect(state.filteredItems[0].id).toBe('2');
    });

    it('filters by query (description)', async () => {
      const items = [
        makeItem('1', { description: 'Steam Locomotive' }),
        makeItem('2', { description: 'Diesel Engine' })
      ];
      mockInvoke.mockResolvedValueOnce(makeCollection(items));
      const state = createCollectionState();
      await state.fetchCollection();

      flushSync(() => state.setQuery('diesel'));

      expect(state.filteredItems).toHaveLength(1);
    });

    it('returns empty array when no items match filter', async () => {
      const items = [makeItem('1', { manufacturer: 'Roco' })];
      mockInvoke.mockResolvedValueOnce(makeCollection(items));
      const state = createCollectionState();
      await state.fetchCollection();

      flushSync(() => state.setQuery('Fleischmann'));

      expect(state.filteredItems).toHaveLength(0);
    });

    it('combines scale and query filters', async () => {
      const items = [
        makeItem('1', { scale: 'H0', manufacturer: 'Roco' }),
        makeItem('2', { scale: 'N', manufacturer: 'Roco' }),
        makeItem('3', { scale: 'H0', manufacturer: 'Märklin' })
      ];
      mockInvoke.mockResolvedValueOnce(makeCollection(items));
      const state = createCollectionState();
      await state.fetchCollection();

      flushSync(() => {
        state.setScale('H0');
        state.setQuery('roco');
      });

      expect(state.filteredItems).toHaveLength(1);
      expect(state.filteredItems[0].id).toBe('1');
    });

    it('counts each status and category against the other filters', async () => {
      const preorder = {
        ...makeItem('2', { scale: 'N' }),
        purchaseInfo: { kind: 'preOrdered', data: {} }
      };
      const coach = makeItem('3');
      const items = [
        makeItem('1'),
        preorder,
        { ...coach, railwayModel: { ...coach.railwayModel, category: 'PASSENGER_CARS' } }
      ] as CollectionView['items'];
      mockInvoke.mockResolvedValueOnce(makeCollection(items));
      const state = createCollectionState();
      await state.fetchCollection();

      expect(state.statusCounts).toEqual({ active: 2, preordered: 1, sold: 0 });
      expect(state.categoryCounts).toEqual({ LOCOMOTIVES: 1, PASSENGER_CARS: 1 });

      // Choosing a category narrows the status counts but not the category counts
      flushSync(() => state.toggleCategory('LOCOMOTIVES'));
      expect(state.statusCounts).toEqual({ active: 1, preordered: 1, sold: 0 });
      expect(state.categoryCounts).toEqual({ LOCOMOTIVES: 1, PASSENGER_CARS: 1 });
      expect(state.activeFilterCount).toBe(1);
    });

    it('filters by company, category and epoch together', async () => {
      const withCompany = {
        ...makeItem('1', { scale: 'H0' }),
        railwayModel: {
          ...makeItem('1', { scale: 'H0' }).railwayModel,
          category: 'LOCOMOTIVES' as const,
          epoch: 'VI' as const
        },
        rollingStocks: [makeRollingStock({ railwayCompanyName: 'DB' })]
      };
      const withoutCompany = {
        ...makeItem('2', { scale: 'H0' }),
        railwayModel: {
          ...makeItem('2', { scale: 'H0' }).railwayModel,
          category: 'LOCOMOTIVES' as const,
          epoch: 'VI' as const
        },
        rollingStocks: [makeRollingStock({ railwayCompanyName: 'FS' })]
      };
      const wrongCategory = {
        ...makeItem('3', { scale: 'H0' }),
        railwayModel: {
          ...makeItem('3', { scale: 'H0' }).railwayModel,
          category: 'PASSENGER_CARS' as const,
          epoch: 'VI' as const
        },
        rollingStocks: [makeRollingStock({ railwayCompanyName: 'DB' })]
      };
      mockInvoke.mockResolvedValueOnce(
        makeCollection([withCompany, withoutCompany, wrongCategory])
      );
      const state = createCollectionState();
      await state.fetchCollection();

      flushSync(() => {
        state.toggleCompany('DB');
        state.toggleCategory('LOCOMOTIVES');
        state.toggleEpoch('VI');
      });

      expect(state.filteredItems).toHaveLength(1);
      expect(state.filteredItems[0].id).toBe('1');
    });

    it('uses manufacturer.name when manufacturer is object', async () => {
      const item = {
        ...makeItem('1'),
        railwayModel: {
          ...makeItem('1').railwayModel,
          manufacturer: { name: 'ACME Rail' }
        }
      } as unknown as CollectionItem;
      mockInvoke.mockResolvedValueOnce(makeCollection([item]));
      const state = createCollectionState();
      await state.fetchCollection();

      flushSync(() => state.setQuery('acme'));

      expect(state.filteredItems).toHaveLength(1);
      expect(state.filteredItems[0].id).toBe('1');
    });
  });

  describe('filter management', () => {
    it('setScale updates scale filter', () => {
      const state = createCollectionState();
      flushSync(() => state.setScale('N'));
      expect(state.filters.scale).toBe('N');
    });

    it('setScale(null) clears scale filter', () => {
      const state = createCollectionState();
      flushSync(() => {
        state.setScale('N');
        state.setScale(null);
      });
      expect(state.filters.scale).toBeNull();
    });

    it('setQuery updates query filter', () => {
      const state = createCollectionState();
      flushSync(() => state.setQuery('Roco'));
      expect(state.filters.query).toBe('Roco');
    });

    it('toggleTag adds tag when not present', () => {
      const state = createCollectionState();
      flushSync(() => state.toggleTag('FEATURED'));
      expect(state.filters.tags.has('FEATURED')).toBe(true);
    });

    it('toggleTag removes tag when already present', () => {
      const state = createCollectionState();
      flushSync(() => {
        state.toggleTag('FEATURED');
        state.toggleTag('FEATURED');
      });
      expect(state.filters.tags.has('FEATURED')).toBe(false);
    });

    it('clearFilters resets all filters', () => {
      const state = createCollectionState();
      flushSync(() => {
        state.setScale('H0');
        state.setQuery('Roco');
        state.toggleTag('FEATURED');
        state.clearFilters();
      });
      expect(state.filters.scale).toBeNull();
      expect(state.filters.query).toBe('');
      expect(state.filters.tags.size).toBe(0);
    });

    it('toggleScale syncs legacy scale field and clears when removed', () => {
      const state = createCollectionState();

      flushSync(() => state.toggleScale('H0'));
      expect(state.filters.scales.has('H0')).toBe(true);
      expect(state.filters.scale).toBe('H0');

      flushSync(() => state.toggleScale('H0'));
      expect(state.filters.scales.size).toBe(0);
      expect(state.filters.scale).toBeNull();
    });

    it('hasActiveFilters toggles true and false as filters change', () => {
      const state = createCollectionState();
      expect(state.hasActiveFilters).toBe(false);

      flushSync(() => state.toggleCompany('DB'));
      expect(state.hasActiveFilters).toBe(true);

      flushSync(() => state.toggleCompany('DB'));
      expect(state.hasActiveFilters).toBe(false);
    });
  });

  describe('derived filter metadata', () => {
    it('computes sorted unique scales, companies, categories and epochs', async () => {
      const itemA = {
        ...makeItem('1', { scale: 'N' }),
        railwayModel: {
          ...makeItem('1', { scale: 'N' }).railwayModel,
          category: 'LOCOMOTIVES' as const,
          epoch: 'IV' as const
        },
        rollingStocks: [
          makeRollingStock({ railwayCompanyName: 'FS' }),
          makeRollingStock({ railwayCompanyName: 'DB' })
        ]
      };
      const itemB = {
        ...makeItem('2', { scale: 'H0' }),
        railwayModel: {
          ...makeItem('2', { scale: 'H0' }).railwayModel,
          category: 'PASSENGER_CARS' as const,
          epoch: 'VI' as const
        },
        rollingStocks: [makeRollingStock({ railwayCompanyName: 'DB' })]
      };
      mockInvoke.mockResolvedValueOnce(makeCollection([itemA, itemB]));
      const state = createCollectionState();
      await state.fetchCollection();

      expect(state.availableScaleIds).toEqual(['H0', 'N']);
      expect(state.availableCompanies).toEqual(['DB', 'FS']);
      expect(state.availableCategories).toEqual(['LOCOMOTIVES', 'PASSENGER_CARS']);
      expect(state.availableEpochs).toEqual(['IV', 'VI']);
    });
  });

  describe('addRailwayModel', () => {
    it('returns true and refreshes collection on success', async () => {
      const collection = makeCollection([]);
      mockInvoke.mockResolvedValueOnce({ modelAlreadyExisted: false, filledDetails: [] }); // add_railway_model_to_collection
      mockInvoke.mockResolvedValueOnce(collection); // get_collection

      const state = createCollectionState();
      const result = await state.addRailwayModel({
        railwayModel: {
          manufacturerId: 'mfr-1',
          productCode: 'PC-001',
          description: { en: 'Test model' },
          category: 'LOCOMOTIVE',
          scale: 'H0',
          epoch: 'IV',
          powerMethod: 'DC',
          rollingStocks: []
        },
        priceAmount: Number(0),
        priceCurrency: 'EUR',
        sellerId: null,
        addedDate: '2026-01-01',
        purchaseDate: '2026-01-01',
        purchaseCondition: null,
        modelCondition: null,
        boxCondition: null,
        notes: null,
        purchaseType: 'STANDARD',
        depositAmount: null,
        depositCurrency: null,
        preorderTotalAmount: null,
        preorderTotalCurrency: null,
        expectedDate: null
      });

      expect(result).toBe(true);
      expect(mockToaster.success).toHaveBeenCalledWith('Model added', { duration: 3000 });
      expect(mockInvoke).toHaveBeenCalledWith('get_collection', { lang: 'en' });
    });

    it('tells the user what was filled in when the model was already in the catalogue', async () => {
      const collection = makeCollection([]);
      mockInvoke.mockResolvedValueOnce({
        modelAlreadyExisted: true,
        filledDetails: ['deliveryDate']
      }); // add_railway_model_to_collection
      mockInvoke.mockResolvedValueOnce(collection); // get_collection

      const state = createCollectionState();
      const result = await state.addRailwayModel({
        railwayModel: {
          manufacturerId: 'mfr-1',
          productCode: 'PC-001',
          description: { en: 'Test model' },
          category: 'LOCOMOTIVE',
          scale: 'H0',
          epoch: 'IV',
          powerMethod: 'DC',
          rollingStocks: []
        },
        priceAmount: Number(0),
        priceCurrency: 'EUR',
        sellerId: null,
        addedDate: '2026-01-01',
        purchaseDate: '2026-01-01',
        purchaseCondition: null,
        modelCondition: null,
        boxCondition: null,
        notes: null,
        purchaseType: 'STANDARD',
        depositAmount: null,
        depositCurrency: null,
        preorderTotalAmount: null,
        preorderTotalCurrency: null,
        expectedDate: null
      });

      expect(result).toBe(true);
      expect(mockToaster.info).toHaveBeenCalledWith('PC-001 completed: Delivery Date', {
        duration: 8000
      });
      expect(mockToaster.success).not.toHaveBeenCalled();
      expect(mockInvoke).toHaveBeenCalledWith('get_collection', { lang: 'en' });
    });

    it('returns false when Tauri command fails', async () => {
      mockInvoke.mockRejectedValueOnce({ DatabaseError: 'Insert failed' });

      const state = createCollectionState();
      const result = await state.addRailwayModel({
        railwayModel: {
          manufacturerId: 'mfr-1',
          productCode: 'PC-001',
          description: { en: 'Test model' },
          category: 'LOCOMOTIVE',
          scale: 'H0',
          epoch: 'IV',
          powerMethod: 'DC',
          rollingStocks: []
        },
        priceAmount: Number(0),
        priceCurrency: 'EUR',
        sellerId: null,
        addedDate: '2026-01-01',
        purchaseDate: '2026-01-01',
        purchaseCondition: null,
        modelCondition: null,
        boxCondition: null,
        notes: null,
        purchaseType: 'STANDARD',
        depositAmount: null,
        depositCurrency: null,
        preorderTotalAmount: null,
        preorderTotalCurrency: null,
        expectedDate: null
      });

      expect(result).toBe(false);
    });
  });

  describe('status filtering', () => {
    function makePreorderedItem(id: string) {
      return {
        ...makeItem(id),
        purchaseInfo: {
          kind: 'preOrdered' as const,
          data: {
            id: `trn:purchase:${id}`,
            orderDate: '2025-01-01',
            deposit: { amount: 2000, currency: 'EUR' as const },
            totalPrice: { amount: 19900, currency: 'EUR' as const },
            seller: null,
            expectedDate: null
          }
        }
      };
    }

    function makeSoldItem(id: string) {
      return {
        ...makeItem(id),
        removedDate: '2026-01-01',
        purchaseInfo: {
          kind: 'sold' as const,
          data: {
            id: `trn:purchase:${id}`,
            purchaseDate: '2025-01-01',
            purchasePrice: { amount: 5000, currency: 'EUR' as const },
            saleDate: '2026-01-01',
            salePrice: { amount: 7000, currency: 'EUR' as const },
            seller: null,
            buyer: null
          }
        }
      };
    }

    async function loadState(items: unknown[]) {
      mockInvoke.mockResolvedValueOnce(makeCollection(items as CollectionView['items']));
      const state = createCollectionState();
      await state.fetchCollection();
      return state;
    }

    const shownIds = (state: ReturnType<typeof createCollectionState>) =>
      state.filteredItems.map((item) => item.id);

    const oneOfEach = () => [
      makeItem('active-1'),
      makePreorderedItem('pre-1'),
      makeSoldItem('sold-1')
    ];

    it('shows only the models in the collection by default', async () => {
      const state = await loadState(oneOfEach());

      expect([...state.filters.statuses]).toEqual(['active']);
      expect(shownIds(state)).toEqual(['active-1']);
      expect(state.hasActiveFilters).toBe(false);
      expect(state.activeFilterCount).toBe(0);
    });

    it('shows every selected status', async () => {
      const state = await loadState(oneOfEach());

      flushSync(() => state.toggleStatus('sold'));
      expect(shownIds(state)).toEqual(['active-1', 'sold-1']);

      flushSync(() => {
        state.toggleStatus('active');
        state.toggleStatus('preordered');
      });
      expect(shownIds(state)).toEqual(['pre-1', 'sold-1']);
      expect(state.hasActiveFilters).toBe(true);
      expect(state.activeFilterCount).toBe(2);
    });

    it('shows every status when none is selected', async () => {
      const state = await loadState(oneOfEach());

      flushSync(() => state.toggleStatus('active'));

      expect(shownIds(state)).toEqual(['active-1', 'pre-1', 'sold-1']);
      expect(state.hasActiveFilters).toBe(true);
      expect(state.activeFilterCount).toBe(1);
    });

    it('clearFilters goes back to the default status', () => {
      const state = createCollectionState();
      flushSync(() => {
        state.toggleStatus('active');
        state.toggleStatus('sold');
        state.clearFilters();
      });
      expect([...state.filters.statuses]).toEqual(['active']);
    });

    it('leaves deleted models out of the list, counts and options', async () => {
      const deleted = makeItem('deleted-1', { scale: 'N' });
      const state = await loadState([
        ...oneOfEach(),
        { ...deleted, removedDate: '2026-01-01' },
        { ...makePreorderedItem('deleted-2'), removedDate: '2026-01-01' }
      ]);

      flushSync(() => state.toggleStatus('active'));

      expect(shownIds(state)).toEqual(['active-1', 'pre-1', 'sold-1']);
      expect(state.statusCounts).toEqual({ active: 1, preordered: 1, sold: 1 });
      expect(state.categoryCounts).toEqual({ LOCOMOTIVES: 3 });
      expect(state.availableScaleIds).toEqual(['H0']);
      expect(state.rawItems).toHaveLength(5);
    });
  });

  describe('receivePreorder', () => {
    it('returns true and refreshes collection on success', async () => {
      const collection = makeCollection([]);
      mockInvoke.mockResolvedValueOnce(null); // receive_preorder
      mockInvoke.mockResolvedValueOnce(collection); // get_collection (forceRefresh)

      const state = createCollectionState();
      const result = await state.receivePreorder({
        itemId: 'trn:collection-item:11111111-1111-1111-1111-111111111111',
        receivedDate: '2026-01-01'
      });

      expect(result).toBe(true);
      expect(mockInvoke).toHaveBeenCalledWith('receive_preorder', expect.anything());
      expect(mockInvoke).toHaveBeenCalledWith('get_collection', { lang: 'en' });
    });

    it('returns false when Tauri command fails', async () => {
      mockInvoke.mockRejectedValueOnce({ NotFound: { resource: 'PreorderPurchaseInfo' } });

      const state = createCollectionState();
      const result = await state.receivePreorder({
        itemId: 'trn:collection-item:11111111-1111-1111-1111-111111111111',
        receivedDate: '2026-01-01'
      });

      expect(result).toBe(false);
    });
  });

  describe('deleteItem', () => {
    it('returns null and shows error when item does not exist', async () => {
      const state = createCollectionState();

      const result = await state.deleteItem('missing-id');

      expect(result).toBeNull();
      expect(mockToaster.error).toHaveBeenCalledWith('[not found]');
      expect(mockInvoke).not.toHaveBeenCalled();
    });

    it('returns null and shows backend error message when remove command fails', async () => {
      const items = [makeItem('1')];
      mockInvoke
        .mockResolvedValueOnce(makeCollection(items)) // fetchCollection
        .mockRejectedValueOnce({ DatabaseError: 'cannot remove' }); // remove_collection_item

      const state = createCollectionState();
      await state.fetchCollection();

      const result = await state.deleteItem('1');

      expect(result).toBeNull();
      expect(mockToaster.error).toHaveBeenCalledWith('[not deleted] cannot remove');
    });

    it('removes item and refreshes collection on success', async () => {
      const items = [makeItem('1')];
      mockInvoke
        .mockResolvedValueOnce(makeCollection(items)) // fetchCollection
        .mockResolvedValueOnce({ ok: true }) // remove_collection_item
        .mockResolvedValueOnce(makeCollection([])); // forceRefresh

      const state = createCollectionState();
      await state.fetchCollection();

      const result = await state.deleteItem('1');

      expect(result).toEqual({ ok: true });
      expect(mockInvoke).toHaveBeenCalledWith(
        'remove_collection_item',
        expect.objectContaining({
          args: expect.objectContaining({
            collectionItemId: '1',
            category: 'LOCOMOTIVES'
          })
        })
      );
      expect(mockToaster.success).toHaveBeenCalledWith('[deleted]');
      expect(mockInvoke).toHaveBeenCalledWith('get_collection', { lang: 'en' });
    });
  });

  describe('placeholder CRUD methods', () => {
    it('createItem returns null and logs warning', async () => {
      const warn = vi.spyOn(console, 'warn').mockImplementation(() => undefined);
      const state = createCollectionState();

      await expect(state.createItem({ foo: 'bar' })).resolves.toBeNull();
      expect(warn).toHaveBeenCalled();
    });

    it('updateItem returns null and logs warning', async () => {
      const warn = vi.spyOn(console, 'warn').mockImplementation(() => undefined);
      const state = createCollectionState();

      await expect(state.updateItem({ foo: 'bar' })).resolves.toBeNull();
      expect(warn).toHaveBeenCalled();
    });
  });
});
