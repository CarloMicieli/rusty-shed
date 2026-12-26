import { describe, it, expect, vi, beforeEach } from 'vitest';
import { fireEvent, render, screen, waitFor } from '@testing-library/svelte';

// ── Mocks ────────────────────────────────────────────────────

vi.mock('#lib/features/collecting/CollectionState.svelte.ts', async (importOriginal) =>
  (await import('../mocks/collection-context')).withCollectionContext(importOriginal)
);
vi.mock('@tauri-apps/api/core', () => ({ invoke: vi.fn() }));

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
    isLoading: false,
    data: null as null | { totals: null; purchaseGroups: [] },
    budgetData: null as null | object,
    load: vi.fn().mockResolvedValue(undefined),
    loadBudget: vi.fn().mockResolvedValue(undefined),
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
  setDashboardContext: vi.fn(),
  createDashboardState: vi.fn(() => mockDashboardState)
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

import { GlobalDrawers } from '#lib/state/global-drawers.svelte.ts';
import DashboardPageHarness from './DashboardPageHarness.svelte';

describe('routes/dashboard/+page.svelte', () => {
  beforeEach(() => {
    vi.clearAllMocks();
    mockDashboardState.isLoading = false;
    mockDashboardState.data = null;
    mockDashboardState.budgetData = null;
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

  it('charts the spending of the year, once there is any', () => {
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
    mockDashboardState.budgetData = spending(0);
    const { unmount } = render(DashboardPageHarness);
    expect(screen.queryByRole('link', { name: /budget_spent_year/ })).not.toBeInTheDocument();
    unmount();

    mockDashboardState.budgetData = spending(1000);
    render(DashboardPageHarness);
    const chart = screen.getByRole('link', { name: /budget_spent_year/ });
    expect(chart).toHaveAttribute('href', '/finance');
    expect(chart).toHaveTextContent('€30.00');
    expect(screen.getByTitle('January: €10.00').querySelector('[style*="50%"]')).not.toBeNull();
    expect(screen.getByTitle('February: €20.00').querySelector('[style*="100%"]')).not.toBeNull();
  });

  it('charts the spending of the previous years', () => {
    mockDashboardState.budgetData = {
      currency: 'EUR',
      remainingAmount: null,
      totalAvailable: null,
      monthlySpending: [],
      yearlySpending: [
        { year: 2025, amount: 1000, accessoriesAmount: 0, decodersAmount: 0, currency: 'EUR' }
      ]
    };
    render(DashboardPageHarness);
    expect(screen.getByRole('region', { name: 'home_yearly_spending' })).toBeInTheDocument();
  });

  it('shows a loading skeleton while isLoading is true', () => {
    mockDashboardState.isLoading = true;
    const { container } = render(DashboardPageHarness);
    // Loading state renders skeleton divs
    const skeletons = container.querySelectorAll('.skeleton, .animate-pulse, [class*="animate"]');
    expect(skeletons.length).toBeGreaterThan(0);
  });

  it('shows empty-acquisitions message when data has no purchase groups', async () => {
    mockDashboardState.isLoading = false;
    mockDashboardState.data = { totals: null, purchaseGroups: [] };
    render(DashboardPageHarness);
    await waitFor(() => {
      expect(screen.getByText('dashboard_empty_acquisitions')).toBeInTheDocument();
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

  it('does not claim all is well when the due services could not be read', () => {
    mockDashboardState.dueMaintenanceFailed = true;
    render(DashboardPageHarness);

    expect(screen.getByText('home_attention_error')).toBeInTheDocument();
    expect(screen.queryByText('home_attention_empty')).not.toBeInTheDocument();
  });
});
