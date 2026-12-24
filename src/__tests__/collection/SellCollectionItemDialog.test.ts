import { beforeEach, describe, expect, it, vi } from 'vitest';
import { cleanup, fireEvent, render, screen, waitFor } from '@testing-library/svelte';
import userEvent from '@testing-library/user-event';

const commands = vi.hoisted(() => ({ sellCollectionItem: vi.fn() }));

vi.mock('$lib/bindings', () => ({ commands }));

import SellCollectionItemDialog from '$lib/features/collection/components/SellCollectionItemDialog.svelte';

/** Opens the dialog as the app does: mounted closed, then opened */
async function renderDialog(props: { purchaseDate?: string | null } = {}) {
  const onClose = vi.fn();
  const onSold = vi.fn(() => Promise.resolve());
  const { rerender } = render(SellCollectionItemDialog, {
    props: {
      open: false,
      itemId: 'item-1',
      defaultCurrency: 'CHF',
      buyers: [{ id: 'buyer-1', name: 'Model shop' }] as never,
      onClose,
      onSold,
      ...props
    }
  });
  await rerender({ open: true });
  return { onClose, onSold };
}

const price = () => screen.getByRole('textbox', { name: 'Sale Price' });
const submit = () => screen.getByRole('button', { name: 'Confirm Sale' });

/** Types a price and leaves the field, which is when it is taken */
async function enterPrice(value: string) {
  await fireEvent.input(price(), { target: { value } });
  await fireEvent.blur(price());
}

describe('SellCollectionItemDialog', () => {
  beforeEach(() => {
    cleanup();
    vi.clearAllMocks();
    vi.setSystemTime(new Date('2026-03-15T12:00:00Z'));
    commands.sellCollectionItem.mockResolvedValue(null);
  });

  it('should not record a sale without a price', async () => {
    const { onClose } = await renderDialog();

    await fireEvent.click(submit());

    expect(screen.getByRole('alert')).toHaveTextContent('Sale price is required');
    expect(commands.sellCollectionItem).not.toHaveBeenCalled();
    expect(onClose).not.toHaveBeenCalled();
  });

  it('should record the date, price, currency and buyer, then close', async () => {
    const { onClose, onSold } = await renderDialog();
    await enterPrice('120,50');
    await fireEvent.click(screen.getByRole('button', { name: /Not recorded/ }));
    await fireEvent.click(await screen.findByRole('button', { name: 'Model shop' }));

    await fireEvent.click(submit());

    await waitFor(() => expect(onClose).toHaveBeenCalledOnce());
    expect(commands.sellCollectionItem).toHaveBeenCalledExactlyOnceWith({
      itemId: 'item-1',
      saleDate: '2026-03-15',
      amount: 12050,
      currency: 'CHF',
      buyerId: 'buyer-1'
    });
    expect(onSold).toHaveBeenCalledOnce();
  });

  it('should send no buyer when none is chosen', async () => {
    await renderDialog();
    await enterPrice('10');

    await fireEvent.click(submit());

    await waitFor(() =>
      expect(commands.sellCollectionItem).toHaveBeenCalledWith(
        expect.objectContaining({ buyerId: null })
      )
    );
  });

  it('should stay open with the entered price when the sale fails', async () => {
    commands.sellCollectionItem.mockRejectedValueOnce({
      DatabaseError: { message: 'database is locked', error_id: 'ERR-1' }
    });
    const { onClose, onSold } = await renderDialog();
    await enterPrice('10');

    await fireEvent.click(submit());

    expect(await screen.findByRole('alert')).toHaveTextContent('Failed to record sale');
    expect(price()).toHaveValue('10.00');
    expect(submit()).toBeEnabled();
    expect(onClose).not.toHaveBeenCalled();
    expect(onSold).not.toHaveBeenCalled();
  });

  it('should refuse a date before the purchase until it is corrected', async () => {
    await renderDialog({ purchaseDate: '2026-03-16' });
    await enterPrice('55');

    await fireEvent.click(submit());

    expect(screen.getByRole('alert')).toHaveTextContent(
      "The sale date can't be before the purchase date"
    );
    expect(commands.sellCollectionItem).not.toHaveBeenCalled();

    await userEvent.click(screen.getByRole('button', { name: /15/ }));
    await userEvent.click(await screen.findByRole('button', { name: /March 16/ }));

    await waitFor(() => expect(screen.queryByRole('alert')).not.toBeInTheDocument());
    await fireEvent.click(submit());
    await waitFor(() =>
      expect(commands.sellCollectionItem).toHaveBeenCalledWith(
        expect.objectContaining({ saleDate: '2026-03-16' })
      )
    );
  });

  it.each(['2026-03-15', null])('should accept a sale today when bought on %s', async (date) => {
    await renderDialog({ purchaseDate: date });
    await enterPrice('55');

    await fireEvent.click(submit());

    await waitFor(() => expect(commands.sellCollectionItem).toHaveBeenCalledOnce());
  });
});
