import { render, screen, waitFor } from '@testing-library/svelte';
import userEvent from '@testing-library/user-event';
import { beforeEach, describe, expect, it, vi } from 'vitest';
import * as m from '#lib/paraglide/messages.js';

// Unlike AddWishlistItemDrawer.test.ts, this file validates with the real Superforms and schema
const mockWishlistService = vi.hoisted(() => ({
  wishlists: [{ id: 'default-wishlist', name: 'Default', isDefault: true }],
  preferredWishlist: { id: 'default-wishlist', name: 'Default', isDefault: true },
  createWishlist: vi.fn(),
  addRailwayModelToWishlist: vi.fn()
}));

const commands = vi.hoisted(() => ({
  getManufacturers: vi.fn(),
  lookupCatalogueModel: vi.fn(),
  findStoredModel: vi.fn()
}));
vi.mock('#lib/bindings.ts', async (importOriginal) => ({
  ...(await importOriginal<Record<string, unknown>>()),
  commands
}));

vi.mock('#lib/features/wishlists/WishlistState.svelte.ts', () => ({
  getWishlistContext: () => mockWishlistService
}));

vi.mock('#lib/state/settings.svelte.ts', () => ({
  settingsState: { settings: { currency: 'EUR', favouriteScale: 'H0', powerMethod: 'DC' } }
}));

vi.mock('#lib/components/drawer/EpochPicker.svelte', async () => ({
  default: (await import('./EpochPickerStub.svelte')).default
}));

import { catalogueModel, storedModel } from '../collection/catalogue-fixture';
import AddWishlistItemDrawer from '#lib/features/wishlists/AddWishlistItemDrawer.svelte';

describe('AddWishlistItemDrawer validation', () => {
  beforeEach(() => {
    vi.clearAllMocks();
    commands.getManufacturers.mockResolvedValue([]);
    commands.findStoredModel.mockResolvedValue(null);
  });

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

  it('moves the focus to the first field with an error', async () => {
    const user = userEvent.setup();
    render(AddWishlistItemDrawer, {
      props: { open: true, onClose: vi.fn(), onSaved: vi.fn() }
    });

    await user.click(screen.getByRole('button', { name: m.wishlist_modal_save() }));

    const manufacturer = screen.getByRole('button', {
      name: `${m.wishlist_modal_manufacturer()} *`
    });
    await waitFor(() => expect(manufacturer).toHaveFocus());
  });

  it('marks a price that is refused', async () => {
    const user = userEvent.setup();
    render(AddWishlistItemDrawer, {
      props: { open: true, onClose: vi.fn(), onSaved: vi.fn() }
    });
    const price = screen.getByRole('textbox', { name: m.wishlist_modal_desired_price() });
    await user.type(price, '-5');

    await user.click(screen.getByRole('button', { name: m.wishlist_modal_save() }));

    await waitFor(() => expect(price).toBeInvalid());
    expect(price).toHaveAccessibleDescription(m.wishlist_modal_invalid_price());
  });

  it('saves a model filled in from the catalogue, with its vehicles', async () => {
    commands.getManufacturers.mockResolvedValue([{ id: 'trn:manufacturer:acme', name: 'ACME' }]);
    commands.lookupCatalogueModel.mockResolvedValue(catalogueModel);
    mockWishlistService.addRailwayModelToWishlist.mockResolvedValue({
      ok: true,
      data: { modelAlreadyExisted: false, filledDetails: [] }
    });
    const user = userEvent.setup();
    const onSaved = vi.fn();
    render(AddWishlistItemDrawer, { props: { open: true, onClose: vi.fn(), onSaved } });

    await user.click(
      await screen.findByRole('button', { name: `${m.wishlist_modal_manufacturer()} *` })
    );
    await user.click(await screen.findByRole('button', { name: 'ACME' }));
    await user.type(
      screen.getByRole('textbox', { name: new RegExp(m.wishlist_modal_product_code()) }),
      '1680'
    );
    await user.click(screen.getByRole('button', { name: m.catalogue_lookup_button() }));
    expect(await screen.findByText(m.catalogue_lookup_vehicles({ count: 1 }))).toBeInTheDocument();
    await user.click(screen.getByRole('button', { name: m.wishlist_modal_save() }));

    await waitFor(() => expect(onSaved).toHaveBeenCalledOnce());
    expect(mockWishlistService.addRailwayModelToWishlist).toHaveBeenCalledWith(
      expect.objectContaining({
        railwayModel: expect.objectContaining({
          description: catalogueModel.descriptions,
          category: 'TRAIN_SETS',
          deliveryDate: '2019/05',
          rollingStocks: [
            expect.objectContaining({ rollingStockType: 'POWER_CAR', dccInterface: 'PLUX_22' })
          ]
        }) as unknown
      })
    );
  });

  it('tells that the model is owned already, and adds it as it is stored', async () => {
    commands.getManufacturers.mockResolvedValue([{ id: 'trn:manufacturer:acme', name: 'ACME' }]);
    commands.findStoredModel.mockResolvedValue(
      storedModel([{ collectionItemId: 'trn:collection-item:first', isPreorder: false }])
    );
    mockWishlistService.addRailwayModelToWishlist.mockResolvedValue({
      ok: true,
      data: { modelAlreadyExisted: true, filledDetails: [] }
    });
    const user = userEvent.setup();
    const onSaved = vi.fn();
    render(AddWishlistItemDrawer, { props: { open: true, onClose: vi.fn(), onSaved } });

    await user.click(
      await screen.findByRole('button', { name: `${m.wishlist_modal_manufacturer()} *` })
    );
    await user.click(await screen.findByRole('button', { name: 'ACME' }));
    await user.type(
      screen.getByRole('textbox', { name: new RegExp(m.wishlist_modal_product_code()) }),
      '1680'
    );
    expect(
      await screen.findByText(new RegExp(m.stored_model_owned({ count: 1 })))
    ).toBeInTheDocument();
    await user.click(screen.getByRole('button', { name: m.wishlist_modal_save() }));

    await waitFor(() => expect(onSaved).toHaveBeenCalledOnce());
    expect(mockWishlistService.addRailwayModelToWishlist).toHaveBeenCalledWith(
      expect.objectContaining({
        railwayModel: expect.objectContaining({
          description: { en: null, it: 'Set of two railcars', de: null, fr: null },
          category: 'TRAIN_SETS',
          rollingStocks: []
        }) as unknown
      })
    );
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
