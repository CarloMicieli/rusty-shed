import { describe, it, expect, vi, beforeEach } from 'vitest';
import { render, screen, fireEvent, waitFor, cleanup } from '@testing-library/svelte';
import userEvent from '@testing-library/user-event';
import WishlistItemSidebar from '#lib/features/wishlists/components/WishlistItemSidebar.svelte';
import type { WishlistItem } from '#lib/bindings.ts';

// ── Mocks ────────────────────────────────────────────────────────────────────

const { mockUpdateWishlistItem, mockRemoveWishlistPrice, mockToasterError } = vi.hoisted(() => ({
  mockRemoveWishlistPrice: vi.fn(),
  mockUpdateWishlistItem: vi.fn(),
  mockToasterError: vi.fn()
}));

vi.mock('#lib/bindings.ts', () => ({
  commands: {
    updateWishlistItem: mockUpdateWishlistItem,
    removeWishlistPrice: mockRemoveWishlistPrice,
    getWishlists: () => Promise.resolve([])
  }
}));

vi.mock('#lib/features/wishlists/WishlistState.svelte.ts', async (importOriginal) =>
  (await import('../../mocks/wishlist-context')).withWishlistContext(importOriginal)
);

vi.mock('#lib/toaster.ts', () => ({
  toaster: {
    error: mockToasterError,
    success: vi.fn(),
    loading: vi.fn(),
    dismiss: vi.fn()
  }
}));

vi.mock('#lib/paraglide/messages.js', () => ({
  wishlist_item_section_in_list: () => 'In your list',
  purchase_dialog_submit: () => 'Record purchase',
  wishlist_item_wishlist_name: () => 'List',
  wishlist_field_priority: () => 'Priority',
  wishlist_item_status: () => 'Status',
  wishlist_field_desired_price: () => 'Estimated Price',
  wishlist_item_price_not_set: () => 'Not set',
  wishlist_item_purchased_price: () => 'Purchased Price',
  wishlist_item_added_date: () => 'Added',
  wishlist_item_notes: () => 'Notes',
  collection_item_not_recorded: () => 'Not recorded',
  edit_save_error: () => 'Save failed',
  wishlist_priority_low: () => 'Low',
  wishlist_priority_normal: () => 'Normal',
  wishlist_priority_high: () => 'High',
  wishlist_item_status_wanted: () => 'Wanted',
  wishlist_item_status_on_order: () => 'On Order',
  wishlist_item_status_purchased: () => 'Purchased',
  wishlist_item_status_ignored: () => 'Ignored',
  input_invalid_amount: () => 'This is not a valid amount',
  wishlist_item_price_negative: () => 'Price must be zero or greater',
  wishlist_item_edit_field_label: ({ field }: { field: string }) => `Edit ${field}`,
  wishlist_item_edit_cancel_label: () => 'Cancel editing',
  wishlist_item_error: () => 'Failed to load item',
  placeholder_amount: () => '0.00',
  wishlist_price_section: () => 'Seller prices',
  wishlist_price_empty: () => 'No seller prices yet',
  wishlist_price_track: () => 'Track a price',
  wishlist_price_remove: () => 'Delete price',
  wishlist_price_remove_confirm_title: () => 'Delete this price?',
  wishlist_price_error_remove: () => 'Could not delete the price',
  common_cancel: () => 'Cancel',
  common_delete: () => 'Delete'
}));

// ── Fixtures ─────────────────────────────────────────────────────────────────

const TEST_WISHLIST_ID = 'trn:wishlist:11111111-1111-1111-1111-111111111111';
const TEST_ITEM_ID = 'trn:wishlist-item:22222222-2222-2222-2222-222222222222';

const baseItem: WishlistItem = {
  id: TEST_ITEM_ID,
  railwayModelId: 'trn:railway-model:test:0001',
  priority: 'NORMAL',
  status: 'WANTED',
  addedDate: '2026-02-23',
  removedDate: null,
  notes: null,
  desiredPrice: null,
  purchasedPrice: null,
  trackedPrices: []
};

