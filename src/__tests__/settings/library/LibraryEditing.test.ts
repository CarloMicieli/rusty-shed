import { cleanup, render, screen, waitFor, within } from '@testing-library/svelte';
import userEvent from '@testing-library/user-event';
import { beforeEach, describe, expect, it, vi } from 'vitest';

const commands = vi.hoisted(() => ({
  getManufacturers: vi.fn(),
  getRailwayCompanies: vi.fn(),
  getSellers: vi.fn(),
  createManufacturer: vi.fn(),
  updateManufacturer: vi.fn(),
  createRailwayCompany: vi.fn(),
  updateRailwayCompany: vi.fn(),
  deleteRailwayCompany: vi.fn(),
  updateSeller: vi.fn()
}));
const toaster = vi.hoisted(() => ({ success: vi.fn(), signal: vi.fn() }));
vi.mock('#lib/bindings.ts', () => ({ commands }));
vi.mock('#lib/toaster.ts', () => ({ toaster }));

import LibraryHarness from './LibraryHarness.svelte';

const maker = (id: string, name: string, countryCode: string | null = null) => ({
  id: `trn:manufacturer:${id}`,
  name,
  countryCode,
  websiteUrl: null,
  status: 'ACTIVE',
  isSystemSeeded: false,
  usageCount: 0
});

/** The section with the form it really uses; LibrarySection.test.ts replaces it with a stub */
async function renderLibrary() {
  render(LibraryHarness);
  await screen.findAllByText('ACME');
  return userEvent.setup();
}

async function openEditor(user: ReturnType<typeof userEvent.setup>, name: string) {
  await user.click(screen.getAllByRole('button', { name: `Edit ${name}` })[0]);
  return within(await screen.findByRole('dialog'));
}

