import { render, screen } from '@testing-library/svelte';
import userEvent from '@testing-library/user-event';
import { expect, it, vi } from 'vitest';
import * as m from '#lib/paraglide/messages.js';

const commands = vi.hoisted(() => ({
  getManufacturers: vi.fn().mockResolvedValue([]),
  getWishlists: vi.fn(),
  getWishlistById: vi.fn()
}));
vi.mock('#lib/bindings.ts', () => ({ commands }));
vi.mock('#lib/features/wishlists/WishlistState.svelte.ts', async (importOriginal) =>
  (await import('../mocks/wishlist-context')).withWishlistContext(importOriginal)
);
vi.mock('#lib/components/drawer/EpochPicker.svelte', async () => ({
  default: (await import('./EpochPickerStub.svelte')).default
}));

import AddWishlistItemDrawer from '#lib/features/wishlists/AddWishlistItemDrawer.svelte';
import { getWishlistContext } from '#lib/features/wishlists/WishlistState.svelte.ts';

/** Creating a list from the form reads the lists again, before the model is saved */
it('keeps what was typed when the wishlists are read again', async () => {
  const lists = [{ id: 'w1', name: 'Main', isDefault: true, count: 0, openCount: 0 }];
  commands.getWishlists.mockImplementation(async () => structuredClone(lists));
  commands.getWishlistById.mockResolvedValue({ ...lists[0], items: [] });
  const state = getWishlistContext();
  await state.fetchWishlists();
  render(AddWishlistItemDrawer, { open: true, onClose: vi.fn(), onSaved: vi.fn() });
  const code = screen.getByLabelText(new RegExp(m.wishlist_modal_product_code()));
  await userEvent.type(code, '60100');

  await state.fetchWishlists();
  await vi.advanceTimersByTimeAsync(0);

  expect(code).toHaveValue('60100');
});

it('closes without a question when only the open list was filled in', async () => {
  const lists = [
    { id: 'w1', name: 'Main', isDefault: true, count: 0, openCount: 0 },
    { id: 'w2', name: 'Fair', isDefault: false, count: 0, openCount: 0 }
  ];
  commands.getWishlists.mockResolvedValue(lists);
  commands.getWishlistById.mockResolvedValue({ ...lists[0], items: [] });
  await getWishlistContext().fetchWishlists();
  const onClose = vi.fn();
  render(AddWishlistItemDrawer, {
    open: true,
    preselectedWishlistId: 'w2',
    onClose,
    onSaved: vi.fn()
  });

  await userEvent.click(screen.getByRole('button', { name: m.action_close() }));

  expect(screen.queryByRole('alertdialog')).not.toBeInTheDocument();
  expect(onClose).toHaveBeenCalledOnce();
});

const picker = () => screen.getByLabelText(`${m.wishlist_picker_label()} *`);
const fair = { id: 'w2', name: 'Fair', isDefault: false, count: 0, openCount: 0 };

it('chooses the only list, also when it is read after the form was opened', async () => {
  commands.getWishlists.mockResolvedValue([]);
  const state = getWishlistContext();
  await state.fetchWishlists();
  const onClose = vi.fn();
  render(AddWishlistItemDrawer, { open: true, onClose, onSaved: vi.fn() });
  const code = screen.getByLabelText(new RegExp(m.wishlist_modal_product_code()));
  await userEvent.type(code, '60100');

  commands.getWishlists.mockResolvedValue([fair]);
  commands.getWishlistById.mockResolvedValue({ ...fair, items: [] });
  await state.fetchWishlists();
  await vi.advanceTimersByTimeAsync(0);

  expect(picker()).toHaveTextContent('Fair');
  expect(code).toHaveValue('60100');
});

it('marks the field when a list has to be chosen', async () => {
  commands.getWishlists.mockResolvedValue([fair, { ...fair, id: 'w3', name: 'Birthday' }]);
  await getWishlistContext().fetchWishlists();
  render(AddWishlistItemDrawer, { open: true, onClose: vi.fn(), onSaved: vi.fn() });

  await userEvent.click(screen.getByRole('button', { name: m.wishlist_modal_save() }));

  await vi.waitFor(() => expect(picker()).toBeInvalid());
  expect(picker()).toHaveAccessibleDescription(m.wishlist_modal_select_list_error());
  // With the other fields, which are wrong too
  expect(screen.getByText(m.wishlist_modal_missing_product_code())).toBeInTheDocument();
  await vi.waitFor(() => expect(picker()).toHaveFocus());

  await userEvent.click(picker());
  await userEvent.click(await screen.findByRole('option', { name: 'Birthday' }));
  await vi.waitFor(() => expect(picker()).not.toBeInvalid());
});
