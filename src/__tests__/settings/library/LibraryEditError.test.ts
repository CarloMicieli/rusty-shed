import { fireEvent, render, screen, waitFor, within } from '@testing-library/svelte';
import { beforeEach, describe, expect, it, vi } from 'vitest';

const { mockCommands, mockSignal } = vi.hoisted(() => ({
  mockCommands: {
    deleteManufacturer: vi.fn(),
    getManufacturers: vi.fn(),
    getSellers: vi.fn(),
    createSeller: vi.fn(),
    updateManufacturer: vi.fn(),
    updateSeller: vi.fn()
  },
  mockSignal: vi.fn()
}));

vi.mock('#lib/bindings.ts', () => ({ commands: mockCommands }));

vi.mock('#lib/toaster.ts', () => ({
  toaster: { success: vi.fn(), signal: mockSignal }
}));

import LibrarySection from '#lib/features/settings/components/library/LibrarySection.svelte';
import { libraryState } from '#lib/features/settings/LibraryState.svelte.ts';

const failure = { DatabaseError: { message: 'locked', error_id: 'd-1' } };

const manufacturer = {
  id: 'trn:manufacturer:acme',
  name: 'ACME',
  registeredCompanyName: null,
  countryCode: 'IT',
  status: 'ACTIVE',
  websiteUrl: null,
  isSystemSeeded: false,
  usageCount: 0
};

const seller = {
  id: 'trn:seller:model-shop',
  name: 'Model Shop',
  sellerType: 'SHOP',
  email: null,
  phone: null,
  websiteUrl: null,
  address: null,
  isSystemSeeded: false,
  usageCount: 0
};

describe('Library save errors', () => {
  beforeEach(() => {
    vi.clearAllMocks();
    libraryState.setLibrarySearchQuery('');
    libraryState.setLibraryRows({ manufacturers: [], sellers: [], buyers: [] });
    mockCommands.getManufacturers.mockResolvedValue([manufacturer]);
    mockCommands.getSellers.mockResolvedValue([seller]);
    mockCommands.createSeller.mockRejectedValue(failure);
    mockCommands.updateManufacturer.mockRejectedValue(failure);
    mockCommands.updateSeller.mockRejectedValue(failure);
  });

  async function saveAs(name: string, button: string): Promise<string> {
    await fireEvent.input(await screen.findByLabelText('Name'), { target: { value: name } });
    await fireEvent.click(screen.getByRole('button', { name: button }));
    await waitFor(() => expect(mockSignal).toHaveBeenCalledOnce());
    return mockSignal.mock.calls[0][1].description;
  }

  it.each([
    { tab: 'manufacturers', name: 'ACME' },
    { tab: 'sellers', name: 'Model Shop' }
  ] as const)('says that $name could not be updated', async ({ tab, name }) => {
    libraryState.setLibraryTab(tab);
    render(LibrarySection);
    const [edit] = await screen.findAllByRole('button', { name: `Edit ${name}` });
    await fireEvent.click(edit);

    expect(await saveAs('Renamed', 'Update')).toContain('Could not update entity');
  });

  it('says in words that the library could not be loaded', async () => {
    libraryState.setLibraryTab('manufacturers');
    mockCommands.getSellers.mockRejectedValue(failure);
    render(LibrarySection);

    expect(await screen.findByRole('alert')).toHaveTextContent('Database error occurred');
    expect(screen.getAllByText('ACME').length).toBeGreaterThan(0);
  });

  it.each([
    [
      { BusinessRule: { message: 'Entity is still in use (2)', error_id: 'e-1' } },
      'This entity is in use and cannot be deleted.'
    ],
    [failure, 'Could not delete entity: Database error occurred']
  ])('tells why a manufacturer could not be deleted: %o', async (error, message) => {
    libraryState.setLibraryTab('manufacturers');
    mockCommands.deleteManufacturer.mockRejectedValue(error);
    render(LibrarySection);
    const [remove] = await screen.findAllByRole('button', { name: 'Delete ACME' });
    await fireEvent.click(remove);
    const dialog = await screen.findByRole('alertdialog');
    await fireEvent.click(within(dialog).getByRole('button', { name: 'Delete' }));

    await waitFor(() => expect(mockSignal).toHaveBeenCalledOnce());
    expect(mockSignal.mock.calls[0][1].description).toBe(message);
  });

  it('says that a new seller could not be created', async () => {
    libraryState.setLibraryTab('sellers');
    render(LibrarySection);
    await fireEvent.click(await screen.findByRole('button', { name: 'Add New' }));

    expect(await saveAs('New Shop', 'Save')).toContain('Could not create entity');
  });
});
