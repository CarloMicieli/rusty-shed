import { getLocalTimeZone, today } from '@internationalized/date';
import { render, screen, waitFor, within } from '@testing-library/svelte';
import userEvent from '@testing-library/user-event';
import { beforeEach, describe, expect, it, vi } from 'vitest';

const commands = vi.hoisted(() => ({
  trackWishlistPrice: vi.fn(),
  createSeller: vi.fn(),
  getWishlists: vi.fn().mockResolvedValue([])
}));
vi.mock('#lib/bindings.ts', () => ({ commands }));
vi.mock('#lib/features/wishlists/WishlistState.svelte.ts', async (importOriginal) =>
  (await import('../mocks/wishlist-context')).withWishlistContext(importOriginal)
);

import TrackPriceDrawer from '#lib/features/wishlists/components/TrackPriceDrawer.svelte';
import * as m from '#lib/paraglide/messages.js';

function renderDrawer() {
  const onSaved = vi.fn();
  const onSellerCreated = vi.fn();
  render(TrackPriceDrawer, {
    open: true,
    wishlistId: 'wl-1',
    itemId: 'item-1',
    modelName: 'E.444',
    sellers: [],
    currency: 'EUR',
    onSaved,
    onSellerCreated
  });
  return { onSaved, onSellerCreated };
}

const save = () => userEvent.click(screen.getByRole('button', { name: m.common_save() }));

async function createSeller() {
  await userEvent.click(screen.getByRole('button', { name: m.quick_add_drawer_title_seller() }));
  // Only the name is needed
  const panel = within(
    screen.getByRole('dialog', { name: m.quick_add_drawer_title_seller(), hidden: true })
  );
  await userEvent.type(panel.getByLabelText(`${m.quick_add_field_name()} *`), 'New Shop');
  await userEvent.click(panel.getByRole('button', { name: m.common_save(), hidden: true }));
}

describe('TrackPriceDrawer', () => {
  beforeEach(() => {
    vi.clearAllMocks();
    commands.createSeller.mockResolvedValue({ id: 'trn:seller:new-shop', name: 'New Shop' });
    commands.trackWishlistPrice.mockResolvedValue({});
  });

  it('asks for the seller and the price', async () => {
    renderDrawer();
    await save();
    expect(await screen.findByText(m.wishlist_price_validation_seller())).toBeInTheDocument();
    expect(screen.getByText(m.track_purchase_validation_price())).toBeInTheDocument();
    await waitFor(() => expect(document.getElementById('track-price-seller')).toHaveFocus());
    expect(commands.trackWishlistPrice).not.toHaveBeenCalled();
  });

  it('saves a price of today for a seller created in the form', async () => {
    const { onSaved, onSellerCreated } = renderDrawer();
    await createSeller();
    await waitFor(() => expect(onSellerCreated).toHaveBeenCalledOnce());
    const price = document.querySelector<HTMLInputElement>('#track-price-amount');
    if (!price) throw new Error('No price field');
    await userEvent.type(price, '235');
    await save();

    await waitFor(() => expect(onSaved).toHaveBeenCalledOnce());
    expect(commands.trackWishlistPrice).toHaveBeenCalledExactlyOnceWith({
      wishlistId: 'wl-1',
      itemId: 'item-1',
      sellerId: 'trn:seller:new-shop',
      priceAmount: 23500,
      priceCurrency: 'EUR',
      observedOn: today(getLocalTimeZone()).toString()
    });
  });

  it('stays open with an error when the price is not saved', async () => {
    vi.spyOn(console, 'error').mockImplementation(() => {});
    commands.trackWishlistPrice.mockRejectedValue(new Error('no'));
    const { onSaved } = renderDrawer();
    await createSeller();
    const price = document.querySelector<HTMLInputElement>('#track-price-amount');
    if (!price) throw new Error('No price field');
    await userEvent.type(price, '235');
    await save();

    expect(await screen.findByText(new RegExp(m.wishlist_price_error_save()))).toBeInTheDocument();
    expect(onSaved).not.toHaveBeenCalled();
  });
});
