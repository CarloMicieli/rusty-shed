import { cleanup, fireEvent, render, screen, waitFor } from '@testing-library/svelte';
import { beforeEach, describe, expect, it, vi } from 'vitest';

const mockCollectionState = vi.hoisted(() => ({
  fetchCollection: vi.fn().mockResolvedValue(undefined),
  forceRefresh: vi.fn().mockResolvedValue(undefined),
  getItemById: vi.fn()
}));
const mockDashboard = vi.hoisted(() => ({
  dueMaintenance: [] as unknown[],
  loadDueMaintenance: vi.fn().mockResolvedValue(undefined)
}));
const mockCommands = vi.hoisted(() => ({
  getCollectionItemDetails: vi.fn()
}));

vi.mock('$lib/features/collection/CollectionState.svelte', () => ({
  collectionState: mockCollectionState
}));
vi.mock('$lib/features/dashboard/DashboardState.svelte', () => ({
  getDashboardContext: () => mockDashboard
}));
vi.mock('$lib/features/settings/RegionalManager.svelte', () => ({
  regionalManager: { formatDate: (date: string) => date }
}));
vi.mock('$lib/bindings', () => ({ commands: mockCommands }));
vi.mock('$lib/paraglide/runtime.js', () => ({ getLocale: () => 'en' }));
vi.mock('$lib/features/collection/utils/modelViewMapper', () => ({
  toRailwayModel: vi.fn(() => ({ id: 'model-1' }))
}));
vi.mock('$app/navigation', () => ({ goto: vi.fn().mockResolvedValue(undefined) }));
vi.mock('$lib/paraglide/messages.js', async (importOriginal) => {
  const actual = (await importOriginal()) as Record<string, unknown>;
  return Object.fromEntries(
    Object.entries(actual).map(([key, value]) => [
      key,
      typeof value === 'function' ? () => key : value
    ])
  );
});
vi.mock('$lib/components/RailwayModelCard.svelte', () => ({
  default: function RailwayModelCardStub() {}
}));
vi.mock('$lib/components/DetailBackLink.svelte', () => ({
  default: function DetailBackLinkStub() {}
}));
vi.mock('$lib/features/collection/components/CollectionItemSidebar.svelte', () => ({
  default: function CollectionItemSidebarStub() {}
}));

import { page } from '$app/stores';
import CollectionItemPage from '../../routes/collection/[itemId]/+page.svelte';

const collectionItem = {
  id: 'trn:collection-item:item-1',
  railwayModel: {
    railwayModelId: 'trn:railway-model:model-1',
    description: 'Test locomotive'
  },
  removedDate: null,
  rollingStocks: [{ id: 'owned-1', roadNumber: 'E.444.005', series: 'E.444' }],
  purchaseInfo: null
};

describe('routes/collection/[itemId]/+page.svelte', () => {
  beforeEach(() => {
    cleanup();
    vi.clearAllMocks();
    mockDashboard.dueMaintenance = [];
    (page as unknown as { set: (value: unknown) => void }).set({
      url: new URL('http://localhost/collection/item-1'),
      params: { itemId: 'item-1' },
      route: { id: '/collection/[itemId]' },
      status: 200,
      error: null,
      data: {},
      state: {},
      form: undefined
    });
  });

  it('shows the loading state until collection data resolves', () => {
    mockCollectionState.fetchCollection.mockResolvedValue(undefined);
    render(CollectionItemPage);
    expect(screen.getByText('collection_item_loading')).toBeInTheDocument();
  });

  it('shows not-found state when the collection item is missing', async () => {
    mockCollectionState.fetchCollection.mockResolvedValue(undefined);
    mockCollectionState.getItemById.mockReturnValue(undefined);
    render(CollectionItemPage);

    await waitFor(() => {
      expect(screen.getByText('collection_item_not_found')).toBeInTheDocument();
    });
  });

  it('shows unexpected load errors', async () => {
    mockCollectionState.fetchCollection.mockRejectedValue(new Error('Collection unavailable'));
    render(CollectionItemPage);

    await waitFor(() => {
      expect(screen.getByText('Collection unavailable')).toBeInTheDocument();
    });
  });

  it('loads item details and renders the detail layout', async () => {
    mockCollectionState.fetchCollection.mockResolvedValue(undefined);
    mockCollectionState.getItemById.mockReturnValue(collectionItem);
    mockCommands.getCollectionItemDetails.mockResolvedValue({
      model: { id: 'model-1' },
      image: null,
      seller: null
    });
    render(CollectionItemPage);

    await waitFor(() => {
      expect(mockCommands.getCollectionItemDetails).toHaveBeenCalledWith(
        'trn:railway-model:model-1',
        null,
        'en'
      );
    });
  });

  function renderItem(item: object) {
    const openLogMaintenanceDrawer = vi.fn();
    mockCollectionState.fetchCollection.mockResolvedValue(undefined);
    mockCollectionState.getItemById.mockReturnValue(item);
    mockCommands.getCollectionItemDetails.mockResolvedValue({
      model: { id: 'model-1' },
      image: null,
      seller: null
    });
    render(CollectionItemPage, {
      context: new Map([['openLogMaintenanceDrawer', openLogMaintenanceDrawer]])
    });
    return openLogMaintenanceDrawer;
  }

  const dueCard = {
    id: 'card-1',
    ownedRollingStockId: 'owned-1',
    nextMaintenanceDate: '2026-10-01',
    events: []
  };

  it('offers to log a service without a notice when nothing is due', async () => {
    mockDashboard.dueMaintenance = [{ ...dueCard, ownedRollingStockId: 'someone-elses' }];
    const openDrawer = renderItem(collectionItem);

    await fireEvent.click(
      await screen.findByRole('button', { name: 'collection_panel_log_service' })
    );
    expect(openDrawer).toHaveBeenCalledWith('owned-1');
    expect(screen.queryByText('model_service_due_title')).toBeNull();
  });

  it('shows a due service once, with the vehicle that needs it', async () => {
    mockDashboard.dueMaintenance = [{ ...dueCard, ownedRollingStockId: 'owned-2' }];
    const openDrawer = renderItem({
      ...collectionItem,
      rollingStocks: [...collectionItem.rollingStocks, { id: 'owned-2', roadNumber: 'Bn 1' }]
    });

    expect(await screen.findByText('model_service_due_title · Bn 1')).toBeInTheDocument();
    const buttons = screen.getAllByRole('button', { name: 'collection_panel_log_service' });
    expect(buttons).toHaveLength(1);
    await fireEvent.click(buttons[0]);
    expect(openDrawer).toHaveBeenCalledWith('owned-2');
  });

  it('offers no service for a sold model', async () => {
    mockDashboard.dueMaintenance = [dueCard];
    renderItem({ ...collectionItem, removedDate: '2026-11-20' });

    await waitFor(() => expect(mockCommands.getCollectionItemDetails).toHaveBeenCalled());
    await waitFor(() => expect(screen.queryByText('collection_item_loading')).toBeNull());
    expect(screen.queryByRole('button', { name: 'collection_panel_log_service' })).toBeNull();
  });
});
