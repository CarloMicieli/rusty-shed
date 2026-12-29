import { fireEvent, render, screen } from '@testing-library/svelte';
import userEvent from '@testing-library/user-event';
import { describe, expect, it, vi } from 'vitest';

const { mockCommands } = vi.hoisted(() => ({ mockCommands: { getRailwayCompanies: vi.fn() } }));
vi.mock('#lib/bindings.ts', () => ({ commands: mockCommands }));

import type { Manufacturer } from '#lib/bindings.ts';
import ManufacturerSelect from '#lib/components/drawer/ManufacturerSelect.svelte';
import CompanySelect from '#lib/features/prototypes/components/CompanySelect.svelte';

const manufacturer = (name: string, isFavourite: boolean): Manufacturer => ({
  id: name,
  name,
  registeredCompanyName: null,
  countryCode: null,
  status: 'ACTIVE',
  websiteUrl: null,
  isSystemSeeded: true,
  isFavourite,
  usageCount: 0
});

describe('Favourites among the choices', () => {
  it('come first in the field for a manufacturer', async () => {
    render(ManufacturerSelect, {
      manufacturerId: null,
      manufacturers: [manufacturer('ACME', false), manufacturer('Roco', true)]
    });

    await userEvent.click(screen.getByRole('combobox'));

    const options = await screen.findAllByRole('option');
    expect(options.map(({ textContent }) => textContent?.trim())).toEqual([
      expect.stringContaining('Roco'),
      'ACME'
    ]);
    expect(screen.getByText('Favourite manufacturers')).toBeInTheDocument();
  });

  it('come first in the field for a railway company', async () => {
    mockCommands.getRailwayCompanies.mockResolvedValue([
      { id: 'db', name: 'DB', countryCode: 'DE', isFavourite: false },
      { id: 'fs', name: 'FS', countryCode: 'IT', isFavourite: true }
    ]);
    render(CompanySelect, { id: 'company', value: '' });
    await vi.waitFor(() => expect(mockCommands.getRailwayCompanies).toHaveResolved());

    await fireEvent.click(screen.getByRole('button'));

    const favourite = await screen.findByRole('button', { name: /FS \(favourite\)/ });
    const other = screen.getByRole('button', { name: /DB/ });
    expect(favourite.compareDocumentPosition(other)).toBe(Node.DOCUMENT_POSITION_FOLLOWING);
    expect(screen.getByText('Favourite railway companies')).toBeInTheDocument();
  });
});
