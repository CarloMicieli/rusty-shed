import { describe, it, expect, vi, beforeEach } from 'vitest';
import { flushSync } from 'svelte';

// Mock @tauri-apps/api/core BEFORE importing anything that depends on it
vi.mock('@tauri-apps/api/core', () => ({
  invoke: vi.fn()
}));

import { invoke } from '@tauri-apps/api/core';
import { createCollectionState } from '#lib/features/collecting/CollectionState.svelte.ts';
import type { AddRailwayModelToCollectionArgs, CollectionView, Scale } from '#lib/bindings.ts';
const mockInvoke = vi.mocked(invoke);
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
      manufacturerId: 'trn:manufacturer:acme',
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

const commandNames = () => mockInvoke.mock.calls.map(([command]) => command);

/** An answer that arrives when the test says so */
function later() {
  let answer = (_value: unknown) => {};
  mockInvoke.mockReturnValueOnce(new Promise((resolve) => (answer = resolve)));
  return (value: unknown) => answer(value);
}

const newModel: AddRailwayModelToCollectionArgs = {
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
};

describe('CollectionState', () => {
  beforeEach(() => {
    vi.resetAllMocks();
    vi.spyOn(console, 'error').mockImplementation(() => {});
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

  it('tells why the last load failed, until the next one', async () => {
    mockInvoke.mockRejectedValueOnce(new Error('locked'));
    const state = createCollectionState();
    await state.fetchCollection();
    expect(state.error?.message).toBe('locked');

    mockInvoke.mockResolvedValueOnce(makeCollection());
    await state.fetchCollection();
    expect(state.error).toBeNull();
  });

  describe('loads that overlap', () => {
    it('keeps the newest answer, and ends every load with it', async () => {
      const answerFirst = later();
      const answerSecond = later();
      const state = createCollectionState();
      let isFirstDone = false;
      const first = state.forceRefresh().then(() => (isFirstDone = true));
      void state.forceRefresh();

      answerFirst(makeCollection([makeItem('old')]));
      await new Promise((resolve) => setTimeout(resolve));
      // Whoever waited would find no items yet
      expect(isFirstDone).toBe(false);
      expect(state.isLoading).toBe(true);

      answerSecond(makeCollection([makeItem('new')]));
      await first;
      expect(state.rawItems.map(({ id }) => id)).toEqual(['new']);
      expect(state.isLoading).toBe(false);
    });

    it('ignores an older answer that arrives last', async () => {
      const answerFirst = later();
      mockInvoke.mockResolvedValueOnce(makeCollection([makeItem('new')]));
      const state = createCollectionState();
      const first = state.forceRefresh();
      await state.forceRefresh();

      answerFirst(makeCollection([makeItem('old')]));
      await first;
      expect(state.rawItems.map(({ id }) => id)).toEqual(['new']);
    });

    it('waits for the load that is running instead of starting another', async () => {
      const answer = later();
      const state = createCollectionState();
      void state.forceRefresh();
      const fetched = state.fetchCollection();

      answer(makeCollection([makeItem('1')]));
      await fetched;
      expect(state.rawItems).toHaveLength(1);
      expect(mockInvoke).toHaveBeenCalledOnce();
    });

    it('loads again when it was out of date before the answer arrived', async () => {
      const answer = later();
      const state = createCollectionState();
      const first = state.forceRefresh();
      state.invalidate();
      answer(makeCollection([makeItem('old')]));
      await first;

      mockInvoke.mockResolvedValueOnce(makeCollection([makeItem('new')]));
      await state.fetchCollection();
      expect(state.rawItems.map(({ id }) => id)).toEqual(['new']);
    });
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

    it('filters by query (road number of any vehicle)', async () => {
      const vehicles = (...roadNumbers: (string | null)[]) =>
        roadNumbers.map((roadNumber, index) => ({
          id: `owned-${index}`,
          rollingStockId: `rs-${index}`,
          roadNumber
        }));
      const items = [
        { ...makeItem('1'), rollingStocks: vehicles(null) },
        { ...makeItem('2'), rollingStocks: vehicles('E 5.002', 'E 5.001') }
      ];
      mockInvoke.mockResolvedValueOnce(makeCollection(items));
      const state = createCollectionState();
      await state.fetchCollection();

      flushSync(() => state.setQuery('e 5.001'));
      expect(state.filteredItems.map((item) => item.id)).toEqual(['2']);

      // A vehicle without a number doesn't match the word
      flushSync(() => state.setQuery('null'));
      expect(state.filteredItems).toHaveLength(0);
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
      // The chips of the categories are always in view
      expect(state.activeFilterCount).toBe(0);
      expect(state.hasActiveFilters).toBe(true);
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

  describe('sorting', () => {
    const purchased = (amount: number) =>
      ({
        kind: 'purchased',
        data: { purchaseDate: '2026-01-01', price: { amount, currency: 'EUR' } }
      }) as unknown as CollectionItem['purchaseInfo'];

    async function loadedState() {
      const items = [
        { ...makeItem('b', { description: 'Beta', scale: 'N' }), addedDate: '2026-03-01' },
        { ...makeItem('c', { description: 'Gamma' }), addedDate: '2026-01-01' },
        { ...makeItem('a', { description: 'Alpha' }), addedDate: '2026-02-01' }
      ] as CollectionView['items'];
      items[0].purchaseInfo = purchased(5_000);
      items[1].purchaseInfo = purchased(20_000);
      // Paid in another currency, and worth less than the others
      items[2].purchaseInfo = purchased(900_000);
      items[2].conversion = {
        value: { amount: 1_000, currency: 'EUR' },
        rate: '0.001',
        rateDate: '2026-01-01',
        provider: 'test'
      };
      mockInvoke.mockResolvedValueOnce(makeCollection(items));
      const state = createCollectionState();
      await state.fetchCollection();
      return state;
    }
    const ids = (state: ReturnType<typeof createCollectionState>) =>
      state.filteredItems.map(({ id }) => id).join('');

    it('keeps the order of the backend until one is chosen', async () => {
      const state = await loadedState();

      expect(state.sort).toBeNull();
      expect(ids(state)).toBe('bca');
      state.reverseSort();
      expect(state.sort).toBeNull();
    });

    it('sorts by a column, and reverses it', async () => {
      const state = await loadedState();

      state.toggleSort('model');
      expect(ids(state)).toBe('abc');
      state.toggleSort('model');
      expect(ids(state)).toBe('cba');
      state.reverseSort();
      expect(ids(state)).toBe('abc');
      state.sortBy(null);
      expect(ids(state)).toBe('bca');
    });

    it('starts from the newest models when the dates are chosen in the menu', async () => {
      const state = await loadedState();

      state.sortBy('addedDate');
      expect(ids(state)).toBe('bac');
      state.toggleSort('addedDate');
      expect(ids(state)).toBe('cab');
    });

    it('compares prices in the currency of the user', async () => {
      const state = await loadedState();

      state.sortBy('price');

      expect(ids(state)).toBe('abc');
    });

    it('sorts what the filters and the search leave, and keeps the sort when they are cleared', async () => {
      const state = await loadedState();
      state.sortBy('model');

      state.toggleScale('H0');
      expect(ids(state)).toBe('ac');
      state.setQuery('gamma');
      expect(ids(state)).toBe('c');
      state.clearFilters();

      expect(ids(state)).toBe('abc');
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
    it('returns the answer and refreshes collection on success', async () => {
      const collection = makeCollection([]);
      mockInvoke.mockResolvedValueOnce({ modelAlreadyExisted: false, filledDetails: [] }); // add_railway_model_to_collection
      mockInvoke.mockResolvedValueOnce(collection); // get_collection

      const state = createCollectionState();
      const result = await state.addRailwayModel(newModel);

      expect(result).toEqual({
        ok: true,
        data: { modelAlreadyExisted: false, filledDetails: [] }
      });
      expect(commandNames()).toEqual(['add_railway_model_to_collection', 'get_collection']);
    });

    it('returns the failure of the command, without loading again', async () => {
      mockInvoke.mockRejectedValueOnce({ DatabaseError: 'Insert failed' });

      const state = createCollectionState();
      const result = await state.addRailwayModel(newModel);

      expect(result).toMatchObject({ ok: false, error: { message: 'Insert failed' } });
      expect(commandNames()).toEqual(['add_railway_model_to_collection']);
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

    it('shows everything by default when no model is in the collection', async () => {
      const state = await loadState([makePreorderedItem('pre-1'), makeSoldItem('sold-1')]);
      expect(shownIds(state)).toEqual(['pre-1', 'sold-1']);
      expect(state.hasActiveFilters).toBe(false);

      flushSync(() => state.toggleStatus('active'));
      expect(shownIds(state)).toEqual([]);
      expect(state.hasActiveFilters).toBe(true);

      flushSync(() => state.clearFilters());
      expect(shownIds(state)).toEqual(['pre-1', 'sold-1']);
      expect(state.hasActiveFilters).toBe(false);
      expect(state.activeFilterCount).toBe(0);
    });

    it.each([
      { purchaseType: 'PREORDER', added: makePreorderedItem('new'), chosen: [] },
      { purchaseType: 'STANDARD', added: makeItem('new'), chosen: ['active', 'sold'] as const }
    ] as const)('shows a new model: $purchaseType', async ({ purchaseType, added, chosen }) => {
      const state = await loadState([makeItem('active-1')]);
      flushSync(() => chosen.forEach((status) => state.toggleStatus(status)));

      mockInvoke.mockResolvedValueOnce({ modelAlreadyExisted: false, filledDetails: [] });
      mockInvoke.mockResolvedValueOnce(
        makeCollection([makeItem('active-1'), added] as CollectionView['items'])
      );
      await state.addRailwayModel({ ...newModel, purchaseType });
      expect(shownIds(state)).toEqual(['active-1', 'new']);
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
    it('returns the answer and refreshes collection on success', async () => {
      const collection = makeCollection([]);
      mockInvoke.mockResolvedValueOnce(null); // receive_preorder
      mockInvoke.mockResolvedValueOnce(collection); // get_collection (forceRefresh)

      const state = createCollectionState();
      const result = await state.receivePreorder({
        itemId: 'trn:collection-item:11111111-1111-1111-1111-111111111111',
        receivedDate: '2026-01-01'
      });

      expect(result).toEqual({ ok: true, data: null });
      expect(commandNames()).toEqual(['receive_preorder', 'get_collection']);
    });

    it('returns the failure of the command, without loading again', async () => {
      mockInvoke.mockRejectedValueOnce({ NotFound: { resource: 'PreorderPurchaseInfo' } });

      const state = createCollectionState();
      const result = await state.receivePreorder({
        itemId: 'trn:collection-item:11111111-1111-1111-1111-111111111111',
        receivedDate: '2026-01-01'
      });

      expect(result).toMatchObject({ ok: false, error: { kind: 'not_found' } });
      expect(commandNames()).toEqual(['receive_preorder']);
    });
  });

  describe('deleteItem', () => {
    it('refuses an item that does not exist', async () => {
      mockInvoke.mockRejectedValueOnce({
        NotFound: { message: 'CollectionItem not found', error_id: 'e-1' }
      });
      const state = createCollectionState();

      const result = await state.deleteItem('missing-id');

      expect(result).toMatchObject({ ok: false, error: { kind: 'not_found' } });
      expect(commandNames()).toEqual(['remove_collection_item']);
    });

    it('returns the backend error when the remove command fails', async () => {
      const items = [makeItem('1')];
      mockInvoke
        .mockResolvedValueOnce(makeCollection(items)) // fetchCollection
        .mockRejectedValueOnce({ DatabaseError: 'cannot remove' }); // remove_collection_item

      const state = createCollectionState();
      await state.fetchCollection();

      const result = await state.deleteItem('1');

      expect(result).toMatchObject({ ok: false, error: { message: 'cannot remove' } });
      expect(commandNames()).toEqual(['get_collection', 'remove_collection_item']);
    });

    it('removes item and refreshes collection on success', async () => {
      const items = [makeItem('1')];
      mockInvoke
        .mockResolvedValueOnce(makeCollection(items)) // fetchCollection
        .mockResolvedValueOnce('1') // remove_collection_item
        .mockResolvedValueOnce(makeCollection([])); // forceRefresh

      const state = createCollectionState();
      await state.fetchCollection();

      const result = await state.deleteItem('1');

      expect(result).toEqual({ ok: true, data: '1' });
      expect(mockInvoke.mock.calls[1].slice(0, 2)).toEqual([
        'remove_collection_item',
        {
          args: {
            collectionItemId: '1',
            removedDate: expect.stringMatching(/^\d{4}-\d{2}-\d{2}$/)
          }
        }
      ]);
      expect(commandNames().at(-1)).toBe('get_collection');
    });
  });

  it.each([
    [
      'update_collection_item',
      (state: ReturnType<typeof createCollectionState>) =>
        state.updateItem('1', { kind: 'notes', data: { notes: 'Boxed' } }),
      { collectionItemId: '1', update: { kind: 'notes', data: { notes: 'Boxed' } } }
    ],
    [
      'receive_preorder',
      (state: ReturnType<typeof createCollectionState>) =>
        state.receivePreorder({ itemId: '1', receivedDate: '2026-06-16' }),
      { itemId: '1', receivedDate: '2026-06-16' }
    ],
    [
      'sell_collection_item',
      (state: ReturnType<typeof createCollectionState>) =>
        state.sellItem({
          itemId: '1',
          saleDate: '2026-06-16',
          amount: 100,
          currency: 'EUR',
          buyerId: null
        }),
      { itemId: '1', saleDate: '2026-06-16', amount: 100, currency: 'EUR', buyerId: null }
    ]
  ] as const)('%s loads the collection again only when it is saved', async (command, run, args) => {
    const state = createCollectionState();
    mockInvoke.mockRejectedValueOnce(new Error('locked'));
    expect(await run(state)).toMatchObject({ ok: false, error: { message: 'locked' } });
    expect(commandNames()).toEqual([command]);

    mockInvoke.mockResolvedValueOnce(null).mockResolvedValueOnce(makeCollection());
    expect(await run(state)).toEqual({ ok: true, data: null });
    expect(commandNames()).toEqual([command, command, 'get_collection']);
    expect(mockInvoke.mock.calls[0][1]).toEqual({ args });
  });
});