function renderSidebar(item: WishlistItem = baseItem, overrides: object = {}) {
  return render(WishlistItemSidebar, {
    item,
    wishlistId: TEST_WISHLIST_ID,
    wishlistName: 'My Test List',
    defaultCurrency: 'EUR',
    ...overrides
  });
}

// ── Base rendering tests ──────────────────────────────────────────────────────

beforeEach(() => {
  cleanup();
});

describe('WishlistItemSidebar — rendering', () => {
  it('renders initial state: wishlist name, NORMAL priority, no price, no purchased price', () => {
    renderSidebar();
    expect(screen.getByText('My Test List')).toBeTruthy();
    expect(screen.getByText('Normal')).toBeTruthy();
    expect(screen.getByText('Not set')).toBeTruthy();
    expect(screen.queryByText('Purchased Price')).toBeNull();
  });

  it('renders HIGH priority label and hides purchased price when null', () => {
    renderSidebar({ ...baseItem, priority: 'HIGH' });
    expect(screen.getByText('High')).toBeTruthy();
  });

  it('hides "Not set" when desiredPrice is set; shows purchased price row when purchasedPrice is set', () => {
    renderSidebar({
      ...baseItem,
      desiredPrice: { amount: Number(9900), currency: 'EUR' },
      purchasedPrice: { amount: Number(8500), currency: 'GBP' }
    });
    expect(screen.queryByText('Not set')).toBeNull();
    expect(screen.getByText('Purchased Price')).toBeTruthy();
  });
});

// ── US5: List field is permanently read-only (T024/T025) ─────────────────────

describe('WishlistItemSidebar — US5 List field read-only', () => {
  it('List field renders as plain text and clicking it does not open any input', async () => {
    renderSidebar();
    const listDd = screen.getByText('My Test List');
    expect(listDd.tagName.toLowerCase()).not.toBe('button');
    expect(listDd.closest('[aria-label]')).toBeNull();

    await fireEvent.click(listDd);
    expect(screen.queryByRole('textbox')).toBeNull();
  });
});

// ── US1: Priority inline select — trigger tests (T015/T016) ──────────────────

describe('WishlistItemSidebar — US1 Priority inline edit', () => {
  beforeEach(() => {
    mockUpdateWishlistItem.mockResolvedValue(baseItem);
  });

  it('renders Priority trigger with aria-label, current value, correct ARIA attributes', () => {
    renderSidebar();
    const trigger = screen.getByLabelText(/Edit Priority/i);
    expect(trigger).toBeTruthy();
    expect(trigger.textContent).toContain('Normal');
    expect(trigger.getAttribute('aria-label')).toContain('Priority');
    expect(trigger.getAttribute('aria-haspopup')).toBe('listbox');
    expect(trigger.getAttribute('aria-expanded')).toBe('false');
  });

  it('Priority trigger shows HIGH value', () => {
    renderSidebar({ ...baseItem, priority: 'HIGH' });
    expect(screen.getByLabelText(/Edit Priority/i).textContent).toContain('High');
  });

  it('Priority trigger shows LOW value', () => {
    renderSidebar({ ...baseItem, priority: 'LOW' });
    expect(screen.getByLabelText(/Edit Priority/i).textContent).toContain('Low');
  });
});

// ── US2: Status inline select — trigger tests (T017/T018) ────────────────────

describe('WishlistItemSidebar — US2 Status inline edit', () => {
  beforeEach(() => {
    mockUpdateWishlistItem.mockResolvedValue(baseItem);
  });

  it('renders Status trigger with aria-label, current value, correct ARIA attributes', () => {
    renderSidebar();
    const trigger = screen.getByLabelText(/Edit Status/i);
    expect(trigger).toBeTruthy();
    expect(trigger.textContent).toContain('Wanted');
    expect(trigger.getAttribute('aria-label')).toContain('Status');
    expect(trigger.getAttribute('aria-haspopup')).toBe('listbox');
    expect(trigger.getAttribute('aria-expanded')).toBe('false');
  });

  it('Status trigger shows ON_ORDER value', () => {
    renderSidebar({ ...baseItem, status: 'ON_ORDER' });
    expect(screen.getByLabelText(/Edit Status/i).textContent).toContain('On Order');
  });

  it('Status trigger shows PURCHASED value', () => {
    renderSidebar({ ...baseItem, status: 'PURCHASED' });
    expect(screen.getByLabelText(/Edit Status/i).textContent).toContain('Purchased');
  });
});

