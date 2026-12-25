import { render, screen, waitFor } from '@testing-library/svelte';
import userEvent from '@testing-library/user-event';
import { beforeEach, describe, expect, it, vi } from 'vitest';
import * as m from '$lib/paraglide/messages.js';

// Unlike AddWishlistItemDrawer.test.ts, this file validates with the real Superforms and schema
const mockWishlistService = vi.hoisted(() => ({
  wishlists: [{ id: 'default-wishlist', name: 'Default', isDefault: true }],
  defaultWishlist: { id: 'default-wishlist', name: 'Default', isDefault: true },
  createWishlist: vi.fn(),
  addRailwayModelToWishlist: vi.fn()
}));

vi.mock('$lib/bindings', async (importOriginal) => ({
  ...(await importOriginal<Record<string, unknown>>()),
  commands: { getManufacturers: vi.fn().mockResolvedValue({ status: 'ok', data: [] }) }
}));

vi.mock('$lib/features/wishlists/WishlistState.svelte', () => ({
  getWishlistContext: () => mockWishlistService
}));

vi.mock('$lib/features/settings/SettingsState.svelte', () => ({
  settingsState: { settings: { currency: 'EUR', favouriteScale: 'H0', powerMethod: 'DC' } }
}));

vi.mock('$lib/components/drawer/EpochPicker.svelte', async () => ({
  default: (await import('./EpochPickerStub.svelte')).default
}));

import AddWishlistItemDrawer from '$lib/features/wishlists/AddWishlistItemDrawer.svelte';

describe('AddWishlistItemDrawer validation', () => {
  beforeEach(() => vi.clearAllMocks());

  it('shows a message at each required field and saves nothing', async () => {
    const user = userEvent.setup();
    const onSaved = vi.fn();
    render(AddWishlistItemDrawer, { props: { open: true, onClose: vi.fn(), onSaved } });

    await user.click(screen.getByRole('button', { name: m.wishlist_modal_save() }));

    await waitFor(() => {
      expect(screen.getByText(m.add_model_validation_category())).toBeInTheDocument();
    });
    expect(screen.getByText(m.add_model_validation_epoch())).toBeInTheDocument();
    expect(screen.getByText(m.wishlist_modal_missing_manufacturer())).toBeInTheDocument();
    expect(screen.getByText(m.wishlist_modal_missing_product_code())).toBeInTheDocument();
    expect(screen.getByText(m.wishlist_modal_missing_description())).toBeInTheDocument();
    expect(mockWishlistService.addRailwayModelToWishlist).not.toHaveBeenCalled();
    expect(onSaved).not.toHaveBeenCalled();
  });

  it('clears the message of the epoch once one is chosen', async () => {
    const user = userEvent.setup();
    render(AddWishlistItemDrawer, {
      props: { open: true, onClose: vi.fn(), onSaved: vi.fn() }
    });
    await user.click(screen.getByRole('button', { name: m.wishlist_modal_save() }));
    await screen.findByText(m.add_model_validation_epoch());

    await user.click(screen.getByRole('button', { name: 'IV' }));

    await waitFor(() => {
      expect(screen.queryByText(m.add_model_validation_epoch())).not.toBeInTheDocument();
    });
    expect(screen.getByText(m.add_model_validation_category())).toBeInTheDocument();
  });
});
