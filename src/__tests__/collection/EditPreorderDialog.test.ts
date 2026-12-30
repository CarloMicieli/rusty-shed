import { beforeEach, describe, expect, it, vi } from 'vitest';
import { fireEvent, render, screen, waitFor } from '@testing-library/svelte';

const commands = vi.hoisted(() => ({ updateCollectionItem: vi.fn(), getCollection: vi.fn() }));

vi.mock('#lib/features/collecting/CollectionState.svelte.ts', async (importOriginal) =>
  (await import('../mocks/collection-context')).withCollectionContext(importOriginal)
);
vi.mock('#lib/bindings.ts', () => ({ commands }));
vi.mock('#lib/toaster.ts', () => ({ toaster: { success: vi.fn(), error: vi.fn() } }));

import type { PreOrderInfo } from '#lib/bindings.ts';
import EditPreorderDialog from '#lib/features/collecting/components/EditPreorderDialog.svelte';

const preorder: PreOrderInfo = {
  id: 'trn:purchase:1',
  orderDate: '2026-01-10',
  deposit: { amount: 2000, currency: 'EUR' },
  totalPrice: { amount: 19900, currency: 'EUR' },
  seller: null,
  expectedDate: '2026-05-01'
};

function renderDialog() {
  const onClose = vi.fn();
  render(EditPreorderDialog, { itemId: 'item-1', preorder, onClose });
  return { onClose };
}

const deposit = () => screen.getByRole('textbox', { name: 'Deposit Paid' });
const save = () => fireEvent.click(screen.getByRole('button', { name: 'Save' }));

/** Types an amount and leaves the field, which is when it is taken */
async function enter(field: HTMLElement, value: string) {
  await fireEvent.input(field, { target: { value } });
  await fireEvent.blur(field);
}

const saved = () => commands.updateCollectionItem.mock.calls.map(([args]) => args.update);

describe('EditPreorderDialog', () => {
  beforeEach(() => {
    vi.clearAllMocks();
    commands.updateCollectionItem.mockResolvedValue(null);
    commands.getCollection.mockResolvedValue({ items: [] });
  });

  it('saves the changed deposit, and can take the expected date away', async () => {
    const { onClose } = renderDialog();
    await enter(deposit(), '50.00');
    await fireEvent.click(screen.getByRole('button', { name: 'Remove the date' }));
    await save();

    await waitFor(() => expect(onClose).toHaveBeenCalledOnce());
    expect(saved()).toEqual([
      {
        kind: 'preorder',
        data: { deposit_amount: 5000, total_amount: 19900, currency: 'EUR', expected_date: null }
      }
    ]);
  });

  it('refuses a deposit above the total', async () => {
    renderDialog();
    await enter(deposit(), '200.00');
    expect(screen.getByRole('alert')).toBeInTheDocument();
    await save();
    expect(saved()).toEqual([]);
  });

  it('stays open and tells when it could not be saved', async () => {
    vi.spyOn(console, 'error').mockImplementation(() => {});
    commands.updateCollectionItem.mockRejectedValue({
      DatabaseError: { message: 'locked', error_id: 'e-1' }
    });
    const { onClose } = renderDialog();
    await save();
    expect(await screen.findByRole('alert')).toBeInTheDocument();
    expect(onClose).not.toHaveBeenCalled();
  });
});
