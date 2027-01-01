import { describe, it, expect, vi, beforeEach } from 'vitest';
import { fireEvent, render, screen, within } from '@testing-library/svelte';

// ── Mocks ────────────────────────────────────────────────────

vi.mock('#lib/features/collecting/CollectionState.svelte.ts', async (importOriginal) =>
  (await import('../mocks/collection-context')).withCollectionContext(importOriginal)
);
const invoke = vi.hoisted(() => vi.fn());
vi.mock('@tauri-apps/api/core', () => ({ invoke }));

vi.mock('#lib/paraglide/messages.js', async (importOriginal) => {
  const actual = (await importOriginal()) as Record<string, unknown>;
  return Object.fromEntries(
    Object.entries(actual).map(([k, v]) => [k, typeof v === 'function' ? () => k : v])
  );
});

vi.mock('#lib/toaster.ts', () => ({
  toaster: { success: vi.fn(), error: vi.fn(), loading: vi.fn() }
}));

const { mockDashboardState, mockWishlistState } = vi.hoisted(() => ({
  mockDashboardState: {
    budget: null as null | object,
    loadBudget: vi.fn().mockResolvedValue(undefined),
    otherItems: null as null | object,
    loadOtherItems: vi.fn().mockResolvedValue(undefined),
    dueMaintenance: [] as unknown[],
    dueMaintenanceFailed: false,
    loadDueMaintenance: vi.fn().mockResolvedValue(undefined)
  },
  mockWishlistState: {
    wishlists: [] as unknown[],
    activeWishlist: null as unknown,
    activeWishlistId: null as string | null,
    wishlistItems: [] as unknown[],
    isLoading: false,
    fetchWishlists: vi.fn().mockResolvedValue(undefined),
    createWishlist: vi.fn(),
    addRailwayModel: vi.fn()
  }
}));

vi.mock('#lib/features/dashboard/DashboardState.svelte.ts', () => ({
  getDashboardContext: vi.fn(() => mockDashboardState),
  setDashboardContext: vi.fn()
}));

vi.mock('#lib/features/wishlists/WishlistState.svelte.ts', () => ({
  getWishlistContext: vi.fn(() => mockWishlistState),
  setWishlistContext: vi.fn(),
  createWishlistState: vi.fn(() => mockWishlistState)
}));

// Stub heavy UI children
vi.mock('#lib/components/PageHeader.svelte', () => ({
  default: function PageHeaderStub() {}
}));
// ── Test target ───────────────────────────────────────────────

import { createCollectionState, setCollectionContext } from '#lib/features/collecting/index.ts';
import { GlobalDrawers } from '#lib/state/global-drawers.svelte.ts';
import DashboardPageHarness from './DashboardPageHarness.svelte';

const PREORDER = {
  kind: 'preOrdered',
  data: {
    deposit: { amount: 2000, currency: 'EUR' },
    totalPrice: { amount: 19900, currency: 'EUR' },
    expectedDate: null
  }
};

