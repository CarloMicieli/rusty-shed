import { beforeEach, describe, expect, it, vi } from 'vitest';
import { cleanup, render, screen } from '@testing-library/svelte';
import LogMaintenanceDrawer from '$lib/features/maintenance/components/LogMaintenanceDrawer.svelte';

vi.mock('$lib/bindings', () => ({
  commands: { getMaintenanceDashboard: vi.fn().mockResolvedValue([]) }
}));

vi.mock('$lib/shared/services/TauriAdapter', () => ({
  safeInvoke: vi.fn().mockResolvedValue({
    ok: true,
    data: {
      items: [
        {
          rollingStocks: [
            { id: 'owned-1', railwayCompanyName: 'FS', series: 'E.444', roadNumber: 'E.444.005' }
          ]
        }
      ]
    }
  })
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
});
