import { cleanup, fireEvent, render, screen, waitFor } from '@testing-library/svelte';
import { beforeEach, describe, expect, it, vi } from 'vitest';

const mockCommands = vi.hoisted(() => ({
  getSellers: vi.fn()
}));
const datePicker = vi.hoisted(() => ({
  props: null as { value: string | null; onSelect: (iso: string | null) => void } | null
}));
const mockCollectionState = vi.hoisted(() => ({
  receivePreorder: vi.fn(),
  updateItem: vi.fn()
}));

const toaster = vi.hoisted(() => ({ success: vi.fn(), error: vi.fn() }));

vi.mock('#lib/toaster.ts', () => ({ toaster }));
vi.mock('#lib/bindings.ts', () => ({ commands: mockCommands }));
vi.mock('#lib/features/collecting/CollectionState.svelte.ts', () => ({
  getCollectionContext: () => mockCollectionState
}));
vi.mock('#lib/state/regional.svelte.ts', async (importOriginal) => {
  const { regionalManager } =
    await importOriginal<typeof import('#lib/state/regional.svelte.ts')>();
  regionalManager.getCurrencySymbol = () => 'EUR ';
  regionalManager.formatDate = (date) => String(date);
  return { regionalManager };
});
vi.mock('#lib/paraglide/runtime.js', () => ({ getLocale: () => 'en-US' }));
vi.mock('#lib/paraglide/messages.js', async (importOriginal) => {
  const actual = (await importOriginal()) as Record<string, unknown>;
  return Object.fromEntries(
    Object.entries(actual).map(([key, value]) => [
      key,
      typeof value === 'function' ? () => key : value
    ])
  );
});
vi.mock('#lib/components/InPlaceEdit.svelte', () => ({
  default: function InPlaceEditStub() {}
}));
vi.mock('#lib/components/InPlaceSelectEdit.svelte', () => ({
  default: function InPlaceSelectEditStub() {}
}));
vi.mock('#lib/components/DatePickerInput.svelte', () => ({
  default: function DatePickerInputStub(_anchor: unknown, props: typeof datePicker.props) {
    datePicker.props = props;
  }
}));
vi.mock('#lib/components/CurrencyInput.svelte', () => ({
  default: function CurrencyInputStub() {}
}));
vi.mock('#lib/features/collecting/components/SellCollectionItemDialog.svelte', () => ({
  default: function SellCollectionItemDialogStub() {}
}));

import CollectionItemDetails from '#lib/features/collecting/components/CollectionItemDetails.svelte';
import type { CollectionItemView } from '#lib/bindings.ts';

const ownedItem = {
  id: 'item-1',
  removedDate: null,
  purchaseInfo: null,
  notes: 'Original notes'
};

