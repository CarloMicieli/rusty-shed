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
