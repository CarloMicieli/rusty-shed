import { describe, it, expect, vi, beforeEach } from 'vitest';
import { fireEvent, render, screen, waitFor } from '@testing-library/svelte';

// ── Mocks ────────────────────────────────────────────────────

vi.mock('#lib/state/global-drawers.svelte.ts', () => ({
  getGlobalDrawers: () => context.drawers
}));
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

const context = vi.hoisted(() => ({
  drawers: { logMaintenance: vi.fn(), onSaved: vi.fn(() => () => {}) },
  collection: { rawItems: [] as unknown[] }
}));

vi.mock('#lib/features/dashboard/DashboardState.svelte.ts', () => ({
  getDashboardContext: () => ({ dueMaintenance: [] })
}));
vi.mock('#lib/features/collecting/CollectionState.svelte.ts', () => ({
  getCollectionContext: () => context.collection
}));

// Mutable shared state object so individual tests can tweak behaviour
const mockStateInstance = vi.hoisted(() => ({
  cards: [] as {
    id: string;
    ownedRollingStockId: string;
    nextMaintenanceDate: string | null;
    events: unknown[];
  }[],
  isLoading: false,
  error: null as string | null,
  hasCards: false,
  loadCards: vi.fn().mockResolvedValue(undefined),
  retry: vi.fn().mockResolvedValue(undefined)
}));

vi.mock('#lib/features/maintenance/MaintenanceState.svelte.ts', () => ({
  default: function MockMaintenanceState() {
    return mockStateInstance;
  },
  setMaintenanceState: vi.fn(),
  getMaintenanceState: vi.fn(() => mockStateInstance)
}));

// ── Test target ───────────────────────────────────────────────

import MaintenancePage from '../../routes/maintenance/+page.svelte';

const renderPage = () => render(MaintenancePage);

const card = (id: string, nextMaintenanceDate: string | null) => ({
  id,
  ownedRollingStockId: `owned-${id}`,
  nextMaintenanceDate,
  events: []
});

describe('routes/maintenance/+page.svelte', () => {
  beforeEach(() => {
    vi.clearAllMocks();
    mockStateInstance.cards = [];
    mockStateInstance.isLoading = false;
    mockStateInstance.error = null;
    mockStateInstance.hasCards = false;
    mockStateInstance.loadCards = vi.fn().mockResolvedValue(undefined);
  });

  function showCards(...cards: ReturnType<typeof card>[]) {
    mockStateInstance.cards = cards;
    mockStateInstance.hasCards = cards.length > 0;
  }

  it('renders without throwing', () => {
    expect(() => renderPage()).not.toThrow();
  });

  it('announces that data is loading', () => {
    mockStateInstance.isLoading = true;
    renderPage();
    expect(screen.getByRole('status', { name: 'maintenance_loading' })).toBeInTheDocument();
  });

  it('keeps the list on screen while it reloads', () => {
    showCards(card('1', '2020-01-01'));
    mockStateInstance.isLoading = true;
    renderPage();
    expect(screen.queryByRole('status')).not.toBeInTheDocument();
    expect(screen.getByRole('listitem')).toBeInTheDocument();
  });

  it('shows an error state with retry when error is set', async () => {
    mockStateInstance.error = 'Database error';
    renderPage();
    expect(screen.getByText('maintenance_error_load')).toBeInTheDocument();
    await fireEvent.click(screen.getByText('maintenance_error_retry'));
    expect(mockStateInstance.retry).toHaveBeenCalledOnce();
  });

  it('shows the empty state, without header actions, when there are no cards', () => {
    renderPage();
    expect(screen.getByText('maintenance_empty_title')).toBeInTheDocument();
    expect(screen.queryByText('collection_panel_log_service')).not.toBeInTheDocument();
  });

  it('groups the cards into due, upcoming and without a date', () => {
    showCards(card('1', '2020-01-01'), card('2', '2999-01-01'), card('3', null));
    renderPage();
    expect(screen.getByRole('region', { name: /maintenance_group_due/ })).toBeInTheDocument();
    expect(screen.getByRole('region', { name: /maintenance_group_upcoming/ })).toBeInTheDocument();
    expect(screen.getByRole('region', { name: /home_service_unscheduled/ })).toBeInTheDocument();
    expect(screen.getAllByRole('listitem')).toHaveLength(3);
  });

  it('says so when nothing is due', () => {
    showCards(card('2', '2999-01-01'));
    renderPage();
    expect(screen.getByText('maintenance_group_due_empty')).toBeInTheDocument();
  });

  it('opens the log drawer for the vehicle of a row', async () => {
    showCards(card('1', '2020-01-01'));
    renderPage();
    await fireEvent.click(screen.getByRole('button', { name: /^collection_panel_log_service: / }));
    expect(context.drawers.logMaintenance).toHaveBeenCalledWith('owned-1');
  });

  it('calls loadCards on mount', async () => {
    renderPage();
    await waitFor(() => {
      expect(mockStateInstance.loadCards).toHaveBeenCalledOnce();
    });
  });

  it('shows the page title', () => {
    renderPage();
    expect(screen.getByText('maintenance_title')).toBeInTheDocument();
  });
});
