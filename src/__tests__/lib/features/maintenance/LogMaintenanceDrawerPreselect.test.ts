import { beforeEach, describe, expect, it, vi } from 'vitest';
import { cleanup, fireEvent, render, screen, waitFor } from '@testing-library/svelte';
import { commands } from '#lib/bindings.ts';
import LogMaintenanceDrawer from '#lib/features/maintenance/components/LogMaintenanceDrawer.svelte';

vi.mock('#lib/bindings.ts', () => ({
  commands: {
    getCollection: vi.fn().mockResolvedValue({
      items: [
        {
          railwayModel: { manufacturer: 'ACME', productCode: '60100' },
          rollingStocks: [
            { id: 'owned-1', railwayCompanyName: 'FS', series: 'E.444', roadNumber: 'E.444.005' }
          ]
        }
      ]
    }),
    logMaintenance: vi.fn().mockResolvedValue('card-1'),
    getMaintenanceCards: vi.fn().mockResolvedValue([]),
    getSpareProducts: vi.fn().mockResolvedValue([])
  }
}));

const LABEL = 'FS - E.444 - E.444.005';

describe('LogMaintenanceDrawer preselection', () => {
  beforeEach(() => {
    cleanup();
  });

  it('selects the vehicle it was opened for', async () => {
    render(LogMaintenanceDrawer, {
      props: { open: true, initialLocoId: 'owned-1', onClose: vi.fn() }
    });

    expect(await screen.findByText(LABEL)).toBeInTheDocument();
  });

  it('starts with nothing selected otherwise', async () => {
    render(LogMaintenanceDrawer, { props: { open: true, onClose: vi.fn() } });

    await new Promise((resolve) => setTimeout(resolve, 50));
    expect(screen.queryByText(LABEL)).not.toBeInTheDocument();
  });

  it('logs for the vehicle and not for its card, so that there is never a second one', async () => {
    const onClose = vi.fn();
    render(LogMaintenanceDrawer, { props: { open: true, initialLocoId: 'owned-1', onClose } });
    await screen.findByText(LABEL);
    const type = screen.getByLabelText('Maintenance Type *');
    await fireEvent.pointerDown(type, { button: 0, pointerType: 'mouse' });
    await fireEvent.click(type);
    const option = await screen.findByRole('option', { name: 'Lubrication' });
    await fireEvent.pointerUp(option);
    await fireEvent.click(option);
    await fireEvent.click(screen.getByRole('button', { name: 'Log event' }));

    await waitFor(() => expect(onClose).toHaveBeenCalledOnce());
    const [args] = vi.mocked(commands.logMaintenance).mock.calls[0];
    expect(args.ownedRollingStockId).toBe('owned-1');
    expect(args).not.toHaveProperty('maintenanceCardId');
  });
});
