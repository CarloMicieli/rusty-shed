import { describe, it, expect, vi, beforeEach } from 'vitest';
import { cleanup, fireEvent, render, screen, waitFor } from '@testing-library/svelte';

// ── Mocks ────────────────────────────────────────────────────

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

const mockCollectionState = vi.hoisted(() => ({
  collection: null,
  isLoading: false,
  error: null,
  filters: {
    query: '',
    scale: null,
    scales: new Set<string>(),
    companies: new Set<string>(),
    categories: new Set<string>(),
    epochs: new Set<string>(),
    tags: new Set<string>(),
    statuses: new Set<string>()
  },
  filteredItems: [] as unknown[],
  visibleItems: [] as unknown[],
  items: [],
  summary: null,
  availableTags: [] as string[],
  availableScaleIds: [] as string[],
  availableCompanies: [] as string[],
  availableCategories: [] as string[],
  availableEpochs: [] as string[],
  hasActiveFilters: false,
  activeFilterCount: 0,
  statusCounts: { active: 5, preordered: 2, sold: 1 },
  categoryCounts: {} as Record<string, number>,
  filterCount: 0,
  fetchCollection: vi.fn().mockResolvedValue(undefined),
  setFilter: vi.fn(),
  setQuery: vi.fn(),
  setScale: vi.fn(),
  toggleTag: vi.fn(),
  toggleScale: vi.fn(),
  toggleCompany: vi.fn(),
  toggleCategory: vi.fn(),
  toggleEpoch: vi.fn(),
  clearFilters: vi.fn(),
  toggleStatus: vi.fn(),
  deleteItem: vi.fn().mockResolvedValue(undefined),
  addItem: vi.fn(),
  updateItem: vi.fn()
}));

const mockCommands = vi.hoisted(() => ({
  getCollectionStats: vi.fn()
}));

const mockGoto = vi.hoisted(() => vi.fn().mockResolvedValue(undefined));

vi.mock('#lib/bindings.ts', () => ({ commands: mockCommands }));
vi.mock('$app/navigation', () => ({ goto: mockGoto }));

// Provide a stable mock context so CollectionDashboard renders without the
// full context hierarchy from the layout.
vi.mock('#lib/features/collecting/CollectionState.svelte.ts', () => ({
  getCollectionContext: () => mockCollectionState,
  setCollectionContext: vi.fn(),
  availableScales: [{ id: 'H0', display: 'H0 (1:87)' }]
}));

vi.mock('#lib/features/collecting/components/AddCollectionItemDrawer.svelte', () => ({
  default: function AddCollectionItemDrawerStub() {}
}));

vi.mock('#lib/features/catalog/components/RailwayModelPreviewCard.svelte', () => ({
  default: function RailwayModelPreviewCardStub() {}
}));

vi.mock('#lib/components/PageHeader.svelte', () => ({
  default: function PageHeaderStub() {}
}));

vi.mock('#lib/components/VirtualGrid.svelte', () => ({
  default: function VirtualGridStub() {}
}));

vi.mock('#lib/features/collecting/components/CollectionTableView.svelte', () => ({
  default: function CollectionTableViewStub() {}
}));

// ── Test target ───────────────────────────────────────────────

import CollectionPage from '../../routes/collection/+page.svelte';

