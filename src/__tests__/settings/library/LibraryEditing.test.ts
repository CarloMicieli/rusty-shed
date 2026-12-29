import { cleanup, render, screen, waitFor, within } from '@testing-library/svelte';
import userEvent from '@testing-library/user-event';
import { beforeEach, describe, expect, it, vi } from 'vitest';

const commands = vi.hoisted(() => ({
  getManufacturers: vi.fn(),
  getRailwayCompanies: () => Promise.resolve([]),
  getSellers: vi.fn(),
  createManufacturer: vi.fn(),
  updateManufacturer: vi.fn(),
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
    const name = form.getByLabelText('Name');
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

    await user.clear(form.getByLabelText('Name'));
    await user.type(form.getByLabelText('Name'), 'roco');

    expect(form.getByText('A manufacturer with this name already exists.')).toBeInTheDocument();
    expect(update).toBeDisabled();
  });

  it('keeps the form and the list as they were when the change is refused', async () => {
    commands.updateManufacturer.mockRejectedValue({
      Conflict: { message: 'name already used', error_id: 'e1' }
    });
    const user = await renderLibrary();
    const form = await openEditor(user, 'ACME');
    await user.type(form.getByLabelText('Name'), ' 2');
    await user.click(form.getByRole('button', { name: 'Update' }));

    expect(
      await form.findByText(
        'A manufacturer with a very similar name already exists. Choose a different name.'
      )
    ).toBeInTheDocument();
    expect(form.getByLabelText('Name')).toHaveValue('ACME 2');
    expect(toaster.success).not.toHaveBeenCalled();
    expect(screen.getAllByText('ACME').length).toBeGreaterThan(0);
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