describe('editing the library', () => {
  beforeEach(() => {
    cleanup();
    vi.clearAllMocks();
    commands.getManufacturers.mockResolvedValue([
      maker('acme', 'ACME', 'IT'),
      maker('roco', 'Roco')
    ]);
    commands.getSellers.mockResolvedValue([]);
    commands.getRailwayCompanies.mockResolvedValue([]);
  });

  it('does not say that the entity will be selected, as there is no form to select it in', async () => {
    const user = await renderLibrary();
    const form = await openEditor(user, 'ACME');
    expect(form.getByRole('button', { name: 'Update' })).toBeInTheDocument();
    expect(form.queryByText(/selected automatically/)).not.toBeInTheDocument();
  });

  it('starts from the stored values, and shows the saved ones in the list', async () => {
    commands.updateManufacturer.mockResolvedValue(maker('acme', 'ACME Treni', 'DE'));
    const user = await renderLibrary();
    commands.getManufacturers.mockResolvedValue([
      { ...maker('acme', 'ACME Treni', 'DE'), usageCount: 2 },
      maker('roco', 'Roco')
    ]);
    const form = await openEditor(user, 'ACME');
    const name = form.getByLabelText('Name *');
    const country = form.getByLabelText('Country');
    expect(name).toHaveValue('ACME');
    expect(country).toHaveTextContent('Italy (IT)');

    await user.clear(name);
    await user.type(name, ' ACME Treni ');
    await user.click(country);
    await user.click(await screen.findByRole('button', { name: /Germany/ }));
    await user.click(form.getByRole('button', { name: 'Update' }));

    expect((await screen.findAllByText('ACME Treni')).length).toBeGreaterThan(0);
    expect(commands.updateManufacturer).toHaveBeenCalledExactlyOnceWith(
      expect.objectContaining({
        id: 'trn:manufacturer:acme',
        name: 'ACME Treni',
        countryCode: 'DE'
      })
    );
    expect(screen.queryByText('ACME')).not.toBeInTheDocument();
    // It is still used, so it can't be deleted
    for (const button of screen.getAllByRole('button', { name: 'Delete ACME Treni' })) {
      expect(button).toBeDisabled();
    }
  });

  it('refuses the name of another record, but not its own', async () => {
    const user = await renderLibrary();
    const form = await openEditor(user, 'ACME');
    const update = form.getByRole('button', { name: 'Update' });
    expect(update).toBeEnabled();

    await user.clear(form.getByLabelText('Name *'));
    await user.type(form.getByLabelText('Name *'), 'roco');

    expect(form.getByText('A manufacturer with this name already exists.')).toBeInTheDocument();
    await user.click(update);
    expect(commands.updateManufacturer).not.toHaveBeenCalled();
  });

  it('keeps the form and the list as they were when the change is refused', async () => {
    commands.updateManufacturer.mockRejectedValue({
      Conflict: { message: 'name already used', error_id: 'e1' }
    });
    const user = await renderLibrary();
    const form = await openEditor(user, 'ACME');
    await user.type(form.getByLabelText('Name *'), ' 2');
    await user.click(form.getByRole('button', { name: 'Update' }));

    expect(
      await form.findByText(
        'A manufacturer with a very similar name already exists. Choose a different name.'
      )
    ).toBeInTheDocument();
    expect(form.getByLabelText('Name *')).toHaveValue('ACME 2');
    expect(toaster.success).not.toHaveBeenCalled();
    expect(screen.getAllByText('ACME').length).toBeGreaterThan(0);
  });

  it('adds, changes and deletes a railway company of the user', async () => {
    const company = (name: string, countryCode: string | null) => ({
      id: 'trn:railway-company:up',
      name,
      countryCode,
      isFavourite: false,
      isCustom: true,
      usageCount: 0
    });
    const user = userEvent.setup();
    render(LibraryHarness, { tab: 'railwayCompanies' });

    commands.createRailwayCompany.mockResolvedValue(company('UP', 'US'));
    commands.getRailwayCompanies.mockResolvedValue([company('UP', 'US')]);
    await user.click(screen.getByRole('button', { name: 'Add new' }));
    let form = within(await screen.findByRole('dialog', { name: 'Add railway company' }));
    expect(form.queryByLabelText('Website')).not.toBeInTheDocument();
    await user.type(form.getByLabelText('Name *'), ' UP ');
    await user.click(form.getByLabelText('Country'));
    await user.click(await screen.findByRole('button', { name: /United States \(US\)/ }));
    await user.click(form.getByRole('button', { name: 'Save' }));
    await screen.findAllByText('UP');
    expect(commands.createRailwayCompany).toHaveBeenCalledExactlyOnceWith({
      name: 'UP',
      countryCode: 'US'
    });

    commands.updateRailwayCompany.mockResolvedValue(company('Union Pacific', 'US'));
    commands.getRailwayCompanies.mockResolvedValue([company('Union Pacific', 'US')]);
    form = await openEditor(user, 'UP');
    await user.clear(form.getByLabelText('Name *'));
    await user.type(form.getByLabelText('Name *'), 'Union Pacific');
    await user.click(form.getByRole('button', { name: 'Update' }));
    await screen.findAllByText('Union Pacific');
    expect(commands.updateRailwayCompany).toHaveBeenCalledExactlyOnceWith(
      'trn:railway-company:up',
      { name: 'Union Pacific', countryCode: 'US' }
    );

    commands.deleteRailwayCompany.mockResolvedValue(null);
    commands.getRailwayCompanies.mockResolvedValue([]);
    await user.click(screen.getAllByRole('button', { name: 'Delete Union Pacific' })[0]);
    const question = within(await screen.findByRole('alertdialog'));
    await user.click(question.getByRole('button', { name: 'Delete' }));
    await waitFor(() => expect(screen.queryByText('Union Pacific')).not.toBeInTheDocument());
    expect(commands.deleteRailwayCompany).toHaveBeenCalledExactlyOnceWith('trn:railway-company:up');
  });

  it('does not send a website that is not an address', async () => {
    const user = await renderLibrary();
    const form = await openEditor(user, 'ACME');
    await user.type(form.getByLabelText('Website'), 'acme');
    await user.click(form.getByRole('button', { name: 'Update' }));

    await waitFor(() =>
      expect(form.getByLabelText('Website')).toHaveAttribute('aria-invalid', 'true')
    );
    expect(commands.updateManufacturer).not.toHaveBeenCalled();
  });
});