describe('CollectionItemDetails', () => {
  beforeEach(() => {
    cleanup();
    vi.clearAllMocks();
    datePicker.props = null;
    mockCommands.getSellers.mockResolvedValue([]);
    mockCollectionState.updateItem.mockResolvedValue({ ok: true, data: null });
    mockCollectionState.receivePreorder.mockResolvedValue({ ok: true, data: null });
  });

  it('renders owned status and sell action', async () => {
    render(CollectionItemDetails, {
      props: { item: ownedItem as unknown as CollectionItemView, seller: null }
    });
    await waitFor(() => expect(mockCommands.getSellers).toHaveBeenCalledOnce());

    expect(screen.getByText('collection_item_status_owned')).toBeInTheDocument();
    expect(screen.getByRole('button', { name: 'collection_item_sell_action' })).toBeInTheDocument();
  });

  it('tells that the sellers could not be loaded, and loads them again', async () => {
    vi.spyOn(console, 'error').mockImplementation(() => {});
    mockCommands.getSellers.mockRejectedValueOnce(new Error('locked'));
    render(CollectionItemDetails, {
      props: { item: ownedItem as unknown as CollectionItemView, seller: null }
    });

    expect(await screen.findByText('wishlist_price_error_load_sellers')).toBeInTheDocument();
    await fireEvent.click(screen.getByRole('button', { name: 'maintenance_error_retry' }));

    await waitFor(() =>
      expect(screen.queryByText('wishlist_price_error_load_sellers')).not.toBeInTheDocument()
    );
    expect(mockCommands.getSellers).toHaveBeenCalledTimes(2);
  });

  it('renders preorder status, deposit, remaining balance, and receive action', async () => {
    const onItemUpdated = vi.fn().mockResolvedValue(undefined);
    render(CollectionItemDetails, {
      props: {
        item: {
          id: 'item-1',
          removedDate: null,
          notes: null,
          purchaseInfo: {
            kind: 'preOrdered',
            data: {
              deposit: { amount: 2000, currency: 'EUR' },
              totalPrice: { amount: 5000, currency: 'EUR' },
              expectedDate: '2027-01-15'
            }
          }
        } as unknown as CollectionItemView,
        seller: null,
        onItemUpdated
      }
    });

    expect(screen.getAllByText('collection_item_status_preordered').length).toBeGreaterThan(0);
    expect(screen.getByText('2027-01-15')).toBeInTheDocument();
    expect(screen.getByText('€20.00')).toBeInTheDocument();
    expect(screen.getByText('€50.00')).toBeInTheDocument();

    await fireEvent.click(screen.getByRole('button', { name: 'collection_item_receive_action' }));
    await waitFor(() => expect(mockCollectionState.receivePreorder).toHaveBeenCalled());
    await waitFor(() => expect(onItemUpdated).toHaveBeenCalledOnce());
    expect(toaster.success).toHaveBeenCalledOnce();

    mockCollectionState.receivePreorder.mockResolvedValue({
      ok: false,
      error: { kind: 'database', message: 'locked', retryable: true }
    });
    await fireEvent.click(screen.getByRole('button', { name: 'collection_item_receive_action' }));
    await waitFor(() =>
      expect(toaster.error).toHaveBeenCalledWith('error_toast_database', {
        duration: 5000
      })
    );
    expect(onItemUpdated).toHaveBeenCalledOnce();
  });

  it('renders sold status and positive profit/loss', () => {
    render(CollectionItemDetails, {
      props: {
        item: {
          id: 'item-1',
          removedDate: '2026-11-20',
          notes: null,
          purchaseInfo: {
            kind: 'sold',
            data: {
              purchaseDate: '2025-01-15',
              purchasePrice: { amount: 3000, currency: 'EUR' },
              saleDate: '2026-11-20',
              salePrice: { amount: 4500, currency: 'EUR' }
            }
          }
        } as unknown as CollectionItemView,
        seller: null
      }
    });

    expect(screen.getByText('collection_item_status_sold')).toBeInTheDocument();
    expect(screen.getByText('2026-11-20')).toBeInTheDocument();
    expect(screen.getByText('collection_item_profit_loss_title')).toBeInTheDocument();
  });

  it('renders negative profit/loss for sold items', () => {
    render(CollectionItemDetails, {
      props: {
        item: {
          id: 'item-1',
          removedDate: '2026-11-20',
          notes: null,
          purchaseInfo: {
            kind: 'sold',
            data: {
              purchaseDate: '2025-01-15',
              purchasePrice: { amount: 5000, currency: 'EUR' },
              saleDate: '2026-11-20',
              salePrice: { amount: 3000, currency: 'EUR' }
            }
          }
        } as unknown as CollectionItemView,
        seller: null
      }
    });

    expect(screen.getByText('collection_item_profit_loss_title')).toBeInTheDocument();
  });

  it('opens price editing for owned items', async () => {
    render(CollectionItemDetails, {
      props: {
        item: {
          ...ownedItem,
          purchaseInfo: {
            kind: 'purchased',
            data: {
              purchaseDate: '2026-01-15',
              price: { amount: 2500, currency: 'EUR' }
            }
          }
        } as unknown as CollectionItemView,
        seller: null
      }
    });

    const priceButton = screen
      .getAllByRole('button')
      .find((button) => button.textContent?.includes('€25.00'));
    expect(priceButton).toBeDefined();
  });

  const conversion = {
    value: { amount: 2580, currency: 'EUR' },
    rate: '0.86',
    rateDate: '2026-01-14',
    provider: 'FRANKFURTER'
  };
  const price = { amount: 3000, currency: 'USD' };

  function renderItem(item: object) {
    render(CollectionItemDetails, {
      props: { item: { ...ownedItem, ...item } as unknown as CollectionItemView, seller: null }
    });
  }

  it('shows what a price in another currency is worth', () => {
    renderItem({
      conversion,
      purchaseInfo: { kind: 'purchased', data: { purchaseDate: '2026-01-15', price } }
    });
    expect(screen.getByText('$30.00')).toBeInTheDocument();
    expect(screen.getByText('collection_item_conversion')).toBeInTheDocument();
    expect(screen.queryByText('collection_item_not_converted')).not.toBeInTheDocument();
  });

  it('warns about a price that no total includes', () => {
    renderItem({
      purchaseInfo: { kind: 'purchased', data: { purchaseDate: '2026-01-15', price } }
    });
    expect(screen.getByText('collection_item_not_converted')).toBeInTheDocument();
  });

  it('compares the sale with the converted value, and only in the same currency', () => {
    const data = {
      purchaseDate: '2026-01-15',
      purchasePrice: price,
      saleDate: '2026-11-20',
      salePrice: { amount: 4500, currency: 'EUR' }
    };
    renderItem({ conversion, removedDate: '2026-11-20', purchaseInfo: { kind: 'sold', data } });
    expect(screen.getByText('+€19.20')).toBeInTheDocument();
    cleanup();

    renderItem({ removedDate: '2026-11-20', purchaseInfo: { kind: 'sold', data } });
    expect(screen.queryByText('collection_item_profit_loss_title')).not.toBeInTheDocument();
  });

  it('changes the currency, and explains why it could not be saved', async () => {
    mockCollectionState.updateItem.mockResolvedValue({
      ok: false,
      error: { kind: 'exchange_rate', message: 'error_exchange_rate_missing', retryable: true }
    });
    renderItem({
      purchaseInfo: {
        kind: 'purchased',
        data: { purchaseDate: '2026-01-15', price: { amount: 2500, currency: 'EUR' } }
      }
    });
    await fireEvent.click(screen.getByRole('button', { name: '€25.00' }));
    const currency = screen.getByRole('combobox', { name: 'currency_label' });
    await fireEvent.change(currency, { target: { value: 'USD' } });
    await fireEvent.keyDown(currency, { key: 'Enter' });

    expect(await screen.findByRole('alert')).toHaveTextContent('error_exchange_rate_missing');
    expect(mockCollectionState.updateItem).toHaveBeenCalledExactlyOnceWith('item-1', {
      kind: 'price',
      data: { amount: 2500, currency: 'USD' }
    });
    expect(currency).toBeInTheDocument();
  });

  describe('the purchase date of a sold item', () => {
    const sold = (purchaseDate: string) => ({
      removedDate: '2026-11-10',
      purchaseInfo: {
        kind: 'sold',
        data: {
          purchaseDate,
          purchasePrice: null,
          saleDate: '2026-11-10',
          salePrice: { amount: 5500, currency: 'EUR' }
        }
      }
    });

    it.each(['2026-11-09', '2026-11-10'])('is only shown when it is %s', (purchaseDate) => {
      renderItem(sold(purchaseDate));

      expect(datePicker.props).toBeNull();
      expect(screen.queryByText('collection_item_purchase_after_sale')).not.toBeInTheDocument();
    });

    it('can be corrected when it is after the sale, but not to another wrong day', async () => {
      renderItem(sold('2026-12-24'));

      expect(screen.getByText('collection_item_purchase_after_sale')).toBeInTheDocument();
      expect(datePicker.props?.value).toBe('2026-12-24');

      datePicker.props?.onSelect('2026-11-11');
      expect(mockCollectionState.updateItem).not.toHaveBeenCalled();

      datePicker.props?.onSelect('2026-11-10');
      await waitFor(() =>
        expect(mockCollectionState.updateItem).toHaveBeenCalledExactlyOnceWith('item-1', {
          kind: 'purchaseDate',
          data: { purchase_date: '2026-11-10' }
        })
      );
    });
  });
});
