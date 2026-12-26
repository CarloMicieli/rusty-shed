import { fireEvent, render, screen } from '@testing-library/svelte';
import { beforeEach, expect, it, vi } from 'vitest';
import * as m from '#lib/paraglide/messages.js';

const commands = vi.hoisted(() => ({ getMaintenanceCards: vi.fn(), getSpareProducts: vi.fn() }));
const safeInvoke = vi.hoisted(() => vi.fn());

vi.mock('#lib/bindings.ts', () => ({ commands }));
vi.mock('#lib/shared/services/TauriAdapter.ts', () => ({ safeInvoke }));

import LogMaintenanceDrawer from '#lib/features/maintenance/components/LogMaintenanceDrawer.svelte';

const collection = {
  ok: true,
  data: {
    items: [
      {
        removedDate: null,
        purchaseInfo: { kind: 'purchased' },
        rollingStocks: [
          { id: 'loco-1', railwayCompanyName: 'FS', series: 'E.656', roadNumber: null }
        ]
      }
    ]
  }
};

beforeEach(() => {
  vi.clearAllMocks();
  vi.spyOn(console, 'error').mockImplementation(() => {});
  commands.getSpareProducts.mockResolvedValue([]);
  commands.getMaintenanceCards.mockResolvedValue([{ id: 'card-1', ownedRollingStockId: 'loco-1' }]);
  safeInvoke.mockResolvedValue(collection);
});

it.each([
  ['cards', () => commands.getMaintenanceCards.mockRejectedValueOnce(new Error('locked'))],
  [
    'vehicles',
    () => safeInvoke.mockResolvedValueOnce({ ok: false, error: { kind: 'database', message: 'x' } })
  ]
])('offers to try again when the %s cannot be loaded', async (_name, fail) => {
  fail();
  render(LogMaintenanceDrawer, {
    props: { open: true, initialLocoId: 'loco-1', onClose: vi.fn() }
  });

  expect(await screen.findByText(m.scenery_error_load_form())).toBeInTheDocument();
  // Nothing says that the vehicle has no card yet
  expect(screen.queryByText(m.log_maintenance_init_card_section())).not.toBeInTheDocument();
  expect(screen.getByRole('button', { name: m.log_maintenance_log_button() })).toBeDisabled();

  await fireEvent.click(screen.getByRole('button', { name: m.maintenance_error_retry() }));

  expect(await screen.findByText(m.log_maintenance_status_active_card())).toBeInTheDocument();
  expect(screen.queryByText(m.scenery_error_load_form())).not.toBeInTheDocument();
  expect(screen.getByRole('button', { name: m.log_maintenance_log_button() })).toBeEnabled();
});
