import { describe, it, expect, vi, beforeEach } from 'vitest';
import { render, screen, waitFor, cleanup, fireEvent } from '@testing-library/svelte';
import userEvent from '@testing-library/user-event';
import type { WishlistItemView } from '#lib/bindings.ts';

vi.mock('#lib/bindings.ts', () => ({
  commands: {
    getImage: vi.fn().mockResolvedValue(null)
  }
}));

vi.mock('@tauri-apps/plugin-fs', () => ({
  readFile: vi.fn().mockResolvedValue(new Uint8Array())
}));

const mockGoto = vi.fn();

vi.mock('$app/navigation', () => ({
  goto: (...args: unknown[]) => mockGoto(...args)
}));

vi.mock('#lib/paraglide/runtime.js', () => ({
  getLocale: vi.fn(() => 'en')
}));

vi.mock('#lib/state/regional.svelte.ts', () => ({
  regionalManager: {
    formatCurrencyWith: vi.fn(
      (cents: number, currency: string) => `${currency} ${(cents / 100).toFixed(2)}`
    )
  }
}));

vi.mock('#lib/paraglide/messages.js', () => ({
  wishlist_field_priority: () => 'Priority',
  wishlist_priority_high: () => 'High',
  wishlist_priority_normal: () => 'Normal',
  wishlist_priority_low: () => 'Low',
  wishlist_item_card_high_priority: () => 'High priority',
  wishlist_item_card_normal_priority: () => 'Normal priority',
  wishlist_item_card_low_priority: () => 'Low priority',
  wishlist_item_card_move: () => 'Move',
  wishlist_item_card_purchase: () => 'Purchase',
  wishlist_item_status_on_order: () => 'On order',
  wishlist_item_status_purchased: () => 'Purchased',
  wishlist_item_status_ignored: () => 'Ignored',
  wishlists_item_actions: () => 'More actions',
  wishlists_no_target_price: () => 'No target price',
  wishlists_paid_price: ({ price }: { price: string }) => `Paid ${price}`,
  wishlist_table_row_remove_title: () => 'Remove from list'
}));

import WishlistItemCard from '../WishlistItemCard.svelte';
import { commands } from '#lib/bindings.ts';

function makeItem(overrides: Partial<WishlistItemView> = {}): WishlistItemView {
  return {
    id: 'trn:wishlist-item:test-1',
    railwayModelId: 'trn:railway-model:acme:37858',
    railwayModel: {
      railwayModelId: 'trn:railway-model:acme:37858',
      manufacturer: 'A.C.M.E.',
      productCode: '37858',
      description: 'Class 218 Diesel Locomotive',
      scale: 'H0',
      epoch: 'IV',
      category: 'LOCOMOTIVES',
      powerMethod: 'DC'
    },
    priority: 'NORMAL',
    status: 'WANTED',
    addedDate: '2024-01-01',
    removedDate: null,
    notes: null,
    desiredPrice: null,
    purchasedPrice: null,
    trackedPrices: [],
    ...overrides
  } as unknown as WishlistItemView;
}

