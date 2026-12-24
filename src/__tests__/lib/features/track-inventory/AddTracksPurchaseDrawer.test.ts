import { beforeEach, describe, expect, it, vi } from 'vitest';
import { render, waitFor } from '@testing-library/svelte';

// The test setup stubs form submission, so the drawer's save handler is captured
// and called with the form values instead
const captured = vi.hoisted(() => ({
  onUpdate: undefined as undefined | ((event: { form: { valid: boolean } }) => Promise<void>)
}));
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
        errors: writable({}),
        tainted: writable(undefined),
        enhance: () => ({}),
        reset: ({ data }: { data: Record<string, unknown> }) => form.set(data),
        isTainted: () => false
      };
    }
  };
});
vi.mock('sveltekit-superforms/adapters', () => ({ zod4: () => undefined }));
vi.mock('$lib/bindings', () => ({
  commands: {
    getRailwayTrackProducts: vi.fn().mockResolvedValue([]),
    getSellers: vi.fn().mockResolvedValue([]),
    getManufacturers: vi.fn().mockResolvedValue([])
  }
}));
vi.mock('$lib/features/track-inventory/services/TrackInventoryService.svelte', () => ({
  getTrackInventoryContext: () => service
}));

import AddTracksPurchaseDrawer from '$lib/features/track-inventory/components/AddTracksPurchaseDrawer.svelte';
import { makeTrackPurchase } from './fixtures';

describe('AddTracksPurchaseDrawer', () => {
  beforeEach(() => {
    vi.clearAllMocks();
  });

  it('updates the edited purchase with its total price unchanged', async () => {
    const onPurchaseSaved = vi.fn();
    render(AddTracksPurchaseDrawer, {
      open: true,
      inventoryId: 'main',
      purchase: makeTrackPurchase('42410', '2026-01-31', 1001),
      onPurchaseSaved
    });

    await captured.onUpdate?.({ form: { valid: true } });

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
    await waitFor(() => expect(onPurchaseSaved).toHaveBeenCalled());
  });

  it('adds nothing and updates nothing while the form is invalid', async () => {
    render(AddTracksPurchaseDrawer, { open: true, inventoryId: 'main' });

    await captured.onUpdate?.({ form: { valid: false } });

    expect(service.addPurchase).not.toHaveBeenCalled();
    expect(service.updatePurchase).not.toHaveBeenCalled();
  });
});
