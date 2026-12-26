import { beforeEach, describe, expect, it, vi } from 'vitest';
import { fireEvent, render, screen, waitFor } from '@testing-library/svelte';

const commands = vi.hoisted(() => ({
  getMaintenanceCards: vi.fn(),
  getSpareProducts: vi.fn(),
  logMaintenance: vi.fn()
}));
const toaster = vi.hoisted(() => ({ success: vi.fn(), error: vi.fn() }));

vi.mock('#lib/bindings.ts', () => ({ commands }));
vi.mock('#lib/toaster.ts', () => ({ toaster }));
vi.mock('#lib/shared/services/TauriAdapter.ts', async (importOriginal) => ({
  ...(await importOriginal<typeof import('#lib/shared/services/TauriAdapter.ts')>()),
  safeInvoke: vi.fn().mockResolvedValue({
    ok: true,
    data: { items: [{ rollingStocks: [{ id: 'owned-1', series: 'E.444' }] }] }
  })
}));

import { safeInvoke } from '#lib/shared/services/TauriAdapter.ts';
import LogMaintenanceDrawer from '#lib/features/maintenance/components/LogMaintenanceDrawer.svelte';
import { makeSpareProduct, stockError } from '../spare-parts/fixtures';

const close = makeSpareProduct('close', { name: 'Close couplers', stock: 3 });

async function openDrawer(type = 'COUPLER_CHANGE') {
  const onClose = vi.fn();
  const onSuccess = vi.fn();
  render(LogMaintenanceDrawer, {
    props: { open: true, initialLocoId: 'owned-1', onClose, onSuccess }
  });
  await fireEvent.change(await screen.findByLabelText('Maintenance Type *'), {
    target: { value: type }
  });
  return { onClose, onSuccess };
}

async function useCouplers(pieces: string) {
  await fireEvent.click(await screen.findByLabelText('Spare part used'));
  await fireEvent.click(await screen.findByRole('button', { name: /^Close couplers/ }));
  await fireEvent.input(await screen.findByLabelText(/Pieces used/), {
    target: { value: pieces }
  });
}

const logButton = () => screen.getByRole('button', { name: 'Log Event' });

describe('LogMaintenanceDrawer', () => {
  beforeEach(() => {
    vi.clearAllMocks();
    commands.getMaintenanceCards.mockResolvedValue([]);
    commands.getSpareProducts.mockResolvedValue([close]);
    commands.logMaintenance.mockResolvedValue('card-1');
  });

  describe('when no model has a vehicle', () => {
    const openWithout = (initialLocoId: string | null) => {
      vi.mocked(safeInvoke).mockResolvedValueOnce({ ok: true, data: { items: [] } });
      render(LogMaintenanceDrawer, { props: { open: true, initialLocoId, onClose: vi.fn() } });
    };

    it('leads to the collection', async () => {
      openWithout(null);
      expect(await screen.findByText('Your collection has no vehicles yet')).toBeInTheDocument();
      expect(screen.getByRole('link', { name: 'Go to the collection' })).toHaveAttribute(
        'href',
        '/collection'
      );
      expect(document.querySelector('#loco-select')).not.toBeInTheDocument();
      expect(screen.queryByRole('button', { name: 'Log Event' })).not.toBeInTheDocument();
    });

    it('still logs a service for the vehicle of a card', async () => {
      openWithout('owned-1');
      await waitFor(() => expect(document.querySelector('#loco-select')).toBeInTheDocument());
      expect(screen.queryByText('Your collection has no vehicles yet')).not.toBeInTheDocument();
      expect(logButton()).toBeEnabled();
    });
  });

  it('does not say that there are no vehicles when they cannot be loaded', async () => {
    vi.spyOn(console, 'error').mockImplementation(() => {});
    vi.mocked(safeInvoke).mockRejectedValueOnce(new Error('database is locked'));
    render(LogMaintenanceDrawer, { props: { open: true, onClose: vi.fn() } });
    await waitFor(() => expect(document.querySelector('#loco-select')).toBeInTheDocument());
    expect(screen.queryByText('Your collection has no vehicles yet')).not.toBeInTheDocument();
  });

  it('logs the couplers used, for a vehicle without a card too', async () => {
    const { onClose, onSuccess } = await openDrawer();
    await useCouplers('2');
    expect(screen.getByText('Left in stock after this service: 1')).toBeInTheDocument();
    await fireEvent.click(logButton());

    await waitFor(() =>
      expect(commands.logMaintenance).toHaveBeenCalledExactlyOnceWith({
        ownedRollingStockId: 'owned-1',
        datePerformed: expect.stringMatching(/^\d{4}-\d{2}-\d{2}$/),
        maintenanceType: 'COUPLER_CHANGE',
        notes: null,
        nextMaintenanceDate: null,
        sparePart: { spareProductId: 'close', quantity: 2 }
      })
    );
    await waitFor(() => expect(onClose).toHaveBeenCalledOnce());
    expect(onSuccess).toHaveBeenCalledOnce();
  });

  it('says how many pieces are missing and does not log the service', async () => {
    await openDrawer();
    await useCouplers('5');
    expect(screen.getByText('Not enough in stock: 3 available, 2 more needed')).toBeInTheDocument();
    expect(logButton()).toBeDisabled();

    // Enter submits the form without the button
    await fireEvent.submit(document.querySelector('form')!);
    await new Promise((resolve) => setTimeout(resolve, 50));
    expect(commands.logMaintenance).not.toHaveBeenCalled();
  });

  it('asks how many pieces were used', async () => {
    await openDrawer();
    await useCouplers('');
    await fireEvent.click(logButton());
    expect(await screen.findByText('Use a whole number from 1 to 1,000,000')).toBeInTheDocument();
    expect(commands.logMaintenance).not.toHaveBeenCalled();
  });

  it('does not need a spare part', async () => {
    await openDrawer();
    await screen.findByLabelText('Spare part used');
    await fireEvent.click(logButton());
    await waitFor(() =>
      expect(commands.logMaintenance).toHaveBeenCalledExactlyOnceWith(
        expect.objectContaining({ sparePart: null })
      )
    );
  });

  it('asks for the type of the service', async () => {
    await openDrawer('');
    await fireEvent.click(logButton());
    expect(await screen.findByText('Select a maintenance type')).toBeInTheDocument();
    const type = screen.getByLabelText('Maintenance Type *');
    expect(type).toBeInvalid();
    await waitFor(() => expect(type).toHaveFocus());
    expect(commands.logMaintenance).not.toHaveBeenCalled();
  });

  it('offers no spare part for the other services', async () => {
    await openDrawer('LUBRICATION');
    await waitFor(() => expect(commands.getSpareProducts).toHaveBeenCalled());
    expect(screen.queryByLabelText('Spare part used')).not.toBeInTheDocument();
  });

  it('keeps the form open when the stock changed in the meantime', async () => {
    commands.logMaintenance.mockRejectedValue(stockError('error_insufficient_stock', 1, 1));
    const { onClose } = await openDrawer();
    await useCouplers('2');
    await fireEvent.click(logButton());
    expect(
      await screen.findByText('Not enough in stock: 1 available, 1 more needed')
    ).toBeInTheDocument();
    expect(onClose).not.toHaveBeenCalled();
  });
});
