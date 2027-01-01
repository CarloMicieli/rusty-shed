import { fireEvent, render, screen, waitFor, within } from '@testing-library/svelte';
import { beforeEach, describe, expect, it, vi } from 'vitest';

const { mockCommands, mockSignal } = vi.hoisted(() => ({
  mockCommands: {
    deleteManufacturer: vi.fn(),
    getManufacturers: vi.fn(),
    getRailwayCompanies: () => Promise.resolve([]),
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

import LibraryHarness from './LibraryHarness.svelte';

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
    mockCommands.getManufacturers.mockResolvedValue([manufacturer]);
    mockCommands.getSellers.mockResolvedValue([seller]);
    mockCommands.createSeller.mockRejectedValue(failure);
    mockCommands.updateManufacturer.mockRejectedValue(failure);
    mockCommands.updateSeller.mockRejectedValue(failure);
  });

  async function saveAs(name: string, button: string): Promise<void> {
    await fireEvent.input(await screen.findByLabelText('Name *'), { target: { value: name } });
    await fireEvent.click(screen.getByRole('button', { name: button }));
  }

  /** The form stays open and says it: a message elsewhere would repeat it */
  async function expectFailureInForm(name: string): Promise<void> {
    const form = within(screen.getByRole('dialog'));
    expect(await form.findByRole('alert')).toHaveTextContent(/save/i);
    expect(form.getByLabelText('Name *')).toHaveValue(name);
    expect(mockSignal).not.toHaveBeenCalled();
  }

  it.each([
    { tab: 'manufacturers', name: 'ACME' },
    { tab: 'sellers', name: 'Model Shop' }
  ] as const)('says that $name could not be updated', async ({ tab, name }) => {
    render(LibraryHarness, { tab: tab });
    const [edit] = await screen.findAllByRole('button', { name: `Edit ${name}` });
    await fireEvent.click(edit);

    await saveAs('Renamed', 'Update');
    await expectFailureInForm('Renamed');
  });

  it('says in words that the library could not be loaded', async () => {
    mockCommands.getSellers.mockRejectedValue(failure);
    render(LibraryHarness);

    expect(await screen.findByRole('alert')).toHaveTextContent(
      "The database can't be read or changed."
    );
    expect(screen.getAllByText('ACME').length).toBeGreaterThan(0);
  });

  it('does not say that the library is empty when it could not be loaded', async () => {
    mockCommands.getManufacturers.mockRejectedValueOnce(failure);
    render(LibraryHarness);

    const alert = within(await screen.findByRole('alert'));
    expect(screen.queryByText('No matching entities')).not.toBeInTheDocument();
    expect(screen.getByRole('tab', { name: 'Sellers' })).toBeInTheDocument();

    await fireEvent.click(alert.getByRole('button'));
    expect((await screen.findAllByText('ACME')).length).toBeGreaterThan(0);
    expect(screen.queryByRole('alert')).not.toBeInTheDocument();
  });

  it.each([
    [
      { BusinessRule: { reason: { code: 'IN_USE' }, message: 'Reworded', error_id: 'e-1' } },
      'This entity is in use and cannot be deleted.'
    ],
    [
      { BusinessRule: { reason: { code: 'PROTECTED' }, message: 'Reworded', error_id: 'e-1' } },
      'This entity is protected and cannot be deleted.'
    ],
    [failure, "Could not delete entity: The database can't be read or changed."]
  ])('tells why a manufacturer could not be deleted: %o', async (error, message) => {
    mockCommands.deleteManufacturer.mockRejectedValue(error);
    render(LibraryHarness);
    const [remove] = await screen.findAllByRole('button', { name: 'Delete ACME' });
    await fireEvent.click(remove);
    const dialog = await screen.findByRole('alertdialog');
    await fireEvent.click(within(dialog).getByRole('button', { name: 'Delete' }));

    await waitFor(() => expect(mockSignal).toHaveBeenCalledOnce());
    expect(mockSignal.mock.calls[0][1].description).toBe(message);
  });

  it('says that a new seller could not be created', async () => {
    render(LibraryHarness, { tab: 'sellers' });
    await fireEvent.click(await screen.findByRole('button', { name: 'Add new' }));

    await saveAs('New Shop', 'Save');
    await expectFailureInForm('New Shop');
  });
});