describe('routes/dashboard/+page.svelte', () => {
  beforeEach(() => {
    vi.clearAllMocks();
    mockDashboardState.budget = null;
    mockDashboardState.otherItems = null;
    mockDashboardState.dueMaintenance = [];
    mockDashboardState.dueMaintenanceFailed = false;
  });

  it('renders without throwing', () => {
    expect(() => render(DashboardPageHarness)).not.toThrow();
  });

  it('reloads the budget on every visit, as purchases change it', () => {
    mockDashboardState.loadBudget.mockClear();
    render(DashboardPageHarness);
    expect(mockDashboardState.loadBudget).toHaveBeenCalledTimes(1);
  });

  it('counts what there is besides models, and again after a purchase', () => {
    mockDashboardState.otherItems = {
      ownedPublications: 12,
      wantedPublications: 3,
      trackPieces: 45,
      sceneryKits: 6
    };
    const drawers = new GlobalDrawers();
    render(DashboardPageHarness, { drawers });
    for (const figure of ['12', '45', '6']) expect(screen.getByText(figure)).toBeInTheDocument();
    expect(mockDashboardState.loadOtherItems).toHaveBeenCalledTimes(1);

    drawers.announceSaved('purchase');
    expect(mockDashboardState.loadOtherItems).toHaveBeenCalledTimes(2);
  });

  it('shows what is left of the budget', () => {
    mockDashboardState.budget = {
      currency: 'EUR',
      remainingAmount: 5000,
      totalAvailable: 20000,
      monthlySpending: [],
      yearlySpending: []
    };
    render(DashboardPageHarness);
    const card = screen.getByRole('region', { name: 'home_budget_left_in' });
    expect(card).toHaveTextContent('€50.00');
  });

  it('charts the spending of the year, also when there is none yet', () => {
    const spending = (amount: number) => ({
      currency: 'EUR',
      remainingAmount: null,
      totalAvailable: null,
      monthlySpending: Array.from({ length: 12 }, (_, index) => ({
        month: index + 1,
        amount: index < 2 ? amount * (index + 1) : 0,
        currency: 'EUR'
      })),
      yearlySpending: []
    });
    mockDashboardState.budget = spending(0);
    const { unmount } = render(DashboardPageHarness);
    const empty = screen.getByRole('link', { name: /budget_spent_year/ });
    expect(empty).toHaveTextContent('€0.00');
    const months = within(empty).getAllByTitle(/: €0\.00$/);
    expect(months.map((month) => month.textContent?.trim()).join('')).toBe('JFMAMJJASOND');
    for (const month of months) {
      const bar = month.querySelector<HTMLElement>('[style]');
      expect([bar?.style.height, bar?.style.minHeight]).toEqual(['0%', '']);
    }
    unmount();

    mockDashboardState.budget = spending(1000);
    render(DashboardPageHarness);
    const chart = screen.getByRole('link', { name: /budget_spent_year/ });
    expect(chart).toHaveAttribute('href', '/finance');
    expect(chart).toHaveTextContent('€30.00');
    expect(screen.getByTitle('January: €10.00').querySelector('[style*="50%"]')).not.toBeNull();
    expect(screen.getByTitle('February: €20.00').querySelector('[style*="100%"]')).not.toBeNull();
  });

  it('charts the spending of the previous years', () => {
    mockDashboardState.budget = {
      currency: 'EUR',
      remainingAmount: null,
      totalAvailable: null,
      monthlySpending: [],
      yearlySpending: [
        {
          year: 2025,
          amount: 1000,
          accessoriesAmount: 0,
          decodersAmount: 0,
          sparePartsAmount: 0,
          publicationsAmount: 0,
          currency: 'EUR'
        }
      ]
    };
    render(DashboardPageHarness);
    expect(screen.getByRole('region', { name: 'home_yearly_spending' })).toBeInTheDocument();
  });

  describe('with a collection that is loaded', () => {
    const useCollection = () => {
      const collection = createCollectionState();
      setCollectionContext(collection);
      return collection;
    };

    beforeEach(() => {
      vi.spyOn(console, 'error').mockImplementation(() => {});
      return () => {
        invoke.mockReset();
        useCollection();
      };
    });

    it('shows a skeleton first, and then that there are no models', async () => {
      let answer = (_collection: unknown) => {};
      invoke.mockImplementation(() => new Promise((resolve) => (answer = resolve)));
      const loading = useCollection().forceRefresh();
      const { container } = render(DashboardPageHarness);
      expect(container.querySelector('.animate-pulse')).not.toBeNull();
      expect(screen.queryByText('dashboard_empty_acquisitions')).not.toBeInTheDocument();

      answer({ items: [], totalValue: null });
      await loading;
      expect(await screen.findByText('dashboard_empty_acquisitions')).toBeInTheDocument();
      expect(container.querySelector('.animate-pulse')).toBeNull();
    });

    it('counts the preorders, and says that they are on their way', async () => {
      invoke.mockResolvedValue({
        items: [{ removedDate: null, rollingStocks: [], purchaseInfo: PREORDER }],
        totalValue: null
      });
      await useCollection().forceRefresh();
      render(DashboardPageHarness);
      const card = screen.getByRole('region', { name: 'home_preorders' });
      expect(card).toHaveTextContent('1');
      expect(card).not.toHaveTextContent('home_preorders_next');
      expect(screen.getByText('dashboard_empty_acquisitions_preorders')).toBeInTheDocument();
    });

    it('does not look empty when the collection could not be read, and tries again', async () => {
      invoke.mockRejectedValueOnce({ DatabaseError: { message: 'locked', error_id: 'e-1' } });
      await useCollection().forceRefresh();
      render(DashboardPageHarness);
      expect(screen.getByText('errors_dashboard_title')).toBeInTheDocument();
      expect(screen.queryByText('dashboard_empty_acquisitions')).not.toBeInTheDocument();

      invoke.mockResolvedValue({ items: [], totalValue: null });
      await fireEvent.click(screen.getByRole('button', { name: 'errors_retry_page' }));
      expect(await screen.findByText('dashboard_empty_acquisitions')).toBeInTheDocument();
    });
  });

  it('opens the purchase drawer from command center action', async () => {
    const drawers = new GlobalDrawers();

    render(DashboardPageHarness, { drawers });

    const buttons = screen.getAllByRole('button', { name: 'purchase_add' });
    await fireEvent.click(buttons[0]);

    expect(drawers.isPurchaseOpen).toBe(true);
  });

  it('opens wishlist drawer and preloads wishlists when empty', async () => {
    const drawers = new GlobalDrawers();
    mockWishlistState.wishlists = [];

    render(DashboardPageHarness, { drawers });

    const buttons = screen.getAllByRole('button', { name: 'actions_add_wishlist_item' });
    await fireEvent.click(buttons[0]);

    expect(mockWishlistState.fetchWishlists).toHaveBeenCalledTimes(1);
    expect(drawers.isWishlistItemOpen).toBe(true);
  });

  it('checks for due services and logs one for the vehicle that needs it', async () => {
    const drawers = new GlobalDrawers();
    mockDashboardState.dueMaintenance = [
      {
        id: 'card-1',
        ownedRollingStockId: 'owned-1',
        lastMaintenanceDate: null,
        nextMaintenanceDate: '2025-01-01',
        events: [],
        displayInfo: { seriesCode: 'E.444', roadNumber: 'E.444.005' }
      }
    ];
    render(DashboardPageHarness, { drawers });

    expect(mockDashboardState.loadDueMaintenance).toHaveBeenCalledOnce();
    await fireEvent.click(screen.getByRole('button', { name: /log_service: E\.444 E\.444\.005/ }));
    expect(drawers.isMaintenanceOpen).toBe(true);
    expect(drawers.vehicleId).toBe('owned-1');
  });

  it('lists three items that need attention at most, with a link to the others', () => {
    mockDashboardState.dueMaintenance = ['1', '2', '3', '4'].map((id) => ({
      id: `card-${id}`,
      ownedRollingStockId: `owned-${id}`,
      lastMaintenanceDate: null,
      nextMaintenanceDate: '2025-01-01',
      events: [],
      displayInfo: { seriesCode: 'E.444', roadNumber: `E.444.00${id}` }
    }));
    render(DashboardPageHarness);
    expect(screen.getAllByRole('button', { name: /log_service: / })).toHaveLength(3);
    expect(screen.getByRole('link', { name: 'home_attention_all' })).toBeInTheDocument();
  });

  it('does not claim all is well when the due services could not be read', () => {
    mockDashboardState.dueMaintenanceFailed = true;
    render(DashboardPageHarness);

    expect(screen.getByText('home_attention_error')).toBeInTheDocument();
    expect(screen.queryByText('home_attention_empty')).not.toBeInTheDocument();
  });
});
