import { beforeEach, expect, it, vi } from 'vitest';
import { fireEvent, render, screen } from '@testing-library/svelte';
import * as m from '#lib/paraglide/messages.js';

const commands = vi.hoisted(() => ({
  getRailwayTrackProducts: vi.fn(),
  getSellers: vi.fn(),
  getManufacturers: vi.fn()
}));

vi.mock('$app/forms', () => import('../../../mocks/submittable-forms'));
vi.mock('#lib/bindings.ts', () => ({ commands }));
vi.mock('#lib/features/track-inventory/TrackInventoryState.svelte.ts', () => ({
  getTrackInventoryContext: () => ({})
}));

import AddTracksPurchaseDrawer from '#lib/features/track-inventory/components/AddTracksPurchaseDrawer.svelte';

beforeEach(() => {
  vi.clearAllMocks();
  vi.spyOn(console, 'error').mockImplementation(() => {});
  commands.getRailwayTrackProducts.mockResolvedValue([]);
  commands.getManufacturers.mockResolvedValue([]);
  commands.getSellers.mockResolvedValue([]);
});

it('tells that the form could not be loaded, and loads it again only when asked', async () => {
  // Ends by itself, so that a load that repeats for ever fails the test instead of hanging it
  for (let i = 0; i < 5; i++) commands.getSellers.mockRejectedValueOnce(new Error('locked'));
  render(AddTracksPurchaseDrawer, { open: true, inventoryId: 'main' });

  expect(await screen.findByText(m.scenery_error_load_form())).toBeInTheDocument();
  await vi.advanceTimersByTimeAsync(50);
  expect(commands.getSellers).toHaveBeenCalledOnce();
  expect(screen.getByRole('button', { name: m.track_purchase_submit() })).toBeDisabled();

  commands.getSellers.mockReset().mockResolvedValue([]);
  await fireEvent.click(screen.getByRole('button', { name: m.maintenance_error_retry() }));

  expect(
    await screen.findByLabelText(`${m.track_purchase_field_quantity()} *`)
  ).toBeInTheDocument();
  expect(screen.queryByText(m.scenery_error_load_form())).not.toBeInTheDocument();
  expect(screen.getByRole('button', { name: m.track_purchase_submit() })).toBeEnabled();
});
