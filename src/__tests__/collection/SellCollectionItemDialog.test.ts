import { beforeEach, describe, expect, it, vi } from 'vitest';
import { cleanup, fireEvent, render, screen, waitFor } from '@testing-library/svelte';
import userEvent from '@testing-library/user-event';

const commands = vi.hoisted(() => ({
  sellCollectionItem: vi.fn(),
  updateCollectionItem: vi.fn(),
  getFormationUsages: vi.fn()
}));

vi.mock('#lib/features/collecting/CollectionState.svelte.ts', async (importOriginal) =>
  (await import('../mocks/collection-context')).withCollectionContext(importOriginal)
);
vi.mock('#lib/bindings.ts', () => ({ commands }));

import type { SoldInfo } from '#lib/bindings.ts';
import SellCollectionItemDialog from '#lib/features/collecting/components/SellCollectionItemDialog.svelte';

/** Opens the dialog as the app does: mounted closed, then opened */
async function renderDialog(
  props: { purchaseDate?: string | null; vehicleIds?: string[]; sale?: SoldInfo } = {}
) {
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
const submit = () => screen.getByRole('button', { name: 'Confirm sale' });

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

  it('should say first which formations use the item', async () => {
    commands.getFormationUsages.mockResolvedValue([
      { owned_rolling_stock_id: 'mine', formation_id: 'a', formation_name: 'Rapido' },
      { owned_rolling_stock_id: 'other', formation_id: 'b', formation_name: 'Local' }
    ]);
    await renderDialog({ vehicleIds: ['mine'] });

    expect(await screen.findByText(/^In use in formations: Rapido\. /)).toBeInTheDocument();
  });

  it('should not record a sale without a price', async () => {
    const { onClose } = await renderDialog();

    await fireEvent.click(submit());

    expect(screen.getByRole('alert')).toHaveTextContent('Sale price is required');
    expect(commands.sellCollectionItem).not.toHaveBeenCalled();
    expect(onClose).not.toHaveBeenCalled();
  });

  it('should refuse a negative price and tell why', async () => {
    const { onClose } = await renderDialog();
    await enterPrice('-7');

    await fireEvent.click(submit());

    expect(screen.getByRole('alert')).toHaveTextContent('Sale price must be zero or greater');
    expect(commands.sellCollectionItem).not.toHaveBeenCalled();
    expect(onClose).not.toHaveBeenCalled();
  });

  it('should accept a price of zero', async () => {
    await renderDialog();
    await enterPrice('0');

    await fireEvent.click(submit());

    await waitFor(() =>
      expect(commands.sellCollectionItem).toHaveBeenCalledWith(
        expect.objectContaining({ amount: 0 })
      )
    );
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

  it('should correct a sale, starting from what is recorded', async () => {
    commands.updateCollectionItem.mockResolvedValue(null);
    const { onClose } = await renderDialog({
      sale: {
        id: 'purchase-1',
        purchaseDate: '2026-01-01',
        purchasePrice: null,
        saleDate: '2026-02-01',
        salePrice: { amount: 5000, currency: 'USD' },
        seller: null,
        buyer: 'buyer-1'
      }
    });

    await enterPrice('70.00');
    await fireEvent.click(screen.getByRole('button', { name: 'Save' }));

    await waitFor(() => expect(onClose).toHaveBeenCalledOnce());
    expect(commands.sellCollectionItem).not.toHaveBeenCalled();
    expect(commands.updateCollectionItem.mock.calls[0][0].update).toEqual({
      kind: 'sale',
      data: { sale: { saleDate: '2026-02-01', amount: 7000, currency: 'USD', buyerId: 'buyer-1' } }
    });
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

  describe('when it is opened again', () => {
    /** Keeps `open` in step with `onClose`, as the page does */
    async function renderInPage() {
      const onClose = vi.fn(() => rerender({ open: false }));
      const { rerender } = render(SellCollectionItemDialog, {
        props: {
          open: false,
          itemId: 'item-1',
          defaultCurrency: 'CHF',
          buyers: [{ id: 'buyer-1', name: 'Model shop' }] as never,
          onClose
        }
      });
      await rerender({ open: true });
      return { onClose, rerender };
    }

    const closings = {
      Cancel: () => userEvent.click(screen.getByRole('button', { name: 'Cancel' })),
      'the close button': () => userEvent.click(screen.getByRole('button', { name: 'Close' })),
      Escape: () => userEvent.keyboard('{Escape}'),
      'a click outside': async () => {
        const overlay = document.querySelector('[data-slot="dialog-overlay"]');
        // jsdom has no layout: the content is at 0,0 without a size
        const coords = { clientX: 50, clientY: 50 };
        await userEvent.pointer([{ keys: '[MouseLeft]', target: overlay as Element, coords }]);
      }
    };

    it.each(Object.entries(closings))('should be empty after %s', async (_, close) => {
      commands.sellCollectionItem.mockRejectedValueOnce(new Error('failed'));
      const { onClose, rerender } = await renderInPage();
      await userEvent.click(screen.getByRole('button', { name: /Not recorded/ }));
      await userEvent.click(await screen.findByRole('button', { name: 'Model shop' }));
      await enterPrice('7');
      await fireEvent.click(submit());
      await screen.findByRole('alert');
      // Not read yet: the field reads it when it loses the focus
      await userEvent.clear(price());
      await userEvent.type(price(), '-8');

      await close();
      const discard = await screen.findByRole('button', { name: 'Discard' });
      expect(onClose).not.toHaveBeenCalled();
      await fireEvent.click(discard);
      await waitFor(() => expect(onClose).toHaveBeenCalledOnce());
      await waitFor(() => expect(screen.queryByRole('dialog')).not.toBeInTheDocument());
      await rerender({ open: true });

      expect(price()).toHaveValue('');
      expect(screen.queryByRole('alert')).not.toBeInTheDocument();
      expect(screen.getByRole('button', { name: /Not recorded/ })).toBeInTheDocument();
    });

    it('should be empty for another model, and keep the text when the same one reloads', async () => {
      const { rerender } = await renderInPage();
      await enterPrice('7');

      await rerender({ itemId: 'item-1', buyers: [] });
      expect(price()).toHaveValue('7.00');

      await rerender({ itemId: 'item-2' });
      await waitFor(() => expect(price()).toHaveValue(''));
    });

    it('should stay open while the sale is being recorded', async () => {
      let finish = () => {};
      commands.sellCollectionItem.mockReturnValueOnce(
        new Promise<null>((resolve) => (finish = () => resolve(null)))
      );
      const { onClose } = await renderInPage();
      await enterPrice('7');
      await fireEvent.click(submit());

      await userEvent.keyboard('{Escape}');
      expect(onClose).not.toHaveBeenCalled();
      expect(screen.getByRole('dialog')).toBeInTheDocument();

      finish();
      await waitFor(() => expect(onClose).toHaveBeenCalledOnce());
    });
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
    await renderDialog({ purchaseDate: '2026-03-10' });
    await enterPrice('55');
    await userEvent.click(screen.getByRole('button', { name: /15/ }));
    await userEvent.click(await screen.findByRole('button', { name: /March 9/ }));

    await fireEvent.click(submit());

    expect(screen.getByRole('alert')).toHaveTextContent(
      "The sale date can't be before the purchase date"
    );
    expect(commands.sellCollectionItem).not.toHaveBeenCalled();

    // The only match once the calendar has closed
    await userEvent.click(await screen.findByRole('button', { name: /9/ }));
    await userEvent.click(await screen.findByRole('button', { name: /March 10/ }));

    await waitFor(() => expect(screen.queryByRole('alert')).not.toBeInTheDocument());
    await fireEvent.click(submit());
    await waitFor(() =>
      expect(commands.sellCollectionItem).toHaveBeenCalledWith(
        expect.objectContaining({ saleDate: '2026-03-10' })
      )
    );
  });

  it('should not offer the days after today', async () => {
    await renderDialog();

    await userEvent.click(screen.getByRole('button', { name: /15/ }));

    const day = (name: RegExp) => screen.findByRole('button', { name });
    expect(await day(/March 15/)).not.toHaveAttribute('data-disabled');
    expect(await day(/March 16/)).toHaveAttribute('data-disabled');
  });

  it.each(['2026-03-15', null])('should accept a sale today when bought on %s', async (date) => {
    await renderDialog({ purchaseDate: date });
    await enterPrice('55');

    await fireEvent.click(submit());

    await waitFor(() => expect(commands.sellCollectionItem).toHaveBeenCalledOnce());
  });
});
