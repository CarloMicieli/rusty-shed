import { fireEvent, render, screen } from '@testing-library/svelte';
import { describe, expect, it, vi } from 'vitest';
import LogMaintenanceDrawer from '#lib/features/maintenance/components/LogMaintenanceDrawer.svelte';

vi.mock('#lib/bindings.ts', () => ({
  commands: {
    getMaintenanceCards: vi.fn().mockResolvedValue([]),
    getSpareProducts: vi.fn().mockResolvedValue([])
  }
}));

vi.mock('#lib/shared/services/TauriAdapter.ts', () => {
  const item = (series: string, removedDate: string | null, kind: string) => ({
    removedDate,
    purchaseInfo: { kind },
    rollingStocks: [{ id: series, railwayCompanyName: 'FS', series, roadNumber: null }]
  });
  return {
    safeInvoke: vi.fn().mockResolvedValue({
      ok: true,
      data: {
        items: [
          item('OWNED', null, 'purchased'),
          item('DELETED', '2026-01-01', 'purchased'),
          item('SOLD', '2026-01-01', 'sold'),
          item('PREORDERED', null, 'preOrdered')
        ]
      }
    })
  };
});

async function offeredVehicles(initialLocoId?: string) {
  render(LogMaintenanceDrawer, { props: { open: true, initialLocoId, onClose: vi.fn() } });
  const trigger = await vi.waitFor(() => {
    const element = document.querySelector('#loco-select');
    if (!element) throw new Error('The vehicle list is still loading');
    return element;
  });
  const selected = trigger.textContent?.trim();
  await fireEvent.click(trigger);
  await screen.findByRole('button', { name: 'FS - OWNED' });
  const offered = screen
    .getAllByRole('button', { name: /^FS - / })
    .filter((button) => button !== trigger)
    .map((button) => button.textContent?.trim());
  return { selected, offered };
}

describe('LogMaintenanceDrawer vehicles', () => {
  it('offers only the vehicles that are still owned', async () => {
    const { offered } = await offeredVehicles();

    expect(offered).toEqual(['FS - OWNED']);
  });

  it.each(['SOLD', 'DELETED', 'PREORDERED'])(
    'still shows the %s vehicle it was opened for',
    async (series) => {
      const { selected, offered } = await offeredVehicles(series);

      expect(selected).toBe(`FS - ${series}`);
      expect(offered).toEqual(['FS - OWNED', `FS - ${series}`]);
    }
  );
});
