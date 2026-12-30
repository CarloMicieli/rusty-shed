import { render, screen } from '@testing-library/svelte';
import userEvent from '@testing-library/user-event';
import { beforeEach, describe, expect, it, vi } from 'vitest';
import * as m from '#lib/paraglide/messages.js';

const createSeller = vi.hoisted(() => vi.fn());
vi.mock('#lib/bindings.ts', () => ({ commands: { createSeller } }));

import { SellerSelect } from '#lib/features/quick-add/index.ts';

const sellers = [{ id: 's1', name: 'Märklin Store' }];
const field = () => screen.getByLabelText(m.track_purchase_field_seller());
const addButton = (name: string) =>
  screen.queryByRole('button', { name: m.searchable_select_create({ name }) });

async function type(name: string) {
  render(SellerSelect, { id: 'seller', sellers, value: '' });
  await userEvent.click(field());
  await userEvent.type(
    screen.getByPlaceholderText(m.searchable_select_search_or_create_placeholder()),
    name
  );
}

describe('SellerSelect', () => {
  beforeEach(() => {
    createSeller.mockReset();
  });

  it('creates the seller that was typed, and chooses it', async () => {
    createSeller.mockResolvedValue({ id: 's2', name: 'eBay' });
    await type('eBay');

    await userEvent.click(addButton('eBay')!);

    expect(createSeller).toHaveBeenCalledWith(expect.objectContaining({ name: 'eBay' }));
    expect(field()).toHaveTextContent('eBay');
  });

  it('creates it with Enter when nothing matches', async () => {
    createSeller.mockResolvedValue({ id: 's2', name: 'eBay' });

    await type('eBay{Enter}');

    expect(field()).toHaveTextContent('eBay');
  });

  it('offers the seller that exists instead of another with the same name', async () => {
    await type('marklin store');
    expect(addButton('marklin store')).not.toBeInTheDocument();

    await userEvent.keyboard('{Enter}');

    expect(createSeller).not.toHaveBeenCalled();
    expect(field()).toHaveTextContent('Märklin Store');
  });

  it('says why a seller was not created, and keeps what was typed', async () => {
    createSeller.mockRejectedValue({ Conflict: { error_id: 'E', message: 'similar name' } });
    await type('eBay');

    await userEvent.click(addButton('eBay')!);

    expect(await screen.findByRole('alert')).toHaveTextContent(
      m.quick_add_name_conflict({ entity: m.quick_add_entity_seller() })
    );
    expect(addButton('eBay')).toBeInTheDocument();
  });
});
