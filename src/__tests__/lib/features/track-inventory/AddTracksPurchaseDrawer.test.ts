import { beforeEach, describe, expect, it, vi } from 'vitest';
import { fireEvent, render, screen, waitFor } from '@testing-library/svelte';

// The test setup stubs form submission, so the drawer's save handler is captured
// and called with the form values instead
const captured = vi.hoisted(() => ({
  onUpdate: undefined as
    undefined | ((event: { form: { valid: boolean }; cancel: () => void }) => Promise<void>)
}));
const validation = vi.hoisted(() => ({ errors: {} as Record<string, string[]> }));
const service = vi.hoisted(() => ({ addPurchase: vi.fn(), updatePurchase: vi.fn() }));

vi.mock('sveltekit-superforms', async () => {
  const { writable } = await import('svelte/store');
  return {
    superForm: (
      initial: Record<string, unknown>,
      options: { onUpdate: NonNullable<typeof captured.onUpdate> }
    ) => {
      captured.onUpdate = options.onUpdate;
      const form = writable(initial);
      return {
        form,
        errors: writable(validation.errors),
        tainted: writable(undefined),
        enhance: () => ({}),
        reset: ({ data }: { data: Record<string, unknown> }) => form.set(data),
        isTainted: () => false
      };
    }
  };
});
vi.mock('sveltekit-superforms/adapters', () => ({ zod4: () => undefined }));
vi.mock('#lib/bindings.ts', () => ({
  commands: {
    getRailwayTrackProducts: vi.fn().mockResolvedValue([]),
    getSellers: vi.fn().mockResolvedValue([]),
    getManufacturers: vi.fn().mockResolvedValue([])
  }
}));
vi.mock('#lib/features/track-inventory/TrackInventoryState.svelte.ts', () => ({
  getTrackInventoryContext: () => service
}));

import AddTracksPurchaseDrawer from '#lib/features/track-inventory/components/AddTracksPurchaseDrawer.svelte';
import { normalizeError } from '#lib/shared/services/index.ts';
import { settingsState } from '#lib/state/settings.svelte.ts';
import { makeTrackPurchase } from './fixtures';

async function enterPrice(value: string) {
  const price = await screen.findByLabelText('Unit Price *');
  await fireEvent.input(price, { target: { value } });
  await fireEvent.blur(price);
}

