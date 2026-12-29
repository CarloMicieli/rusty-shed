import { fireEvent, render, screen } from '@testing-library/svelte';
import { describe, expect, it, vi } from 'vitest';
import LogMaintenanceDrawer from '#lib/features/maintenance/components/LogMaintenanceDrawer.svelte';

vi.mock('#lib/bindings.ts', () => {
  const item = (series: string, removedDate: string | null, kind: string) => ({
    removedDate,
    railwayModel: { manufacturer: 'ACME', productCode: `${series}-1` },
    purchaseInfo: { kind },
    rollingStocks: [{ id: series, railwayCompanyName: 'FS', series, roadNumber: null }]
  });
  return {
    commands: {
      getCollection: vi.fn().mockResolvedValue({
        items: [
          item('OWNED', null, 'purchased'),
          item('DELETED', '2026-01-01', 'purchased'),
          item('SOLD', '2026-01-01', 'sold'),
          item('PREORDERED', null, 'preOrdered')
        ]
      }),
      getMaintenanceCards: vi.fn().mockResolvedValue([]),
      getSpareProducts: vi.fn().mockResolvedValue([])
    }
  };
});

async function offeredVehicles(initialLocoId?: string) {
  render(LogMaintenanceDrawer, { props: { open: true, initialLocoId, onClose: vi.fn() } });
  const trigger = await vi.waitFor(() => {
    const element = document.querySelector('#loco-select');
    if (!element) throw new Error('The vehicle list is still loading');
    return element;
  });
  const selected = trigger.textContent?.trim().replace(/\s+/g, ' ');
  await fireEvent.click(trigger);
  await screen.findByRole('button', { name: /^FS - OWNED/ });
  const offered = screen
    .getAllByRole('button', { name: /^FS - / })
    .filter((button) => button !== trigger)
    .map((button) => button.textContent?.trim().replace(/\s+/g, ' '));
  return { selected, offered };
}

describe('LogMaintenanceDrawer vehicles', () => {
  it('offers only the vehicles that are still owned', async () => {
    const { offered } = await offeredVehicles();

    expect(offered).toEqual(['FS - OWNED ACME OWNED-1']);
  });

  it.each(['SOLD', 'DELETED', 'PREORDERED'])(
    'still shows the %s vehicle it was opened for',
    async (series) => {
      const { selected, offered } = await offeredVehicles(series);

      expect(selected).toBe(`FS - ${series} ACME ${series}-1`);
      expect(offered).toEqual(['FS - OWNED ACME OWNED-1', `FS - ${series} ACME ${series}-1`]);
    }
  );
});
