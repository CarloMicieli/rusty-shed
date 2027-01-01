import { describe, expect, it, vi } from 'vitest';
import { render, screen } from '@testing-library/svelte';
import userEvent from '@testing-library/user-event';
import CollectionSortMenu from '#lib/features/collecting/components/CollectionSortMenu.svelte';

describe('CollectionSortMenu', () => {
  const handlers = () => ({ onSort: vi.fn(), onReverse: vi.fn() });

  it('chooses what to sort by, also what has no column', async () => {
    const user = userEvent.setup();
    const props = { sort: null, ...handlers() };
    render(CollectionSortMenu, { props });

    await user.click(screen.getByRole('combobox', { name: 'Sort by: Order of entry' }));
    expect(await screen.findAllByRole('option')).toHaveLength(9);
    await user.click(screen.getByRole('option', { name: 'Price' }));

    expect(props.onSort).toHaveBeenCalledExactlyOnceWith('price');
    expect(screen.queryByRole('button', { name: /^Reverse/ })).not.toBeInTheDocument();
  });

  it('goes back to the order of entry', async () => {
    const user = userEvent.setup();
    const props = { sort: { key: 'model', descending: false } as const, ...handlers() };
    render(CollectionSortMenu, { props });

    await user.click(screen.getByRole('combobox', { name: 'Sort by: Model' }));
    await user.click(await screen.findByRole('option', { name: 'Order of entry' }));

    expect(props.onSort).toHaveBeenCalledExactlyOnceWith(null);
  });

  it('reverses the order', async () => {
    const user = userEvent.setup();
    const props = { sort: { key: 'model', descending: true } as const, ...handlers() };
    render(CollectionSortMenu, { props });

    await user.click(screen.getByRole('button', { name: 'Reverse the descending order' }));

    expect(props.onReverse).toHaveBeenCalledOnce();
  });
});
