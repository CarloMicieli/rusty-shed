import { render, screen } from '@testing-library/svelte';
import userEvent from '@testing-library/user-event';
import { beforeEach, describe, expect, it, vi } from 'vitest';
import * as m from '#lib/paraglide/messages.js';

const createManufacturer = vi.hoisted(() => vi.fn());
vi.mock('#lib/bindings.ts', () => ({ commands: { createManufacturer } }));

import { ManufacturerSelect } from '#lib/components/drawer/index.ts';
import { createManufacturerNamed } from '#lib/features/quick-add/index.ts';

const field = () => screen.getByLabelText(m.wishlist_modal_manufacturer());

async function type(name: string) {
  render(ManufacturerSelect, {
    manufacturers: [{ id: 'm1', name: 'Roco' }],
    manufacturerId: null,
    onCreate: createManufacturerNamed
  });
  await userEvent.click(field());
  await userEvent.type(
    screen.getByPlaceholderText(m.searchable_select_search_or_create_placeholder()),
    name
  );
}

describe('ManufacturerSelect', () => {
  beforeEach(() => {
    createManufacturer.mockReset();
  });

  it('creates the manufacturer that was typed, and chooses it', async () => {
    createManufacturer.mockResolvedValue({ id: 'm2', name: 'Small maker' });

    await type('Small maker{Enter}');

    expect(createManufacturer).toHaveBeenCalledWith({
      name: 'Small maker',
      websiteUrl: null,
      countryCode: null
    });
    expect(field()).toHaveTextContent('Small maker');
  });

  it('says why a manufacturer was not created', async () => {
    createManufacturer.mockRejectedValue({ Conflict: { error_id: 'E', message: 'similar name' } });

    await type('Small maker{Enter}');

    expect(await screen.findByRole('alert')).toHaveTextContent(
      m.quick_add_name_conflict({ entity: m.quick_add_entity_manufacturer() })
    );
  });
});