describe('AddTracksPurchaseDrawer', () => {
  beforeEach(() => {
    vi.clearAllMocks();
    service.addPurchase.mockResolvedValue({ ok: true, data: 'trn:track-purchase:new' });
    service.updatePurchase.mockResolvedValue({ ok: true, data: null });
    validation.errors = {};
  });

  it('updates the edited purchase with its total price unchanged', async () => {
    const onClose = vi.fn();
    render(AddTracksPurchaseDrawer, {
      open: true,
      inventoryId: 'main',
      purchase: makeTrackPurchase('42410', '2026-01-31', 1001),
      onClose
    });

    await captured.onUpdate?.({ form: { valid: true }, cancel: () => {} });

    expect(service.updatePurchase).toHaveBeenCalledExactlyOnceWith({
      inventoryId: 'main',
      purchaseId: 'trn:track-purchase:42410',
      trackId: 'trn:track:42410',
      quantity: 4,
      price: { amount: 1001, currency: 'EUR' },
      sellerId: 'trn:seller:model-shop',
      purchaseDate: '2026-01-31'
    });
    expect(service.addPurchase).not.toHaveBeenCalled();
    await waitFor(() => expect(onClose).toHaveBeenCalled());
  });

  it('shows the price of one piece of the edited purchase, and the total that was paid', async () => {
    render(AddTracksPurchaseDrawer, {
      open: true,
      inventoryId: 'main',
      purchase: makeTrackPurchase('42410', '2026-01-31', 1001)
    });
    const price = await screen.findByLabelText('Unit Price *');
    expect(price).toHaveValue('2.50');
    // Four pieces of 2.50 would be 10.00
    expect(screen.getByText(/^Total:/)).toHaveTextContent('10.01');

    await fireEvent.input(price, { target: { value: '3' } });
    await fireEvent.blur(price);
    await captured.onUpdate?.({ form: { valid: true }, cancel: () => {} });
    expect(service.updatePurchase).toHaveBeenCalledExactlyOnceWith(
      expect.objectContaining({ quantity: 4, price: { amount: 1200, currency: 'EUR' } })
    );
  });

  it('sends the price of one piece with the quantity of a new purchase', async () => {
    render(AddTracksPurchaseDrawer, { open: true, inventoryId: 'main' });
    await fireEvent.input(await screen.findByLabelText('Quantity *'), { target: { value: '3' } });
    await enterPrice('12.50');

    await captured.onUpdate?.({ form: { valid: true }, cancel: () => {} });

    expect(service.addPurchase).toHaveBeenCalledExactlyOnceWith(
      expect.objectContaining({ quantity: 3, unitPrice: { amount: 1250, currency: 'EUR' } })
    );
  });

  it('closes once the purchase is saved', async () => {
    const onClose = vi.fn();
    render(AddTracksPurchaseDrawer, { open: true, inventoryId: 'main', onClose });
    await enterPrice('12.50');

    await captured.onUpdate?.({ form: { valid: true }, cancel: () => {} });

    expect(onClose).toHaveBeenCalledOnce();
  });

  it('starts in the currency of the settings and explains a missing exchange rate', async () => {
    settingsState.settings.currency = 'CHF';
    service.addPurchase.mockResolvedValue({
      ok: false,
      error: normalizeError({
        ExchangeRateUnavailable: { reason: 'NO_RATE', message: '', error_id: 'ERR-1' }
      })
    });
    render(AddTracksPurchaseDrawer, { open: true, inventoryId: 'main' });
    await enterPrice('12.50');

    await captured.onUpdate?.({ form: { valid: true }, cancel: () => {} });

    expect(service.addPurchase).toHaveBeenCalledWith(
      expect.objectContaining({ unitPrice: expect.objectContaining({ currency: 'CHF' }) })
    );
    expect(await screen.findByText(/There is no exchange rate/)).toBeInTheDocument();
    settingsState.settings.currency = 'EUR';
  });

  it('adds nothing and updates nothing while the form is invalid', async () => {
    render(AddTracksPurchaseDrawer, { open: true, inventoryId: 'main' });

    await captured.onUpdate?.({ form: { valid: false }, cancel: () => {} });

    expect(service.addPurchase).not.toHaveBeenCalled();
    expect(service.updatePurchase).not.toHaveBeenCalled();
  });

  it('shows why saving failed outside the scrolling form', async () => {
    service.addPurchase.mockResolvedValue({
      ok: false,
      error: { kind: 'unknown', message: 'refused', retryable: false }
    });
    const onClose = vi.fn();
    render(AddTracksPurchaseDrawer, { open: true, inventoryId: 'main', onClose });
    await enterPrice('12.50');

    const event = { form: { valid: true }, cancel: () => {} };
    await captured.onUpdate?.(event);

    expect(onClose).not.toHaveBeenCalled();

    const alert = await screen.findByRole('alert');
    expect(alert).toHaveTextContent('An unexpected error occurred.');
    expect(alert.closest('form')).toBeNull();
  });

  it('shows each validation error below its field', async () => {
    validation.errors = {
      selectedProductId: ['Select a product'],
      quantity: ['Quantity is wrong'],
      priceAmount: ['Price is required'],
      purchaseDate: ['Date is wrong']
    };
    render(AddTracksPurchaseDrawer, { open: true, inventoryId: 'main' });

    await screen.findByText('Price is required');
    for (const [id, message] of [
      ['track-purchase-product', 'Select a product'],
      ['track-purchase-quantity', 'Quantity is wrong'],
      ['track-purchase-price', 'Price is required'],
      ['track-purchase-date', 'Date is wrong']
    ]) {
      const field = document.getElementById(id);
      expect(field).toBeInvalid();
      expect(field).toHaveAccessibleDescription(message);
    }
    expect(screen.queryByRole('alert')).not.toBeInTheDocument();
  });
});
