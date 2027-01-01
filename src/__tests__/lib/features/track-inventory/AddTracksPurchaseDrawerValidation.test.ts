import { fireEvent, render, screen, waitFor } from '@testing-library/svelte';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import * as m from '#lib/paraglide/messages.js';
import { baseLocale, overwriteGetLocale } from '#lib/paraglide/runtime.js';

const tracks = vi.hoisted(() => ({ addPurchase: vi.fn(), updatePurchase: vi.fn() }));

vi.mock('$app/forms', () => import('../../../mocks/submittable-forms'));
vi.mock('#lib/bindings.ts', () => ({
  commands: {
    getRailwayTrackProducts: vi.fn().mockResolvedValue([]),
    getSellers: vi.fn().mockResolvedValue([]),
    getManufacturers: vi.fn().mockResolvedValue([])
  }
}));
vi.mock('#lib/features/track-inventory/TrackInventoryState.svelte.ts', () => ({
  getTrackInventoryContext: () => tracks
}));

import AddTracksPurchaseDrawer from '#lib/features/track-inventory/components/AddTracksPurchaseDrawer.svelte';
import { makeTrackPurchase } from './fixtures';

const quantity = () => screen.findByLabelText(`${m.track_purchase_field_quantity()} *`);

describe('AddTracksPurchaseDrawer validation', () => {
  beforeEach(() => {
    vi.clearAllMocks();
  });

  afterEach(() => overwriteGetLocale(() => baseLocale));

  it('leaves the messages to the app, and shows them in its language', async () => {
    overwriteGetLocale(() => 'it');
    const purchase = makeTrackPurchase('42410', '2026-01-31', 1001);
    render(AddTracksPurchaseDrawer, { open: true, inventoryId: 'main', purchase });
    const field = await quantity();
    expect(field.closest('form')).toHaveAttribute('novalidate');

    await fireEvent.input(field, { target: { value: '0' } });
    await fireEvent.click(screen.getByRole('button', { name: m.common_save() }));

    expect(
      await screen.findByText(m.track_purchase_validation_quantity({}, { locale: 'it' }))
    ).toBeInTheDocument();
    await waitFor(() => expect(field).toHaveFocus());
    expect(tracks.updatePurchase).not.toHaveBeenCalled();
  });

  it('goes to the first wrong field', async () => {
    render(AddTracksPurchaseDrawer, { open: true, inventoryId: 'main' });
    await quantity();

    await fireEvent.click(screen.getByRole('button', { name: m.track_purchase_submit() }));

    expect(await screen.findByText(m.track_purchase_validation_product())).toBeInTheDocument();
    await waitFor(() => expect(document.getElementById('track-purchase-product')).toHaveFocus());
  });
});
