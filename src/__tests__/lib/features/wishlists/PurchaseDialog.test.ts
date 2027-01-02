import { describe, it, expect, vi, beforeEach } from 'vitest';
import { render, screen, fireEvent, waitFor } from '@testing-library/svelte';
import PurchaseDialog from '#lib/features/wishlists/components/PurchaseDialog.svelte';

// ── Paraglide messages ───────────────────────────────────────────────────────
vi.mock('#lib/paraglide/messages.js', async (importOriginal) => ({
  ...(await importOriginal<typeof import('#lib/paraglide/messages.js')>()),
  common_close: () => 'Close',
  drawer_discard_title: () => 'Unsaved Changes',
  drawer_discard_description: () => 'Discard them?',
  drawer_discard_confirm: () => 'Discard',
  drawer_discard_cancel: () => 'Keep editing',
  purchase_dialog_success: () => 'Purchase recorded',
  wishlist_price_error_load_sellers: () => 'Could not load the sellers',
  currency_label: () => 'Currency',
  purchase_currency_hint: () => 'Converted',
  error_exchange_rate_unreachable: () => 'No exchange rate',
  purchase_dialog_title: () => 'Record purchase',
  input_invalid_amount: () => 'This is not a valid amount',
  purchase_dialog_price_label: () => 'Price Paid',
  purchase_dialog_price_placeholder: () => '0.00',
  purchase_dialog_date_label: () => 'Purchase Date',
  track_purchase_field_seller: () => 'Seller',
  track_purchase_field_no_seller: () => 'No seller specified',
  quick_add_drawer_title_seller: () => 'Add seller',
  searchable_select_search_or_create_placeholder: () => 'Search or type…',
  app_search_no_results: () => 'No results',
  seller_options_favourites: () => 'Favourite sellers',
  seller_options_others: () => 'All other sellers',
  seller_option_favourite: () => 'favourite',
  placeholder_date: () => 'Select date',
  purchase_dialog_submit: () => 'Record purchase',
  purchase_dialog_cancel: () => 'Cancel',
  purchase_dialog_error_future_date_forbidden: () => 'Purchase date cannot be in the future',
  purchase_dialog_error_save_failed: () => 'Failed to save purchase. Please try again.'
}));

// ── Bindings (commands) ──────────────────────────────────────────────────────
const mockGetSellers = vi.fn();
const mockPurchaseWishlistItem = vi.fn();

vi.mock('#lib/bindings.ts', () => ({
  commands: {
    getSellers: () => mockGetSellers(),
    purchaseWishlistItem: (args: unknown) => mockPurchaseWishlistItem(args),
    getWishlists: () => Promise.resolve([])
  }
}));

vi.mock('#lib/features/wishlists/WishlistState.svelte.ts', async (importOriginal) =>
  (await import('../../../mocks/wishlist-context')).withWishlistContext(importOriginal)
);

const mockToaster = vi.hoisted(() => ({ success: vi.fn() }));
vi.mock('#lib/toaster.ts', () => ({ toaster: mockToaster }));

import { settingsState } from '#lib/state/settings.svelte.ts';

const baseProps = {
  open: true,
  wishlistId: 'trn:wishlist:w1',
  wishlistItemId: 'trn:wishlist-item:i1',
  itemName: 'BR 218 Diesel Locomotive',
  onClose: vi.fn(),
  onSuccess: vi.fn()
};

