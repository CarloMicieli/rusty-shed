import { cleanup, render, screen, waitFor, within } from '@testing-library/svelte';
import userEvent from '@testing-library/user-event';
import { beforeEach, describe, expect, it, vi } from 'vitest';

const commands = vi.hoisted(() => ({ createSeller: vi.fn() }));
vi.mock('#lib/bindings.ts', () => ({ commands }));

import { PurchaseFields } from '#lib/features/accessories/index.ts';

const values = {
  id: 'test',
  products: [{ value: 'product', label: 'Product' }],
  sellers: [{ id: 'shop', name: 'Shop' }],
  productId: 'product',
  quantity: 4,
  unitPrice: 1250,
  currency: 'EUR' as const,
  sellerId: '',
  purchaseDate: '2026-11-27'
};

describe('PurchaseFields', () => {
  beforeEach(() => cleanup());

  it('asks for the price of one unit, and shows the total of all', () => {
    render(PurchaseFields, values);
    expect(screen.getByLabelText('Unit Price *')).toHaveValue('12.50');
    expect(screen.getByText(/^Total:/)).toHaveTextContent('50.00');
  });

  it('shows no total for a single unit', () => {
    render(PurchaseFields, { ...values, quantity: 1 });
    expect(screen.queryByText(/^Total:/)).not.toBeInTheDocument();
  });

  it('shows what was paid while the purchase costs the same', async () => {
    const paid = { quantity: 3, total: 1000 };
    const { rerender } = render(PurchaseFields, { ...values, quantity: 3, unitPrice: 333, paid });
    expect(screen.getByText(/^Total:/)).toHaveTextContent('10.00');
    await rerender({ quantity: 4 });
    expect(screen.getByText(/^Total:/)).toHaveTextContent('13.32');
  });

  it('only lets the product change when one can be added', async () => {
    const onAddProduct = vi.fn();
    const { rerender } = render(PurchaseFields, values);
    expect(screen.getByLabelText('Product *')).toBeDisabled();

    await rerender({ onAddProduct, addProductLabel: 'New product' });
    expect(screen.getByLabelText('Product *')).toBeEnabled();
    await userEvent.setup().click(screen.getByRole('button', { name: 'New product' }));
    expect(onAddProduct).toHaveBeenCalledOnce();
  });

  it('opens the form of a new seller outside of the one it is in', async () => {
    const { container } = render(PurchaseFields, values);
    const user = userEvent.setup();
    await user.click(screen.getByRole('button', { name: 'Add seller' }));
    const panel = await screen.findByRole('dialog');
    expect(container).not.toContainElement(panel);

    await user.click(within(panel).getByRole('button', { name: 'Cancel' }));
    await waitFor(() => expect(screen.queryByRole('dialog')).not.toBeInTheDocument());
  });
});
