import { beforeEach, describe, expect, it, vi } from 'vitest';
import { render, screen, waitFor } from '@testing-library/svelte';
import userEvent from '@testing-library/user-event';
import type { CollectionItemView } from '#lib/bindings.ts';

const goto = vi.hoisted(() => vi.fn());
const item = vi.hoisted(() => ({
  id: 'trn:collection-item:e444',
  railwayModel: {
    railwayModelId: 'trn:model:e444',
    manufacturer: 'ACME',
    productCode: '60001',
    description: 'E.444 Tartaruga',
    category: 'LOCOMOTIVES',
    scale: 'H0',
    powerMethod: 'DC',
    epoch: 'IV'
  },
  purchaseInfo: null,
  purchaseCondition: null,
  rollingStocks: []
}));
const collectionState = vi.hoisted(() => ({
  isLoading: false,
  filters: {
    query: '',
    scales: new Set(),
    companies: new Set(),
    categories: new Set(),
    epochs: new Set(),
    tags: new Set(),
    statuses: new Set()
  },
  filteredItems: [item] as unknown as CollectionItemView[],
  visibleItems: [item] as unknown as CollectionItemView[],
  availableScaleIds: [],
  availableCompanies: [],
  availableCategories: [],
  availableEpochs: [],
  hasActiveFilters: false,
  activeFilterCount: 0,
  statusCounts: { active: 1, preordered: 0, sold: 0 },
  categoryCounts: {},
  fetchCollection: vi.fn().mockResolvedValue(undefined),
  deleteItem: vi.fn().mockResolvedValue({ ok: true, data: '1' })
}));

vi.mock('#lib/state/global-drawers.svelte.ts', () => ({
  getGlobalDrawers: () => ({ logMaintenance: vi.fn() })
}));
vi.mock('$app/navigation', () => ({ goto }));
vi.mock('#lib/bindings.ts', () => ({
  commands: { getRailwayModelImage: vi.fn().mockResolvedValue(null) }
}));
vi.mock('#lib/features/collecting/CollectionState.svelte.ts', () => ({
  getCollectionContext: () => collectionState,
  availableScales: []
}));
vi.mock('#lib/features/collecting/components/AddCollectionItemDrawer.svelte', () => ({
  default: function AddCollectionItemDrawerStub() {}
}));

import CollectionDashboard from '#lib/features/collecting/CollectionDashboard.svelte';

describe('the cards of the collection, used with the keyboard', () => {
  beforeEach(() => vi.clearAllMocks());

  async function renderGrid() {
    const user = userEvent.setup();
    render(CollectionDashboard);
    await user.click(screen.getByRole('button', { name: 'Grid view' }));
    const deleteButton = await screen.findByRole('button', { name: 'Delete model' });
    return { user, deleteButton };
  }

  it.each(['{Enter}', ' '])('asks before deleting when %j is pressed on Delete', async (key) => {
    const { user, deleteButton } = await renderGrid();

    deleteButton.focus();
    await user.keyboard(key);

    const dialog = await screen.findByRole('alertdialog');
    expect(dialog).toHaveTextContent('E.444 Tartaruga');
    expect(goto).not.toHaveBeenCalled();
    expect(collectionState.deleteItem).not.toHaveBeenCalled();

    await user.click(screen.getByRole('button', { name: 'Delete' }));
    await waitFor(() => expect(collectionState.deleteItem).toHaveBeenCalledWith(item.id));
    expect(goto).not.toHaveBeenCalled();
  });

  it.each(['{Enter}', ' '])('opens the model when %j is pressed on the card', async (key) => {
    const { user, deleteButton } = await renderGrid();

    deleteButton.closest<HTMLElement>('[role="button"]')?.focus();
    await user.keyboard(key);

    expect(goto).toHaveBeenCalledExactlyOnceWith('/collection/e444');
  });
});