describe('PurchaseDialog.svelte', () => {
  beforeEach(() => {
    vi.clearAllMocks();
    mockGetSellers.mockResolvedValue([]);
    settingsState.settings.currency = 'EUR';
  });

  it('renders dialog when open=true', async () => {
    render(PurchaseDialog, { props: baseProps });
    await waitFor(() => {
      expect(screen.getByRole('dialog')).toBeInTheDocument();
    });
  });

  it('starts with the currency of the settings', async () => {
    settingsState.settings.currency = 'USD';
    render(PurchaseDialog, { props: baseProps });
    expect(await screen.findByLabelText('Currency')).toHaveTextContent('USD');
  });

  it('asks before the price that was typed is lost', async () => {
    render(PurchaseDialog, { props: { ...baseProps, initialPriceAmount: 1000 } });
    const price = await screen.findByLabelText('Price Paid (optional)');
    await fireEvent.click(screen.getByRole('button', { name: 'Cancel' }));
    expect(baseProps.onClose).toHaveBeenCalledOnce();

    await fireEvent.input(price, { target: { value: '25' } });
    await fireEvent.blur(price);
    await fireEvent.click(screen.getByRole('button', { name: 'Cancel' }));
    expect(await screen.findByRole('alertdialog')).toBeInTheDocument();
    expect(baseProps.onClose).toHaveBeenCalledOnce();
  });

  it('explains that the exchange rate is missing', async () => {
    mockPurchaseWishlistItem.mockRejectedValue({
      ExchangeRateUnavailable: { reason: 'UNREACHABLE', message: 'offline', error_id: 'ERR-1' }
    });
    render(PurchaseDialog, { props: { ...baseProps, initialPriceAmount: 1000 } });
    await fireEvent.click(await screen.findByLabelText('Currency'));
    await fireEvent.pointerUp(await screen.findByRole('option', { name: 'USD ($)' }));
    expect(screen.getByText('Converted')).toBeInTheDocument();

    await fireEvent.submit(document.querySelector('form') as HTMLFormElement);

    expect(await screen.findByText('No exchange rate')).toBeInTheDocument();
    expect(mockPurchaseWishlistItem).toHaveBeenCalledWith(
      expect.objectContaining({ priceAmount: 1000, priceCurrency: 'USD' })
    );
    expect(baseProps.onSuccess).not.toHaveBeenCalled();
  });

  it('does not render dialog when open=false', () => {
    render(PurchaseDialog, { props: { ...baseProps, open: false } });
    expect(screen.queryByRole('dialog')).not.toBeInTheDocument();
  });

  it('shows item name in title area', async () => {
    render(PurchaseDialog, { props: baseProps });
    await waitFor(() => {
      expect(screen.getByText('BR 218 Diesel Locomotive')).toBeInTheDocument();
    });
  });

  it('shows "Record purchase" title', async () => {
    render(PurchaseDialog, { props: baseProps });
    await waitFor(() => {
      expect(screen.getAllByText('Record purchase').length).toBeGreaterThan(0);
    });
  });

  it('renders price input, date input, and condition selects after loading', async () => {
    render(PurchaseDialog, { props: baseProps });
    await waitFor(() => {
      expect(screen.getByLabelText('Price Paid (optional)')).toBeInTheDocument();
      expect(screen.getByLabelText('Purchase Date')).toBeInTheDocument();
      expect(screen.getByLabelText('Purchase Condition (optional)')).toBeInTheDocument();
      expect(screen.getByLabelText('Model Condition (optional)')).toBeInTheDocument();
      expect(screen.getByLabelText('Box Condition (optional)')).toBeInTheDocument();
    });
  });

  it('offers the favourite sellers first, and saves the chosen one', async () => {
    mockPurchaseWishlistItem.mockResolvedValue(null);
    mockGetSellers.mockResolvedValue([
      { id: 'trn:seller:s1', name: 'Model Shop A', isFavourite: false },
      { id: 'trn:seller:s2', name: 'Model Shop B', isFavourite: true }
    ]);
    render(PurchaseDialog, { props: { ...baseProps, initialPriceAmount: 1000 } });

    await fireEvent.click(await screen.findByLabelText('Seller'));
    const shops = await screen.findAllByRole('button', { name: /Model Shop/ });
    expect(shops.map(({ textContent }) => textContent?.trim())).toEqual([
      expect.stringContaining('Model Shop B'),
      'Model Shop A'
    ]);

    await fireEvent.click(shops[0]);
    expect(screen.getByLabelText('Seller')).toHaveTextContent('Model Shop B');
    await fireEvent.submit(document.querySelector('form') as HTMLFormElement);
    await waitFor(() =>
      expect(mockPurchaseWishlistItem).toHaveBeenCalledWith(
        expect.objectContaining({ sellerId: 'trn:seller:s2' })
      )
    );
  });

  it('can do without a price, as the other purchases', async () => {
    mockPurchaseWishlistItem.mockResolvedValue(null);
    render(PurchaseDialog, { props: baseProps });
    await screen.findByLabelText('Price Paid (optional)');
    const form = document.querySelector('form') as HTMLFormElement;
    // Otherwise the web view shows its own messages, in the language of the system
    expect(form).toHaveAttribute('novalidate');
    await fireEvent.submit(form);
    await waitFor(() =>
      expect(mockPurchaseWishlistItem).toHaveBeenCalledWith(
        expect.objectContaining({ priceAmount: 0, notes: '' })
      )
    );
  });

  it('starts from the notes of the wishlist', async () => {
    mockPurchaseWishlistItem.mockResolvedValue(null);
    render(PurchaseDialog, { props: { ...baseProps, initialNotes: 'With sound' } });
    const notes = await screen.findByLabelText('Notes (optional)');
    expect(notes).toHaveValue('With sound');
    await fireEvent.input(notes, { target: { value: 'With sound, used' } });
    await fireEvent.submit(document.querySelector('form') as HTMLFormElement);
    await waitFor(() =>
      expect(mockPurchaseWishlistItem).toHaveBeenCalledWith(
        expect.objectContaining({ notes: 'With sound, used' })
      )
    );
  });

  it('calls onClose when Cancel button is clicked', async () => {
    const onClose = vi.fn();
    render(PurchaseDialog, { props: { ...baseProps, onClose } });
    await waitFor(() => expect(screen.getAllByText('Cancel').length).toBeGreaterThan(0));

    const cancelBtn = screen.getAllByText('Cancel')[0];
    await fireEvent.click(cancelBtn);
    expect(onClose).toHaveBeenCalledTimes(1);
  });

  it('calls onClose when Escape key is pressed', async () => {
    const onClose = vi.fn();
    render(PurchaseDialog, { props: { ...baseProps, onClose } });
    await waitFor(() => expect(screen.getByRole('dialog')).toBeInTheDocument());

    await fireEvent.keyDown(screen.getByRole('dialog'), { key: 'Escape' });
    expect(onClose).toHaveBeenCalledTimes(1);
  });

  it('closes only the open list on Escape', async () => {
    const onClose = vi.fn();
    render(PurchaseDialog, { props: { ...baseProps, onClose } });
    const trigger = await screen.findByLabelText('Purchase Condition (optional)');
    await fireEvent.click(trigger);
    await waitFor(() => expect(trigger).toHaveAttribute('data-state', 'open'));

    await fireEvent.keyDown(trigger, { key: 'Escape' });
    await waitFor(() => expect(trigger).toHaveAttribute('data-state', 'closed'));
    expect(onClose).not.toHaveBeenCalled();
  });

  it('renders purchase, model, and box condition triggers', async () => {
    render(PurchaseDialog, { props: baseProps });
    await waitFor(() => {
      // The three select triggers are identifiable by their labels
      expect(screen.getByLabelText('Purchase Condition (optional)')).toBeInTheDocument();
      expect(screen.getByLabelText('Model Condition (optional)')).toBeInTheDocument();
      expect(screen.getByLabelText('Box Condition (optional)')).toBeInTheDocument();
      // Placeholders are shown in the triggers when nothing is selected
      expect(screen.getAllByText('-- Select --')).toHaveLength(3);
    });
  });

  it('prefills price from initialPriceAmount prop', async () => {
    render(PurchaseDialog, { props: { ...baseProps, initialPriceAmount: 4999 } });
    await waitFor(() => {
      const input = screen.getByLabelText('Price Paid (optional)') as HTMLInputElement;
      expect(input.value).not.toBe('');
    });
  });

  it('calls purchaseWishlistItem and onSuccess on valid submit', async () => {
    mockPurchaseWishlistItem.mockResolvedValue(null);
    render(PurchaseDialog, {
      props: { ...baseProps, onSuccess: vi.fn(), onClose: vi.fn() }
    });

    await waitFor(() => expect(screen.getByLabelText('Price Paid (optional)')).toBeInTheDocument());

    // Set the price input value via native DOM + input event + blur (triggers value binding in CurrencyInput)
    const priceInput = screen.getByLabelText('Price Paid (optional)') as HTMLInputElement;
    priceInput.value = '49.99';
    await fireEvent.input(priceInput);
    await fireEvent.blur(priceInput);

    const form = document.querySelector('form') as HTMLFormElement;
    await fireEvent.submit(form);

    await waitFor(() => {
      expect(mockPurchaseWishlistItem).toHaveBeenCalled();
    });
  });

  it('tells that the purchase was saved, and lets the page refresh the collection', async () => {
    mockPurchaseWishlistItem.mockResolvedValue(null);
    const onSuccess = vi.fn();
    render(PurchaseDialog, { props: { ...baseProps, initialPriceAmount: 4999, onSuccess } });

    await screen.findByLabelText('Price Paid (optional)');
    await fireEvent.submit(document.querySelector('form') as HTMLFormElement);

    await waitFor(() => expect(onSuccess).toHaveBeenCalledOnce());
    expect(mockToaster.success).toHaveBeenCalledWith('Purchase recorded', { duration: 2000 });
  });

  it('does not save a price that cannot be read', async () => {
    render(PurchaseDialog, { props: baseProps });

    const priceInput = (await screen.findByLabelText('Price Paid (optional)')) as HTMLInputElement;
    await fireEvent.input(priceInput, { target: { value: '1.23.45' } });
    await fireEvent.blur(priceInput);
    await fireEvent.submit(document.querySelector('form') as HTMLFormElement);

    expect(priceInput).toHaveAttribute('aria-invalid', 'true');
    expect(mockPurchaseWishlistItem).not.toHaveBeenCalled();
  });

  it('shows error message when save fails', async () => {
    mockPurchaseWishlistItem.mockRejectedValue({
      DatabaseError: { message: 'Save failed', error_id: 'e-1' }
    });
    const onSuccess = vi.fn();
    render(PurchaseDialog, { props: { ...baseProps, onSuccess } });

    await waitFor(() => expect(screen.getByLabelText('Price Paid (optional)')).toBeInTheDocument());

    const priceInput = screen.getByLabelText('Price Paid (optional)') as HTMLInputElement;
    priceInput.value = '49.99';
    await fireEvent.input(priceInput);
    await fireEvent.blur(priceInput);

    const form = document.querySelector('form') as HTMLFormElement;
    await fireEvent.submit(form);

    await waitFor(() => {
      expect(screen.getByText('Failed to save purchase. Please try again.')).toBeInTheDocument();
    });
    expect(onSuccess).not.toHaveBeenCalled();
    expect(mockToaster.success).not.toHaveBeenCalled();
  });

  it('stays open while the purchase is being saved', async () => {
    let save = () => {};
    mockPurchaseWishlistItem.mockReturnValue(
      new Promise<null>((resolve) => (save = () => resolve(null)))
    );
    const onClose = vi.fn();
    const onSuccess = vi.fn();
    render(PurchaseDialog, {
      props: { ...baseProps, initialPriceAmount: 4999, onClose, onSuccess }
    });
    await fireEvent.submit(document.querySelector('form') as HTMLFormElement);

    await fireEvent.keyDown(screen.getByRole('dialog'), { key: 'Escape' });
    expect(onClose).not.toHaveBeenCalled();
    expect(screen.getByRole('dialog')).toBeInTheDocument();

    save();
    await waitFor(() => expect(onSuccess).toHaveBeenCalledOnce());
  });

  it('can still be saved when the sellers cannot be loaded', async () => {
    vi.spyOn(console, 'error').mockImplementation(() => {});
    mockGetSellers.mockRejectedValue(new Error('locked'));
    mockPurchaseWishlistItem.mockResolvedValue(null);
    const onSuccess = vi.fn();
    render(PurchaseDialog, { props: { ...baseProps, initialPriceAmount: 4999, onSuccess } });

    expect(await screen.findByText('Could not load the sellers')).toBeInTheDocument();
    await fireEvent.submit(document.querySelector('form') as HTMLFormElement);
    await waitFor(() => expect(onSuccess).toHaveBeenCalledOnce());
  });
});