describe('WishlistItemCard', () => {
  beforeEach(() => {
    cleanup();
    vi.clearAllMocks();
    vi.mocked(commands.getImage).mockResolvedValue(null);
  });

  it('renders the purchase action in the bottom action row for wanted items', async () => {
    render(WishlistItemCard, {
      props: { item: makeItem(), wishlistId: 'wl-1', onPurchase: vi.fn() }
    });

    await waitFor(() => {
      expect(screen.getByRole('button', { name: 'Purchase' })).toBeInTheDocument();
    });
  });

  it('calls purchase without triggering card navigation', async () => {
    const onPurchase = vi.fn();

    render(WishlistItemCard, {
      props: { item: makeItem(), wishlistId: 'wl-1', onPurchase }
    });

    const purchaseButton = await screen.findByRole('button', { name: 'Purchase' });
    await fireEvent.click(purchaseButton);

    expect(onPurchase).toHaveBeenCalledWith('trn:wishlist-item:test-1');
    expect(mockGoto).not.toHaveBeenCalled();
  });

  it('offers move and remove in the menu', async () => {
    const user = userEvent.setup();
    const onMove = vi.fn();
    const onRemove = vi.fn();
    render(WishlistItemCard, {
      props: {
        item: makeItem(),
        wishlistId: 'wl-1',
        onMove,
        onRemove
      }
    });

    await user.click(screen.getByRole('button', { name: 'More actions' }));
    expect(await screen.findByRole('menuitem', { name: 'Remove from list' })).toBeInTheDocument();
    await user.click(screen.getByRole('menuitem', { name: 'Move' }));

    await waitFor(() => expect(onMove).toHaveBeenCalledWith('trn:wishlist-item:test-1'));
    expect(onRemove).not.toHaveBeenCalled();
    expect(mockGoto).not.toHaveBeenCalled();
  });

  it.each([
    ['HIGH', 'High priority'],
    ['NORMAL', 'Normal priority'],
    ['LOW', 'Low priority']
  ] as const)('shows the %s priority of a model still to buy', (priority, label) => {
    render(WishlistItemCard, { props: { item: makeItem({ priority }), wishlistId: 'wl-1' } });
    expect(screen.getByText(label)).toBeInTheDocument();
  });

  it('shows the priority in the menu, and changes it', async () => {
    const user = userEvent.setup();
    const onPriorityChange = vi.fn();
    render(WishlistItemCard, {
      props: { item: makeItem(), wishlistId: 'wl-1', onPriorityChange }
    });

    await user.click(screen.getByRole('button', { name: 'More actions' }));
    expect(await screen.findByRole('menuitemradio', { name: 'Normal' })).toBeChecked();
    await user.click(screen.getByRole('menuitemradio', { name: 'High' }));

    expect(onPriorityChange).toHaveBeenCalledExactlyOnceWith('trn:wishlist-item:test-1', 'HIGH');
  });

  it('leaves the priority out for a bought model', () => {
    render(WishlistItemCard, {
      props: {
        item: makeItem({ status: 'PURCHASED' }),
        wishlistId: 'wl-1',
        onPriorityChange: vi.fn()
      }
    });
    expect(screen.queryByText('Normal priority')).not.toBeInTheDocument();
    expect(screen.queryByRole('button', { name: 'More actions' })).not.toBeInTheDocument();
  });

  it('links to the model and names it', async () => {
    render(WishlistItemCard, { props: { item: makeItem(), wishlistId: 'wl-1' } });

    const link = await screen.findByRole('link', { name: 'Class 218 Diesel Locomotive' });
    expect(link).toHaveAttribute(
      'href',
      '/wishlists/wl-1/items/trn:wishlist-item:test-1?view=grid'
    );
  });

  it('labels ordered models in words, and leaves wanted ones unlabelled', () => {
    render(WishlistItemCard, {
      props: { item: makeItem({ status: 'ON_ORDER' }), wishlistId: 'wl-1' }
    });
    expect(screen.getByText('On order')).toBeInTheDocument();

    cleanup();
    render(WishlistItemCard, { props: { item: makeItem(), wishlistId: 'wl-1' } });
    expect(screen.queryByText('WANTED')).toBeNull();
    expect(screen.getByText('No target price')).toBeInTheDocument();
  });

  it('shows what was paid for a purchased model', () => {
    render(WishlistItemCard, {
      props: {
        item: makeItem({
          status: 'PURCHASED',
          desiredPrice: { amount: 10000, currency: 'EUR' },
          purchasedPrice: { amount: 9000, currency: 'EUR' }
        } as Partial<WishlistItemView>),
        wishlistId: 'wl-1'
      }
    });
    expect(screen.getByText('Paid EUR 90.00')).toBeInTheDocument();
  });

  it('hides the purchase action for purchased items', () => {
    render(WishlistItemCard, {
      props: {
        item: makeItem({ status: 'PURCHASED' }),
        wishlistId: 'wl-1',
        onPurchase: vi.fn()
      }
    });

    expect(screen.queryByRole('button', { name: 'Purchase' })).toBeNull();
  });

  it('shows the range of the tracked prices instead of the estimate', () => {
    const item = makeItem({
      desiredPrice: { amount: 30000, currency: 'EUR' },
      trackedPrices: [23500, 22000, 25000].map((amount, index) => ({
        id: `trn:tracked-price:${index}`,
        sellerId: 'trn:seller:shop',
        price: { amount, currency: 'EUR' as const },
        observedOn: '2026-01-10'
      }))
    });
    render(WishlistItemCard, { props: { item, wishlistId: 'wl-1' } });
    expect(screen.getByText('EUR 220.00 – EUR 250.00')).toBeInTheDocument();
    expect(screen.queryByText(/300\.00/)).not.toBeInTheDocument();
  });
});
