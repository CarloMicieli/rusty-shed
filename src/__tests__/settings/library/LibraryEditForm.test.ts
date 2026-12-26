import { fireEvent, render, screen, waitFor } from '@testing-library/svelte';
import { beforeEach, describe, expect, it, vi } from 'vitest';

const { mockCommands } = vi.hoisted(() => ({
  mockCommands: {
    getManufacturers: vi.fn(),
    getSellers: vi.fn(),
    updateManufacturer: vi.fn(),
    updateSeller: vi.fn()
  }
}));

vi.mock('#lib/bindings.ts', () => ({ commands: mockCommands }));

vi.mock('#lib/toaster.ts', () => ({
  toaster: { success: vi.fn(), signal: vi.fn() }
}));

import LibrarySection from '#lib/features/settings/components/library/LibrarySection.svelte';
import { settingsState } from '#lib/features/settings/SettingsState.svelte.ts';

const website = 'https://www.example.com/';

const manufacturer = {
  id: 'trn:manufacturer:acme',
  name: 'ACME',
  registeredCompanyName: null,
  countryCode: 'IT',
  status: 'ACTIVE',
  websiteUrl: website,
  isSystemSeeded: false,
  usageCount: 0
};

const seller = {
  id: 'trn:seller:model-shop',
  name: 'Model Shop',
  sellerType: 'SHOP',
  email: null,
  phone: '12345',
  websiteUrl: website,
  address: {
    street_address: 'Hauptstrasse 1',
    extended_address: null,
    city: 'Berlin',
    region: null,
    postal_code: '10115',
    country: 'DE'
  },
  isSystemSeeded: false,
  usageCount: 0
};

describe('Library edit form', () => {
  beforeEach(() => {
    vi.clearAllMocks();
    settingsState.setLibrarySearchQuery('');
    settingsState.setLibraryRows({ manufacturers: [], sellers: [], buyers: [] });
    mockCommands.getManufacturers.mockResolvedValue([manufacturer]);
    mockCommands.getSellers.mockResolvedValue([seller]);
    mockCommands.updateManufacturer.mockResolvedValue(manufacturer);
    mockCommands.updateSeller.mockResolvedValue(seller);
  });

  it.each([
    { tab: 'manufacturers', name: 'ACME', update: mockCommands.updateManufacturer },
    { tab: 'sellers', name: 'Model Shop', update: mockCommands.updateSeller }
  ] as const)('shows, keeps and clears the stored website of $tab', async (entity) => {
    settingsState.setLibraryTab(entity.tab);
    render(LibrarySection);

    const openForm = async () => {
      const [edit] = await screen.findAllByRole('button', { name: `Edit ${entity.name}` });
      await fireEvent.click(edit);
      return screen.findByLabelText('Website');
    };

    expect(await openForm()).toHaveValue(website);
    await fireEvent.click(screen.getByRole('button', { name: 'Update' }));
    await waitFor(() => {
      expect(entity.update).toHaveBeenLastCalledWith(
        expect.objectContaining({ websiteUrl: website })
      );
    });

    const input = await openForm();
    expect(input).toHaveValue(website);
    await fireEvent.input(input, { target: { value: '' } });
    await fireEvent.click(screen.getByRole('button', { name: 'Update' }));
    await waitFor(() => {
      expect(entity.update).toHaveBeenLastCalledWith(expect.objectContaining({ websiteUrl: null }));
    });
  });
});
