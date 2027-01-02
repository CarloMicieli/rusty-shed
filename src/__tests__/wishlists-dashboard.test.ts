import { cleanup, fireEvent, render, screen, waitFor } from '@testing-library/svelte';
import userEvent from '@testing-library/user-event';
import { beforeEach, describe, expect, it, vi } from 'vitest';

const mockWishlistState = vi.hoisted(() => ({
  wishlists: [] as unknown[],
  activeWishlist: null as unknown,
  activeWishlistId: null as string | null,
  defaultWishlist: null as unknown,
  wishlistItems: [] as unknown[],
  isLoading: false,
  fetchWishlists: vi.fn().mockResolvedValue(undefined),
  createWishlist: vi.fn().mockResolvedValue({ ok: true, data: { id: 'new' } }),
  selectWishlist: vi.fn().mockResolvedValue(undefined),
  deleteWishlist: vi.fn().mockResolvedValue({ ok: true, data: null }),
  renameWishlist: vi.fn().mockResolvedValue({ ok: true, data: null }),
  setDefaultWishlist: vi.fn().mockResolvedValue({ ok: true, data: null }),
  updateItem: vi.fn().mockResolvedValue({ ok: true, data: null }),
  removeItem: vi.fn().mockResolvedValue({ ok: true, data: null }),
  moveItemToList: vi.fn().mockResolvedValue({ ok: true, data: null }),
  retry: vi.fn().mockResolvedValue(undefined),
  error: null as unknown
}));
const mockGoto = vi.hoisted(() => vi.fn());
const mockGridView = vi.hoisted(() => vi.fn());
const mockTableView = vi.hoisted(() => vi.fn());

vi.mock('#lib/features/wishlists/WishlistState.svelte.ts', () => ({
  getWishlistContext: () => mockWishlistState
}));
vi.mock('$app/navigation', () => ({ goto: mockGoto }));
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
vi.mock('#lib/components/PageHeader.svelte', () => ({
  default: function PageHeaderStub() {}
}));
vi.mock('#lib/features/wishlists/components/WishlistItems.svelte', () => ({
  default: mockGridView
}));
vi.mock('#lib/features/wishlists/components/WishlistTableView.svelte', () => ({
  default: mockTableView
}));
vi.mock('#lib/features/wishlists/AddWishlistItemDrawer.svelte', () => ({
  default: function AddWishlistItemDrawerStub() {}
}));
vi.mock('#lib/features/wishlists/components/PurchaseDialog.svelte', () => ({
  default: function PurchaseDialogStub() {}
}));

import { page } from '$app/state';
import WishlistsDashboard from '#lib/features/wishlists/WishlistsDashboard.svelte';

