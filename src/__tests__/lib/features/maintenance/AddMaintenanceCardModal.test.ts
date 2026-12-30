import { cleanup, render, screen, waitFor } from '@testing-library/svelte';
import userEvent from '@testing-library/user-event';
import { beforeEach, describe, expect, it, vi } from 'vitest';

const invoke = vi.hoisted(() => vi.fn());
const toaster = vi.hoisted(() => ({ success: vi.fn(), error: vi.fn() }));
const context = vi.hoisted(() => ({ state: null as unknown }));

vi.mock('@tauri-apps/api/core', () => ({ invoke }));
vi.mock('#lib/toaster.ts', () => ({ toaster }));
vi.mock('#lib/features/maintenance/MaintenanceState.svelte.ts', async (importOriginal) => ({
  ...(await importOriginal<object>()),
  getMaintenanceState: () => context.state
}));

import AddMaintenanceCardModal from '#lib/features/maintenance/components/AddMaintenanceCardModal.svelte';
import MaintenanceState from '#lib/features/maintenance/MaintenanceState.svelte.ts';

const collection = {
  items: [
    {
      id: 'item-1',
      removedDate: null,
      purchaseInfo: null,
      railwayModel: { manufacturer: 'ACME', productCode: '60100' },
      rollingStocks: [
        { id: 'owned-1', railwayCompanyName: 'FS', series: 'E.444', roadNumber: '005' },
        { id: 'owned-2', railwayCompanyName: null, series: null, roadNumber: null }
      ]
    },
    {
      id: 'item-2',
      removedDate: null,
      purchaseInfo: null,
      railwayModel: { manufacturer: 'Rivarossi', productCode: 'HR4001' },
      rollingStocks: [
        { id: 'owned-3', railwayCompanyName: 'FS', series: 'E.444', roadNumber: '005' }
      ]
    }
  ]
};

let addCard: () => unknown;

function renderModal() {
  const onClose = vi.fn();
  render(AddMaintenanceCardModal, { open: true, onClose });
  return { onClose, user: userEvent.setup() };
}

const vehicles = () => screen.findByRole('button', { name: 'Select rolling stock' });
const option = (name: string) => screen.findByRole('button', { name });
const submit = () => screen.getByRole('button', { name: 'Create card' });

describe('AddMaintenanceCardModal', () => {
  beforeEach(() => {
    cleanup();
    vi.clearAllMocks();
    vi.spyOn(console, 'error').mockImplementation(() => {});
    context.state = new MaintenanceState();
    addCard = () => 'card-1';
    invoke.mockImplementation(async (command: string) => {
      if (command === 'get_collection') return collection;
      if (command === 'add_maintenance_card') return addCard();
      if (command === 'get_maintenance_cards') return [];
      throw new Error(`Unexpected command: ${command}`);
    });
  });

  it('names each vehicle with its product, and falls back to its id', async () => {
    const { user } = renderModal();
    await user.click(await vehicles());
    expect(await option('FS - E.444 - 005 ACME 60100')).toBeInTheDocument();
    expect(await option('FS - E.444 - 005 Rivarossi HR4001')).toBeInTheDocument();
    expect(await option('owned-2 ACME 60100')).toBeInTheDocument();
  });

  it.each(['rivarossi', 'HR40', '005 riva'])('finds a vehicle by "%s"', async (text) => {
    const { user } = renderModal();
    await user.click(await vehicles());
    await user.type(await screen.findByPlaceholderText('Search…'), text);
    expect(await option('FS - E.444 - 005 Rivarossi HR4001')).toBeInTheDocument();
    expect(screen.queryByRole('button', { name: /ACME/ })).not.toBeInTheDocument();
  });

  it('creates the card of the chosen vehicle, then closes', async () => {
    const { onClose, user } = renderModal();
    expect(submit()).toBeDisabled();

    await user.click(await vehicles());
    await user.click(await option('FS - E.444 - 005 ACME 60100'));
    await user.click(submit());

    await waitFor(() => expect(onClose).toHaveBeenCalledOnce());
    const calls = invoke.mock.calls.map(([command, args]) => [command, args]);
    expect(calls).toContainEqual(['add_maintenance_card', { ownedRollingStockId: 'owned-1' }]);
    // The list behind the dialog shows the new card
    expect(calls.at(-1)?.[0]).toBe('get_maintenance_cards');
    expect(toaster.success).toHaveBeenCalledOnce();
  });

  it('stays open and explains that the vehicle already has a card', async () => {
    addCard = () => {
      throw {
        Conflict: {
          message: 'A maintenance card already exists for this rolling stock.',
          error_id: 'e1'
        }
      };
    };
    const { onClose, user } = renderModal();
    await user.click(await vehicles());
    await user.click(await option('FS - E.444 - 005 ACME 60100'));
    await user.click(submit());

    expect(
      await screen.findByText('A maintenance card already exists for this locomotive.')
    ).toBeInTheDocument();
    expect(onClose).not.toHaveBeenCalled();
    expect(toaster.success).not.toHaveBeenCalled();
    // Another vehicle can be tried right away
    expect(submit()).toBeEnabled();
  });

  it('leads to the collection when there is no vehicle to choose', async () => {
    invoke.mockResolvedValue({ items: [{ ...collection.items[0], rollingStocks: [] }] });
    renderModal();
    expect(await screen.findByText('Your collection has no vehicles yet')).toBeInTheDocument();
    expect(screen.getByRole('link', { name: 'Go to the collection' })).toHaveAttribute(
      'href',
      '/collection'
    );
    expect(screen.queryByRole('button', { name: 'Select rolling stock' })).not.toBeInTheDocument();
    expect(screen.queryByText('Please select a rolling stock')).not.toBeInTheDocument();
    expect(screen.queryByRole('button', { name: 'Create card' })).not.toBeInTheDocument();
  });

  it('says so when the vehicles cannot be loaded', async () => {
    invoke.mockRejectedValue({ DatabaseError: { message: 'database is locked', error_id: 'e1' } });
    renderModal();
    expect(await screen.findByText("The database can't be read or changed.")).toBeInTheDocument();
    expect(submit()).toBeDisabled();
  });
});
