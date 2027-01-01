import { expect, it, vi } from 'vitest';
import { fireEvent, render, screen } from '@testing-library/svelte';
import * as m from '#lib/paraglide/messages.js';

const service = vi.hoisted(() => ({ addPurchase: vi.fn(), updatePurchase: vi.fn() }));

vi.mock('$app/forms', () => import('../../../mocks/submittable-forms'));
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
import { makeTrackPurchase } from './fixtures';

// Uses the real superforms, which empties a form once it is submitted successfully
it('keeps the values when the purchase cannot be saved', async () => {
  vi.spyOn(console, 'error').mockImplementation(() => {});
  service.updatePurchase.mockResolvedValue({
    ok: false,
    error: { kind: 'unknown', message: 'refused', retryable: false }
  });
  render(AddTracksPurchaseDrawer, {
    open: true,
    inventoryId: 'main',
    purchase: makeTrackPurchase('42410', '2026-01-31', 1001)
  });
  const quantity = await screen.findByLabelText(`${m.track_purchase_field_quantity()} *`);
  await fireEvent.input(quantity, { target: { value: '7' } });
  // The validation of the edited field ends, as it does before anyone reaches the button
  await vi.advanceTimersByTimeAsync(500);

  await fireEvent.click(screen.getByRole('button', { name: m.common_save() }));

  expect(await screen.findByText(/: An unexpected error occurred\.$/)).toBeInTheDocument();
  await vi.advanceTimersByTimeAsync(50);
  expect(quantity).toHaveValue(7);
});