describe('WishlistsDashboard', () => {
  beforeEach(() => {
    cleanup();
    vi.clearAllMocks();
    mockWishlistState.wishlists = [];
    mockWishlistState.activeWishlist = null;
    mockWishlistState.activeWishlistId = null;
    mockWishlistState.defaultWishlist = null;
    mockWishlistState.wishlistItems = [];
    mockWishlistState.isLoading = false;
    mockWishlistState.error = null;
    Object.assign(page, {
      url: new URL('http://localhost/wishlists'),
      params: {},
      route: { id: '/wishlists' },
      status: 200,
      error: null,
      data: {},
      state: {},
      shallow: null,
      form: undefined
    });
  });

  it('loads wishlists on mount', async () => {
    render(WishlistsDashboard);
    await waitFor(() => expect(mockWishlistState.fetchWishlists).toHaveBeenCalledOnce());
  });

  it('shows loading skeletons while wishlists are loading', () => {
    mockWishlistState.isLoading = true;
    const { container } = render(WishlistsDashboard);
    expect(container.querySelectorAll('.animate-pulse')).toHaveLength(8);
  });

  it('shows the empty state and creates the first wishlist', async () => {
    render(WishlistsDashboard);
    expect(screen.getByText('wishlists_empty_title')).toBeInTheDocument();

    await fireEvent.click(screen.getByRole('button', { name: 'wishlists_create_button' }));
    expect(mockWishlistState.createWishlist).toHaveBeenCalledWith('wishlists_default_name (1)');
  });

  it('offers to load again after a failure, instead of a first list', async () => {
    mockWishlistState.error = { kind: 'database', message: 'locked', retryable: true };
    render(WishlistsDashboard);

    expect(screen.getByRole('alert')).toHaveTextContent('wishlists_error_load');
    expect(screen.queryByText('wishlists_empty_title')).not.toBeInTheDocument();
    await fireEvent.click(screen.getByRole('button', { name: 'maintenance_error_retry' }));
    expect(mockWishlistState.retry).toHaveBeenCalledOnce();
  });

  it('shows active-wishlist content in grid mode', () => {
    mockWishlistState.wishlists = [{ id: 'wishlist-1', name: 'Main', isDefault: true }];
    mockWishlistState.activeWishlist = mockWishlistState.wishlists[0];
    mockWishlistState.activeWishlistId = 'wishlist-1';
    render(WishlistsDashboard);

    expect(screen.getByTitle('wishlist_view_grid')).toBeInTheDocument();
    expect(screen.getByTitle('wishlist_view_table')).toBeInTheDocument();
  });

  it('switches the layout as soon as a view icon is clicked', async () => {
    mockWishlistState.wishlists = [{ id: 'wishlist-1', name: 'Main', isDefault: true }];
    mockWishlistState.activeWishlist = mockWishlistState.wishlists[0];
    mockWishlistState.activeWishlistId = 'wishlist-1';
    mockWishlistState.wishlistItems = [
      { id: 'item-1', status: 'WANTED', priority: 'NORMAL', desiredPrice: null }
    ];
    render(WishlistsDashboard);
    const gridButton = screen.getByTitle('wishlist_view_grid');
    const tableButton = screen.getByTitle('wishlist_view_table');
    expect(mockGridView).toHaveBeenCalledTimes(1);
    expect(mockTableView).not.toHaveBeenCalled();

    // Like the real one, the mocked shallow `goto` leaves `page.url` as it was
    await fireEvent.click(tableButton);
    await waitFor(() => expect(tableButton).toHaveAttribute('aria-pressed', 'true'));
    expect(gridButton).toHaveAttribute('aria-pressed', 'false');
    expect(mockTableView).toHaveBeenCalledTimes(1);
    expect(mockGoto).toHaveBeenLastCalledWith('/wishlists?view=table', {
      shallow: true,
      replace: true,
      state: {}
    });

    await fireEvent.click(gridButton);
    await waitFor(() => expect(gridButton).toHaveAttribute('aria-pressed', 'true'));
    expect(tableButton).toHaveAttribute('aria-pressed', 'false');
    expect(mockGridView).toHaveBeenCalledTimes(2);
    expect(mockGoto).toHaveBeenLastCalledWith('/wishlists?view=grid', {
      shallow: true,
      replace: true,
      state: {}
    });
  });

  it('opens in the view given by the URL', () => {
    Object.assign(page, {
      url: new URL('http://localhost/wishlists?view=table'),
      state: {}
    });
    mockWishlistState.wishlists = [{ id: 'wishlist-1', name: 'Main', isDefault: true }];
    mockWishlistState.activeWishlist = mockWishlistState.wishlists[0];
    mockWishlistState.activeWishlistId = 'wishlist-1';
    render(WishlistsDashboard);

    expect(screen.getByTitle('wishlist_view_table')).toHaveAttribute('aria-pressed', 'true');
  });

  it('keeps the chosen view when the user goes back to it', () => {
    // SvelteKit restores the first URL of the page, and gives the one of the shallow `goto` apart
    Object.assign(page, {
      shallow: { params: {}, route: null, url: new URL('http://localhost/wishlists?view=table') }
    });
    mockWishlistState.wishlists = [{ id: 'wishlist-1', name: 'Main', isDefault: true }];
    mockWishlistState.activeWishlist = mockWishlistState.wishlists[0];
    mockWishlistState.activeWishlistId = 'wishlist-1';
    render(WishlistsDashboard);

    expect(screen.getByTitle('wishlist_view_table')).toHaveAttribute('aria-pressed', 'true');
  });

  it('offers add-model drawer action when active wishlist exists', async () => {
    mockWishlistState.wishlists = [{ id: 'wishlist-1', name: 'Main', isDefault: true }];
    mockWishlistState.activeWishlist = mockWishlistState.wishlists[0];
    mockWishlistState.activeWishlistId = 'wishlist-1';
    render(WishlistsDashboard);

    expect(screen.getByTitle('wishlist_view_table')).toBeInTheDocument();
  });

  describe('with a list open', () => {
    const main = { id: 'wishlist-1', name: 'Main', isDefault: true, count: 3, openCount: 2 };
    const fair = { id: 'wishlist-2', name: 'Fair', isDefault: false, count: 0, openCount: 0 };
    const item = (id: string, status: string, amount: number | null) => ({
      id,
      railwayModelId: `model-${id}`,
      railwayModel: {
        manufacturer: 'Roco',
        productCode: id,
        description: id === 'untitled' ? '' : `Model ${id}`
      },
      priority: 'NORMAL',
      status,
      desiredPrice: amount === null ? null : { amount, currency: 'EUR' },
      purchasedPrice: null,
      trackedPrices: []
    });

    beforeEach(() => {
      mockWishlistState.wishlists = [main, fair];
      mockWishlistState.activeWishlist = main;
      mockWishlistState.activeWishlistId = main.id;
    });

    it('keeps bought models out of the total and in their own section', () => {
      mockWishlistState.wishlistItems = [
        item('a', 'WANTED', 25000),
        item('b', 'ON_ORDER', 18000),
        item('c', 'PURCHASED', 9000)
      ];
      render(WishlistsDashboard);

      // In the total, and in the split by priority
      expect(screen.getAllByText(/430[.,]00/)).toHaveLength(2);
      expect(screen.getByText('wishlists_closed_section')).toBeInTheDocument();
    });

    it.each([
      ['a', 'Model a'],
      ['untitled', 'model-untitled']
    ])('names the model before removing item %s', async (id, name) => {
      mockWishlistState.wishlistItems = [item(id, 'WANTED', null)];
      render(WishlistsDashboard);
      mockGridView.mock.calls[0][1].onRemove(id);

      expect(await screen.findByRole('alertdialog')).toHaveTextContent(name);
      await fireEvent.click(
        screen.getByRole('button', { name: 'wishlists_remove_item_confirm_action' })
      );
      expect(mockWishlistState.removeItem).toHaveBeenCalledWith('wishlist-1', id);
    });

    it('changes only the priority of an item', async () => {
      mockWishlistState.wishlistItems = [item('a', 'WANTED', 25000)];
      render(WishlistsDashboard);
      mockGridView.mock.calls[0][1].onPriorityChange('a', 'HIGH');

      await waitFor(() =>
        expect(mockWishlistState.updateItem).toHaveBeenCalledWith({
          wishlistId: 'wishlist-1',
          itemId: 'a',
          priority: 'HIGH'
        })
      );
    });

    it('counts on the tab only the models still to buy', () => {
      render(WishlistsDashboard);
      expect(screen.getByRole('button', { name: /Main/ })).toHaveTextContent(/Main\s*2$/);
    });

    it('switches list from the tabs', async () => {
      render(WishlistsDashboard);
      await fireEvent.click(screen.getByRole('button', { name: /Fair/ }));
      expect(mockWishlistState.selectWishlist).toHaveBeenCalledWith('wishlist-2');
    });

    it('asks before deleting a list', async () => {
      const user = userEvent.setup();
      render(WishlistsDashboard);

      await user.click(screen.getByRole('button', { name: 'wishlists_list_actions' }));
      await user.click(
        await screen.findByRole('menuitem', { name: 'wishlist_header_delete_list' })
      );

      const confirm = await screen.findByRole('button', { name: 'common_delete' });
      expect(mockWishlistState.deleteWishlist).not.toHaveBeenCalled();
      await user.click(confirm);
      await waitFor(() =>
        expect(mockWishlistState.deleteWishlist).toHaveBeenCalledWith('wishlist-1')
      );
    });

    it('refuses the name of another list', async () => {
      const user = userEvent.setup();
      mockWishlistState.wishlists = [
        ...mockWishlistState.wishlists,
        { id: 'wishlist-3', name: 'Christmas', isDefault: false, count: 0, openCount: 0 }
      ];
      render(WishlistsDashboard);

      await user.click(screen.getByRole('button', { name: 'wishlists_list_actions' }));
      await user.click(await screen.findByRole('menuitem', { name: 'wishlist_header_rename' }));
      const input = await screen.findByRole('textbox', { name: 'wishlists_rename_label' });
      expect(input).not.toBeInvalid();
      await user.clear(input);
      await user.type(input, ' christmas{Enter}');

      expect(input).toBeInvalid();
      expect(input).toHaveAccessibleDescription('wishlists_name_taken');
      expect(mockWishlistState.renameWishlist).not.toHaveBeenCalled();

      await user.type(input, ' 2026{Enter}');
      await waitFor(() =>
        expect(mockWishlistState.renameWishlist).toHaveBeenCalledWith(
          'wishlist-1',
          'christmas 2026'
        )
      );
    });

    it('renames the open list', async () => {
      const user = userEvent.setup();
      render(WishlistsDashboard);

      await user.click(screen.getByRole('button', { name: 'wishlists_list_actions' }));
      await user.click(await screen.findByRole('menuitem', { name: 'wishlist_header_rename' }));
      const input = await screen.findByRole('textbox', { name: 'wishlists_rename_label' });
      await user.clear(input);
      await user.type(input, 'Christmas{Enter}');

      await waitFor(() =>
        expect(mockWishlistState.renameWishlist).toHaveBeenCalledWith('wishlist-1', 'Christmas')
      );
    });
  });

  it('opens the first list when none is the default', async () => {
    mockWishlistState.wishlists = [
      { id: 'wishlist-9', name: 'Only', isDefault: false, count: 0, openCount: 0 }
    ];
    render(WishlistsDashboard);
    await waitFor(() =>
      expect(mockWishlistState.selectWishlist).toHaveBeenCalledWith('wishlist-9')
    );
  });
});