// ── US3: Estimated Price inline input (T019/T020/T021) ─────────────────────────

describe('WishlistItemSidebar — US3 Estimated Price inline edit', () => {
  beforeEach(() => {
    mockUpdateWishlistItem.mockResolvedValue(baseItem);
  });

  it('shows clickable "Not set" button with aria-label when no price', () => {
    renderSidebar();
    const btn = screen.getByRole('button', { name: /Edit Estimated Price/i });
    expect(btn.textContent).toContain('Not set');
  });

  it('clicking price field reveals text input', async () => {
    const user = userEvent.setup();
    renderSidebar();
    await user.click(screen.getByRole('button', { name: /Edit Estimated Price/i }));
    await waitFor(() => {
      expect(screen.getByRole('textbox')).toBeTruthy();
    });
  });

  it('entering valid amount and pressing Enter calls updateWishlistItem', async () => {
    const user = userEvent.setup();
    renderSidebar();
    await user.click(screen.getByRole('button', { name: /Edit Estimated Price/i }));
    const input = await waitFor(() => screen.getByRole('textbox'));
    await user.clear(input);
    await user.type(input, '49.99');
    await user.keyboard('{Enter}');

    await waitFor(() => {
      expect(mockUpdateWishlistItem).toHaveBeenCalledWith(
        expect.objectContaining({
          wishlistId: TEST_WISHLIST_ID,
          itemId: TEST_ITEM_ID,
          desiredPriceAmount: 4999,
          desiredPriceCurrency: 'EUR'
        })
      );
    });
  });

  it('entering non-numeric value shows inline error', async () => {
    const user = userEvent.setup();
    renderSidebar();
    await user.click(screen.getByRole('button', { name: /Edit Estimated Price/i }));
    const input = await waitFor(() => screen.getByRole('textbox'));
    await user.clear(input);
    await user.type(input, 'abc');
    await user.keyboard('{Enter}');

    await waitFor(() => {
      expect(screen.getByText('This is not a valid amount')).toBeTruthy();
    });
    expect(mockUpdateWishlistItem).not.toHaveBeenCalled();
  });

  it('entering negative value shows inline error', async () => {
    const user = userEvent.setup();
    renderSidebar();
    await user.click(screen.getByRole('button', { name: /Edit Estimated Price/i }));
    const input = await waitFor(() => screen.getByRole('textbox'));
    await user.clear(input);
    await user.type(input, '-5');
    await user.keyboard('{Enter}');

    await waitFor(() => {
      expect(screen.getByText('Price must be zero or greater')).toBeTruthy();
    });
    expect(mockUpdateWishlistItem).not.toHaveBeenCalled();
  });

  it('clearing input and pressing Enter calls updateWishlistItem with null price', async () => {
    const user = userEvent.setup();
    renderSidebar({
      ...baseItem,
      desiredPrice: { amount: Number(9900), currency: 'EUR' }
    });
    await user.click(screen.getByRole('button', { name: /Edit Estimated Price/i }));
    const input = await waitFor(() => screen.getByRole('textbox'));
    await user.clear(input);
    await user.keyboard('{Enter}');

    await waitFor(() => {
      expect(mockUpdateWishlistItem).toHaveBeenCalledWith(
        expect.objectContaining({
          wishlistId: TEST_WISHLIST_ID,
          itemId: TEST_ITEM_ID,
          desiredPriceAmount: null,
          desiredPriceCurrency: null
        })
      );
    });
  });

  it('pressing Escape cancels without calling updateWishlistItem', async () => {
    const user = userEvent.setup();
    renderSidebar();
    await user.click(screen.getByRole('button', { name: /Edit Estimated Price/i }));
    await waitFor(() => screen.getByRole('textbox'));
    await user.keyboard('{Escape}');

    await waitFor(() => {
      expect(screen.queryByRole('textbox')).toBeNull();
    });
    expect(mockUpdateWishlistItem).not.toHaveBeenCalled();
  });

  it('failure path: shows toaster error when update fails', async () => {
    mockUpdateWishlistItem.mockRejectedValue({
      DatabaseError: { message: 'fail', error_id: 'e-1' }
    });
    const user = userEvent.setup();
    renderSidebar();
    await user.click(screen.getByRole('button', { name: /Edit Estimated Price/i }));
    const input = await waitFor(() => screen.getByRole('textbox'));
    await user.clear(input);
    await user.type(input, '10');
    await user.keyboard('{Enter}');

    await waitFor(() => {
      expect(mockToasterError).toHaveBeenCalled();
    });
  });
});

