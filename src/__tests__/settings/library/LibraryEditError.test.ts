import { fireEvent, render, screen, waitFor } from '@testing-library/svelte';
import { beforeEach, describe, expect, it, vi } from 'vitest';

const { mockCommands, mockSignal } = vi.hoisted(() => ({
  mockCommands: {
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
import { settingsState } from '#lib/features/settings/SettingsState.svelte.ts';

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
    settingsState.setLibrarySearchQuery('');
    settingsState.setLibraryRows({ manufacturers: [], sellers: [], buyers: [] });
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
    settingsState.setLibraryTab(tab);
    render(LibrarySection);
    const [edit] = await screen.findAllByRole('button', { name: `Edit ${name}` });
    await fireEvent.click(edit);

    expect(await saveAs('Renamed', 'Update')).toContain('Could not update entity');
  });

  it('says that a new seller could not be created', async () => {
    settingsState.setLibraryTab('sellers');
    render(LibrarySection);
    await fireEvent.click(await screen.findByRole('button', { name: 'Add New' }));

    expect(await saveAs('New Shop', 'Save')).toContain('Could not create entity');
  });
});
