import { fireEvent, render, screen } from '@testing-library/svelte';
import { beforeEach, expect, it, vi } from 'vitest';
import * as m from '#lib/paraglide/messages.js';

const commands = vi.hoisted(() => ({
  getCollection: vi.fn(),
  getMaintenanceCards: vi.fn(),
  getSpareProducts: vi.fn()
}));

vi.mock('#lib/bindings.ts', () => ({ commands }));

import LogMaintenanceDrawer from '#lib/features/maintenance/components/LogMaintenanceDrawer.svelte';

const collection = {
  items: [
    {
      removedDate: null,
      purchaseInfo: { kind: 'purchased' },
      railwayModel: { manufacturer: 'ACME', productCode: '60100' },
      rollingStocks: [{ id: 'loco-1', railwayCompanyName: 'FS', series: 'E.656', roadNumber: null }]
    }
  ]
};

beforeEach(() => {
  vi.clearAllMocks();
  vi.spyOn(console, 'error').mockImplementation(() => {});
  commands.getSpareProducts.mockResolvedValue([]);
  commands.getMaintenanceCards.mockResolvedValue([{ id: 'card-1', ownedRollingStockId: 'loco-1' }]);
  commands.getCollection.mockResolvedValue(collection);
});

it('offers to try again when the vehicles cannot be loaded', async () => {
  commands.getCollection.mockRejectedValueOnce(new Error('locked'));
  render(LogMaintenanceDrawer, {
    props: { open: true, initialLocoId: 'loco-1', onClose: vi.fn() }
  });

  expect(await screen.findByText(m.scenery_error_load_form())).toBeInTheDocument();
  expect(screen.getByRole('button', { name: m.log_maintenance_log_button() })).toBeDisabled();

  await fireEvent.click(screen.getByRole('button', { name: m.maintenance_error_retry() }));

  expect(await screen.findByText(/E\.656/)).toBeInTheDocument();
  expect(screen.queryByText(m.scenery_error_load_form())).not.toBeInTheDocument();
  expect(screen.getByRole('button', { name: m.log_maintenance_log_button() })).toBeEnabled();
});

it('does not need the cards, as the service finds or creates its own', async () => {
  commands.getMaintenanceCards.mockRejectedValue(new Error('locked'));
  render(LogMaintenanceDrawer, {
    props: { open: true, initialLocoId: 'loco-1', onClose: vi.fn() }
  });

  expect(await screen.findByText(/E\.656/)).toBeInTheDocument();
  expect(screen.getByRole('button', { name: m.log_maintenance_log_button() })).toBeEnabled();
});