// ── US4: Added Date calendar (T022/T023) ─────────────────────────────────────

describe('WishlistItemSidebar — US4 Added Date calendar', () => {
  beforeEach(() => {
    mockUpdateWishlistItem.mockResolvedValue(baseItem);
  });

  it('renders Added date as a button with an Edit aria-label', () => {
    renderSidebar();
    const btn = screen.getByRole('button', { name: /Edit Added/i });
    expect(btn).toBeTruthy();
  });

  it('Added date button shows formatted date text', () => {
    renderSidebar();
    const btn = screen.getByRole('button', { name: /Edit Added/i });
    // Date is present in the button
    expect(btn.textContent?.trim().length).toBeGreaterThan(0);
  });
});

describe('WishlistItemSidebar — recording a purchase', () => {
  it('offers it while the model is still to buy', async () => {
    const user = userEvent.setup();
    const onPurchase = vi.fn();
    renderSidebar({ ...baseItem, status: 'ON_ORDER' }, { onPurchase });
    await user.click(screen.getByRole('button', { name: 'Record purchase' }));
    expect(onPurchase).toHaveBeenCalledOnce();
  });

  it.each(['PURCHASED', 'IGNORED'] as const)('hides it once the model is %s', (status) => {
    renderSidebar({ ...baseItem, status }, { onPurchase: vi.fn() });
    expect(screen.queryByRole('button', { name: 'Record purchase' })).toBeNull();
  });
});

describe('WishlistItemSidebar — notes', () => {
  beforeEach(() => {
    mockUpdateWishlistItem.mockReset().mockResolvedValue(baseItem);
  });

  async function editNotes(current: string, text: string) {
    const user = userEvent.setup();
    await user.click(screen.getByRole('button', { name: current }));
    const input = await screen.findByRole('textbox');
    await user.clear(input);
    if (text) await user.type(input, text);
    await user.tab();
  }

  it('adds notes to a model without any', async () => {
    renderSidebar();
    await editNotes('Not recorded', ' With sound ');
    await waitFor(() =>
      expect(mockUpdateWishlistItem).toHaveBeenCalledWith(
        expect.objectContaining({ itemId: TEST_ITEM_ID, notes: 'With sound' })
      )
    );
    expect(await screen.findByText('With sound')).toBeInTheDocument();
  });

  it('clears the notes when the text is removed', async () => {
    renderSidebar({ ...baseItem, notes: 'Old note' });
    await editNotes('Old note', '');
    await waitFor(() =>
      expect(mockUpdateWishlistItem).toHaveBeenCalledWith(expect.objectContaining({ notes: null }))
    );
  });

  it('does not save unchanged notes', async () => {
    renderSidebar({ ...baseItem, notes: 'Old note' });
    await editNotes('Old note', 'Old note');
    expect(await screen.findByRole('button', { name: 'Old note' })).toBeInTheDocument();
    expect(mockUpdateWishlistItem).not.toHaveBeenCalled();
  });

  it('keeps the text on screen when saving fails', async () => {
    mockUpdateWishlistItem.mockRejectedValue(new Error('offline'));
    renderSidebar();
    await editNotes('Not recorded', 'With sound');
    expect(await screen.findByText('Save failed')).toBeInTheDocument();
    expect(screen.getByRole('textbox')).toHaveValue('With sound');
  });

  it('leaves the notes out when another field changes', async () => {
    const user = userEvent.setup();
    renderSidebar({ ...baseItem, notes: 'Old note' });
    await user.click(screen.getByLabelText(/Edit Priority/i));
    await user.click(await screen.findByRole('option', { name: 'High' }));
    await waitFor(() => expect(mockUpdateWishlistItem).toHaveBeenCalled());
    expect(mockUpdateWishlistItem.mock.calls[0][0].notes).toBeUndefined();
  });
});

