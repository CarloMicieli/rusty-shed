import { describe, it, expect, vi, beforeEach } from 'vitest';
import { render, screen, waitFor, cleanup } from '@testing-library/svelte';

vi.mock('#lib/bindings.ts', () => ({
  commands: {
    getImage: vi.fn().mockResolvedValue(null)
  }
}));

vi.mock('@tauri-apps/plugin-fs', () => ({
  readFile: vi.fn().mockResolvedValue(new Uint8Array())
}));

vi.mock('$app/navigation', () => ({
  goto: vi.fn()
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
  wishlist_item_status_wanted: () => 'Wanted',
  wishlist_item_status_on_order: () => 'On Order',
  wishlist_item_status_purchased: () => 'Purchased',
  wishlist_item_status_ignored: () => 'Ignored',
  wishlist_field_priority: () => 'Priority',
  wishlist_priority_high: () => 'High',
  wishlist_priority_normal: () => 'Normal',
  wishlist_priority_low: () => 'Low',
  wishlist_item_card_purchase: () => 'Purchase',
  wishlists_item_actions: () => 'More actions',
  wishlist_table_row_move_title: () => 'Move to another list',
  wishlist_table_row_remove_title: () => 'Remove from list'
}));

import WishlistTableRow from '../WishlistTableRow.svelte';
import type { WishlistItemView } from '#lib/bindings.ts';
import { commands } from '#lib/bindings.ts';
import { goto } from '$app/navigation';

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

describe('WishlistTableRow', () => {
  beforeEach(() => {
    cleanup();
    vi.clearAllMocks();
    vi.mocked(commands.getImage).mockResolvedValue(null);
  });

  // ── Rendering ───────────────────────────────────────────────────────────────

  it('renders a table row element without throwing', () => {
    const item = makeItem();
    expect(() =>
      render(WishlistTableRow, {
        props: { item, wishlistId: 'wl-1' }
      })
    ).not.toThrow();
  });

  it('displays description as primary and manufacturer with code as metadata', async () => {
    const item = makeItem();
    render(WishlistTableRow, { props: { item, wishlistId: 'wl-1' } });

    await waitFor(
      () => {
        expect(screen.getByText('Class 218 Diesel Locomotive')).toBeInTheDocument();
        expect(screen.getByText('A.C.M.E. • 37858')).toBeInTheDocument();
      },
      { timeout: 2000 }
    );
  });

  // ── Status pills ────────────────────────────────────────────────────────────

  it('renders WANTED status pill', () => {
    const item = makeItem({ status: 'WANTED' });
    render(WishlistTableRow, { props: { item, wishlistId: 'wl-1' } });
    expect(screen.getByText('Wanted')).toBeInTheDocument();
  });

  it('renders ON_ORDER status pill', () => {
    const item = makeItem({ status: 'ON_ORDER' });
    render(WishlistTableRow, { props: { item, wishlistId: 'wl-1' } });
    expect(screen.getByText('On Order')).toBeInTheDocument();
  });

  it('renders PURCHASED status pill', () => {
    const item = makeItem({ status: 'PURCHASED' });
    render(WishlistTableRow, { props: { item, wishlistId: 'wl-1' } });
    expect(screen.getByText('Purchased')).toBeInTheDocument();
  });

  it('renders IGNORED status pill', () => {
    const item = makeItem({ status: 'IGNORED' });
    render(WishlistTableRow, { props: { item, wishlistId: 'wl-1' } });
    expect(screen.getByText('Ignored')).toBeInTheDocument();
  });

  // ── Price target ────────────────────────────────────────────────────────────

  it('displays price target when desiredPrice is set', () => {
    const item = makeItem({
      desiredPrice: { amount: Number(8999), currency: 'EUR' as never }
    } as unknown as Partial<WishlistItemView>);
    render(WishlistTableRow, { props: { item, wishlistId: 'wl-1' } });

    // formatCurrencyWith is mocked to return "EUR 89.99"
    expect(screen.getByText('EUR 89.99')).toBeInTheDocument();
  });

  it('shows dash when no price is set', () => {
    const item = makeItem({ desiredPrice: null });
    const { container } = render(WishlistTableRow, { props: { item, wishlistId: 'wl-1' } });
    // The dash character '—' should be present somewhere in the row
    expect(container.textContent).toContain('—');
  });

  // ── Graceful degradation ────────────────────────────────────────────────────

  it('falls back to railwayModelId when the model has no description', () => {
    const { railwayModel } = makeItem();
    const item = makeItem({ railwayModel: { ...railwayModel, description: '' } });
    render(WishlistTableRow, { props: { item, wishlistId: 'wl-1' } });

    expect(screen.getByText('trn:railway-model:acme:37858')).toBeInTheDocument();
    expect(screen.getByText('A.C.M.E. • 37858')).toBeInTheDocument();
  });

  it('navigates to detail page preserving table view query', async () => {
    const item = makeItem();
    const { container } = render(WishlistTableRow, {
      props: { item, wishlistId: 'wl-1', viewMode: 'table' }
    });

    const row = container.querySelector('tr');
    expect(row).toBeTruthy();
    row?.dispatchEvent(new MouseEvent('click', { bubbles: true }));

    expect(vi.mocked(goto)).toHaveBeenCalledWith(
      '/wishlists/wl-1/items/trn:wishlist-item:test-1?view=table'
    );
  });

  // ── Action buttons ──────────────────────────────────────────────────────────

  it('renders purchase button for non-purchased items when onPurchase is provided', () => {
    const item = makeItem({ status: 'WANTED' });
    render(WishlistTableRow, {
      props: { item, wishlistId: 'wl-1', onPurchase: vi.fn() }
    });
    // ShoppingCart icon button should be present
    const { container } = render(WishlistTableRow, {
      props: { item, wishlistId: 'wl-1', onPurchase: vi.fn() }
    });
    const buttons = container.querySelectorAll('td button');
    expect(buttons.length).toBeGreaterThan(0);
  });

  it('hides purchase button for PURCHASED items', () => {
    const item = makeItem({ status: 'PURCHASED' });
    render(WishlistTableRow, {
      props: { item, wishlistId: 'wl-1', onPurchase: vi.fn() }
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
    render(WishlistTableRow, { props: { item, wishlistId: 'wl-1' } });
    expect(screen.getByText('EUR 220.00 – EUR 250.00')).toBeInTheDocument();
    expect(screen.queryByText(/300\.00/)).not.toBeInTheDocument();
  });
});