describe('routes/collection/+page.svelte', () => {
  beforeEach(() => {
    cleanup();
    vi.clearAllMocks();
    mockCollectionState.collection = null;
    mockCollectionState.isLoading = false;
    mockCollectionState.error = null;
    mockCollectionState.filters = {
      query: '',
      scale: null,
      scales: new Set<string>(),
      companies: new Set<string>(),
      categories: new Set<string>(),
      epochs: new Set<string>(),
      tags: new Set<string>(),
      statuses: new Set<string>()
    };
    mockCollectionState.filteredItems = [];
    mockCollectionState.visibleItems = [];
    mockCollectionState.summary = null;
    mockCollectionState.availableTags = [];
    mockCollectionState.availableScaleIds = [];
    mockCollectionState.availableCompanies = [];
    mockCollectionState.availableCategories = [];
    mockCollectionState.availableEpochs = [];
    mockCollectionState.hasActiveFilters = false;
    mockCollectionState.activeFilterCount = 0;
    mockCollectionState.fetchCollection.mockResolvedValue(undefined);
    mockCommands.getCollectionStats.mockResolvedValue({
      preorderedCount: 2,
      activeCount: 5,
      soldCount: 1,
      investmentAtRiskAmount: 0,
      investmentAtRiskCurrency: null,
      realizedProfitAmount: 0
    });
  });

  it('renders without throwing', () => {
    expect(() => render(CollectionPage)).not.toThrow();
  });

  it('mounts the CollectionDashboard feature component', () => {
    // The page is a thin wrapper — it renders CollectionDashboard which uses
    // the collection context. Just ensure the DOM is non-empty.
    const { container } = render(CollectionPage);
    expect(container).toBeDefined();
  });

  it('shows loading skeletons and invokes collection loading on mount', async () => {
    mockCollectionState.isLoading = true;
    render(CollectionPage);

    await waitFor(() => expect(mockCollectionState.fetchCollection).toHaveBeenCalledOnce());
    expect(document.querySelectorAll('[aria-label="collection_loading_card"]')).toHaveLength(6);
  });

  it('shows the empty state and exposes the add action', () => {
    render(CollectionPage);
    expect(screen.getByText('collection_add_first')).toBeInTheDocument();
  });

  it('shows no-results state and clears filters', async () => {
    mockCollectionState.visibleItems = [{ id: 'item-1' }];
    mockCollectionState.filteredItems = [];
    mockCollectionState.hasActiveFilters = true;
    render(CollectionPage);

    expect(screen.getByText('collection_no_results')).toBeInTheDocument();
    await fireEvent.click(screen.getByRole('button', { name: 'collection_clear_filters' }));
    expect(mockCollectionState.clearFilters).toHaveBeenCalledOnce();
  });

  it('renders a badge for each active filter, apart from the categories, and removes it', async () => {
    mockCollectionState.visibleItems = [{ id: 'item-1' }];
    mockCollectionState.filteredItems = [{ id: 'item-1' }];
    mockCollectionState.hasActiveFilters = true;
    mockCollectionState.availableScaleIds = ['H0'];
    mockCollectionState.filters.scales = new Set(['H0']);
    mockCollectionState.filters.companies = new Set(['Roco']);
    mockCollectionState.filters.categories = new Set(['LOCOMOTIVES']);
    mockCollectionState.filters.epochs = new Set(['VI']);
    mockCollectionState.filters.statuses = new Set(['sold']);
    render(CollectionPage);

    const removeButtons = screen.getAllByRole('button', { name: 'collection_remove_filter' });
    expect(removeButtons).toHaveLength(4);

    await fireEvent.click(removeButtons[0]);
    expect(mockCollectionState.toggleStatus).toHaveBeenCalledWith('sold');
    await fireEvent.click(removeButtons[1]);
    expect(mockCollectionState.toggleScale).toHaveBeenCalledWith('H0');
    await fireEvent.click(removeButtons[2]);
    expect(mockCollectionState.toggleCompany).toHaveBeenCalledWith('Roco');
    await fireEvent.click(removeButtons[3]);
    expect(mockCollectionState.toggleEpoch).toHaveBeenCalledWith('VI');

    const category = screen.getByRole('button', { name: /locomotives/i });
    expect(category).toHaveAttribute('aria-pressed', 'true');
    await fireEvent.click(category);
    expect(mockCollectionState.toggleCategory).toHaveBeenCalledWith('LOCOMOTIVES');
  });

  it('selects several statuses from the status menu', async () => {
    mockCollectionState.visibleItems = [{ id: 'item-1' }];
    mockCollectionState.filteredItems = [{ id: 'item-1' }];
    render(CollectionPage);

    await fireEvent.click(screen.getByRole('button', { name: /^collection_filter_status/ }));
    await fireEvent.click(await screen.findByRole('checkbox', { name: /status_preordered/ }));
    expect(mockCollectionState.toggleStatus).toHaveBeenCalledWith('preordered');

    await fireEvent.click(screen.getByRole('checkbox', { name: /status_sold/ }));
    expect(mockCollectionState.toggleStatus).toHaveBeenCalledWith('sold');
  });

  it('filters by category from chips that show how many models each has', async () => {
    mockCollectionState.visibleItems = [{ id: 'item-1' }];
    mockCollectionState.filteredItems = [{ id: 'item-1' }];
    mockCollectionState.availableCategories = ['LOCOMOTIVES'];
    mockCollectionState.categoryCounts = { LOCOMOTIVES: 4 };
    render(CollectionPage);

    await fireEvent.click(screen.getByRole('button', { name: /category.*locomotives 4/i }));
    expect(mockCollectionState.toggleCategory).toHaveBeenCalledWith('LOCOMOTIVES');
  });

  it('has the count next to the categories, and no sort menu in either view', async () => {
    mockCollectionState.visibleItems = [{ id: 'item-1' }];
    mockCollectionState.filteredItems = [{ id: 'item-1' }];
    mockCollectionState.availableCategories = ['LOCOMOTIVES'];
    render(CollectionPage);

    const categories = screen.getByRole('group', { name: 'controlpanel_section_categories' });
    expect(categories.nextElementSibling?.firstElementChild).toBe(
      screen.getByText('collection_result_count')
    );
    for (const view of ['view_grid', 'view_table']) {
      await fireEvent.click(screen.getByTitle(view));
      expect(screen.queryByRole('combobox')).not.toBeInTheDocument();
    }
  });

  it('switches between grid and table view modes', async () => {
    mockCollectionState.visibleItems = [{ id: 'item-1' }];
    mockCollectionState.filteredItems = [{ id: 'item-1' }];
    render(CollectionPage);

    await fireEvent.click(screen.getByTitle('view_table'));
    expect(screen.getByTitle('view_table')).toHaveAttribute('aria-pressed', 'true');

    await fireEvent.click(screen.getByTitle('view_grid'));
    expect(screen.getByTitle('view_grid')).toHaveAttribute('aria-pressed', 'true');
  });

  it('keeps filters closed until asked, then toggles every filter group', async () => {
    mockCollectionState.visibleItems = [{ id: 'item-1' }];
    mockCollectionState.filteredItems = [{ id: 'item-1' }];
    mockCollectionState.availableCompanies = ['FS'];
    mockCollectionState.availableEpochs = ['IV'];
    render(CollectionPage);

    expect(screen.queryByRole('dialog')).not.toBeInTheDocument();
    await fireEvent.click(screen.getByRole('button', { name: 'collection_filters_title' }));
    await screen.findByRole('dialog', { name: 'collection_filters_title' });

    await fireEvent.click(screen.getByRole('button', { name: 'FS' }));
    expect(mockCollectionState.toggleCompany).toHaveBeenCalledWith('FS');
    await fireEvent.click(screen.getByRole('button', { name: 'IV' }));
    expect(mockCollectionState.toggleEpoch).toHaveBeenCalledWith('IV');
    await fireEvent.click(screen.getByRole('button', { name: /^collection_filter_status_sold/ }));
    expect(mockCollectionState.toggleStatus).toHaveBeenCalledWith('sold');

    await fireEvent.click(screen.getByRole('button', { name: 'collection_filters_show_results' }));
    await waitFor(() => expect(screen.queryByRole('dialog')).not.toBeInTheDocument());
  });

  it('searches the collection from the mobile toolbar', async () => {
    mockCollectionState.visibleItems = [{ id: 'item-1' }];
    render(CollectionPage);

    await fireEvent.input(screen.getByRole('searchbox'), { target: { value: 'E.444' } });
    expect(mockCollectionState.setQuery).toHaveBeenCalledWith('E.444');
  });
});