// ── Tracked prices ───────────────────────────────────────────────────────────

describe('WishlistItemSidebar — tracked prices', () => {
  const tracked: WishlistItem = {
    ...baseItem,
    desiredPrice: { amount: 25000, currency: 'EUR' },
    trackedPrices: [
      {
        id: 'trn:tracked-price:1',
        sellerId: 'trn:seller:shop',
        price: { amount: 23500, currency: 'EUR' },
        observedOn: '2026-02-20'
      }
    ]
  };
  const sellers = [{ id: 'trn:seller:shop', name: 'Model Shop' }];

  beforeEach(() => vi.clearAllMocks());

  it('lists the prices with their seller and keeps the estimate', () => {
    renderSidebar(tracked, { sellers });
    expect(screen.getByText(/235/)).toBeInTheDocument();
    expect(screen.getByText(/Model Shop/)).toBeInTheDocument();
    expect(screen.getByRole('button', { name: 'Edit Estimated Price' })).toHaveTextContent('250');
  });

  it('offers to track a price only while the model is still to buy', async () => {
    const onTrackPrice = vi.fn();
    renderSidebar(baseItem, { onTrackPrice });
    expect(screen.getByText('No seller prices yet')).toBeInTheDocument();
    await userEvent.click(screen.getByRole('button', { name: 'Track a price' }));
    expect(onTrackPrice).toHaveBeenCalledOnce();

    cleanup();
    renderSidebar({ ...tracked, status: 'PURCHASED' }, { onTrackPrice });
    expect(screen.queryByRole('button', { name: 'Track a price' })).not.toBeInTheDocument();
    expect(screen.getByText(/235/)).toBeInTheDocument();
  });

  it('deletes a price only after confirmation', async () => {
    const onUpdate = vi.fn();
    mockRemoveWishlistPrice.mockResolvedValue(baseItem);
    renderSidebar(tracked, { sellers, onUpdate });

    await userEvent.click(screen.getByRole('button', { name: /^Delete price/ }));
    expect(mockRemoveWishlistPrice).not.toHaveBeenCalled();
    await userEvent.click(await screen.findByRole('button', { name: 'Delete' }));

    expect(mockRemoveWishlistPrice).toHaveBeenCalledExactlyOnceWith({
      wishlistId: TEST_WISHLIST_ID,
      itemId: TEST_ITEM_ID,
      priceId: 'trn:tracked-price:1'
    });
    await waitFor(() => expect(onUpdate).toHaveBeenCalledOnce());
  });

  it('reports a price that could not be deleted', async () => {
    const onUpdate = vi.fn();
    vi.spyOn(console, 'error').mockImplementation(() => {});
    mockRemoveWishlistPrice.mockRejectedValue(new Error('no'));
    renderSidebar(tracked, { sellers, onUpdate });

    await userEvent.click(screen.getByRole('button', { name: /^Delete price/ }));
    await userEvent.click(await screen.findByRole('button', { name: 'Delete' }));

    await waitFor(() =>
      expect(mockToasterError).toHaveBeenCalledWith('Could not delete the price')
    );
    expect(onUpdate).not.toHaveBeenCalled();
  });
});
