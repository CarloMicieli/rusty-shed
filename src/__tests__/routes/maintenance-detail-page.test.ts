import { cleanup, fireEvent, render, screen, waitFor } from '@testing-library/svelte';
import { beforeEach, describe, expect, it, vi } from 'vitest';

const mockState = vi.hoisted(() => ({
  card: null as unknown,
  isLoading: false,
  error: null as string | null,
  loadCard: vi.fn().mockResolvedValue(undefined),
  deleteEvent: vi.fn().mockResolvedValue(undefined)
}));

const context = vi.hoisted(() => ({
  drawers: { logMaintenance: vi.fn(), onSaved: vi.fn(() => () => {}) },
  collection: { rawItems: [] as unknown[] }
}));

vi.mock('#lib/state/global-drawers.svelte.ts', () => ({
  getGlobalDrawers: () => context.drawers
}));
vi.mock('#lib/features/dashboard/DashboardState.svelte.ts', () => ({
  getDashboardContext: () => ({ dueMaintenance: [] })
}));
vi.mock('#lib/features/collecting/CollectionState.svelte.ts', () => ({
  getCollectionContext: () => context.collection
}));

vi.mock('#lib/features/maintenance/MaintenanceDetailState.svelte.ts', () => ({
  default: function MockMaintenanceDetailState() {
    return mockState;
  },
  setMaintenanceDetailState: vi.fn()
}));
vi.mock('#lib/state/regional.svelte.ts', () => ({
  regionalManager: { formatDate: (date: string) => `<${date}>` }
}));
vi.mock('$app/navigation', () => ({ goto: vi.fn().mockResolvedValue(undefined) }));
vi.mock('$app/paths', () => ({
  resolve: (path: string) => (path.startsWith('/') ? path : `/${path}`)
}));
vi.mock('#lib/paraglide/messages.js', async (importOriginal) => {
  const actual = (await importOriginal()) as Record<string, unknown>;
  return Object.fromEntries(
    Object.entries(actual).map(([key, value]) => [
      key,
      typeof value === 'function' ? () => key : value
    ])
  );
});

import { goto } from '$app/navigation';
import { page } from '$app/state';
import MaintenanceDetailPage from '../../routes/maintenance/[id]/+page.svelte';

const renderPage = () => render(MaintenanceDetailPage);

describe('routes/maintenance/[id]/+page.svelte', () => {
  beforeEach(() => {
    cleanup();
    vi.clearAllMocks();
    mockState.card = null;
    mockState.isLoading = false;
    mockState.error = null;
    Object.assign(page, {
      url: new URL('http://localhost/maintenance/card-1'),
      params: { id: 'card-1' },
      route: { id: '/maintenance/[id]' },
      status: 200,
      error: null,
      data: {},
      state: {},
      form: undefined
    });
  });

  it('loads the card id on mount and shows the loading state', () => {
    mockState.isLoading = true;
    renderPage();

    expect(screen.getByRole('status', { name: 'maintenance_loading' })).toBeInTheDocument();
    expect(mockState.loadCard).toHaveBeenCalledWith('card-1');
  });

  it('shows the backend error and a retry action', async () => {
    mockState.error = 'Database unavailable';
    renderPage();

    expect(screen.getByText('maintenance_error_load')).toBeInTheDocument();
    expect(screen.getByText('Database unavailable')).toBeInTheDocument();
    await fireEvent.click(screen.getByRole('button', { name: 'maintenance_error_retry' }));
    expect(mockState.loadCard).toHaveBeenCalledTimes(2);
    expect(goto).not.toHaveBeenCalled();
  });

  it('goes back to the list when the card does not exist', async () => {
    renderPage();
    await waitFor(() => expect(goto).toHaveBeenCalledWith('/maintenance'));
  });

  it('renders the vehicle, its history and the hint to set a date', () => {
    mockState.card = {
      id: 'card-1',
      ownedRollingStockId: 'owned-1',
      lastMaintenanceDate: '2026-10-01',
      nextMaintenanceDate: null,
      events: [{ id: 'event-1', datePerformed: '2026-10-01', notes: 'Oiled' }],
      displayInfo: {
        manufacturerName: 'Rivarossi',
        productCode: 'HR2906',
        rollingStockCategory: 'LOCOMOTIVE',
        roadNumber: '656 001',
        seriesCode: 'E656'
      }
    };
    renderPage();

    expect(screen.getByRole('heading', { level: 1 })).toHaveTextContent('E656 656 001');
    expect(screen.getByText('Rivarossi HR2906')).toBeInTheDocument();
    expect(screen.getByText('home_service_unscheduled')).toBeInTheDocument();
    expect(screen.getByText('maintenance_schedule_missing_due_hint')).toBeInTheDocument();
    expect(screen.getByText('Oiled')).toBeInTheDocument();
  });

  it('logs a service for the vehicle of the card', async () => {
    mockState.card = {
      id: 'card-1',
      ownedRollingStockId: 'owned-1',
      lastMaintenanceDate: null,
      nextMaintenanceDate: '2027-01-15',
      events: [],
      displayInfo: null
    };
    renderPage();

    expect(screen.getByText('<2027-01-15>')).toBeInTheDocument();
    await fireEvent.click(screen.getByRole('button', { name: 'collection_panel_log_service' }));
    expect(context.drawers.logMaintenance).toHaveBeenCalledWith('owned-1');
  });
});
