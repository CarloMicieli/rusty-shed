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
      onCreate: vi.fn(),
      manufacturerId: null,
      manufacturers: [manufacturer('ACME', false), manufacturer('Roco', true)]
    });

    await userEvent.click(screen.getByRole('button'));

    const favourite = await screen.findByRole('button', { name: /Roco \(favourite\)/ });
    const other = screen.getByRole('button', { name: 'ACME' });
    expect(favourite.compareDocumentPosition(other)).toBe(Node.DOCUMENT_POSITION_FOLLOWING);
    expect(screen.getByText('Favourite manufacturers')).toBeInTheDocument();
  });

  it('leave the manufacturers easy to find by name', async () => {
    render(ManufacturerSelect, {
      onCreate: vi.fn(),
      manufacturerId: null,
      manufacturers: [manufacturer('ACME', false), manufacturer('Märklin', false)]
    });
    await userEvent.click(screen.getByRole('button', { name: 'Manufacturer' }));

    await userEvent.type(
      await screen.findByPlaceholderText('Search or type a new name…'),
      'marklin{Enter}'
    );

    expect(screen.getByRole('button', { name: 'Manufacturer' })).toHaveTextContent('Märklin');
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
