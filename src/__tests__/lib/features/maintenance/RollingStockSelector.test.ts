import { fireEvent, render, screen } from '@testing-library/svelte';
import { expect, it, vi } from 'vitest';
const { invoke } = vi.hoisted(() => ({ invoke: vi.fn() }));
vi.mock('@tauri-apps/api/core', () => ({ invoke }));
import RollingStockSelector from '#lib/features/maintenance/components/RollingStockSelector.svelte';
it('offers only vehicles that are still owned', async () => {
  const rs = (id: string) => ({ id, railwayCompanyName: 'FS', series: id, roadNumber: null });
  const railwayModel = { manufacturer: 'ACME', productCode: '60100' };
  invoke.mockResolvedValue({
    items: [
      {
        id: '1',
        railwayModel,
        removedDate: null,
        purchaseInfo: null,
        rollingStocks: [rs('OWNED')]
      },
      {
        id: '2',
        railwayModel,
        removedDate: '2026-01-01',
        purchaseInfo: null,
        rollingStocks: [rs('DELETED')]
      },
      {
        id: '3',
        railwayModel,
        removedDate: '2026-01-01',
        purchaseInfo: { kind: 'sold', data: {} },
        rollingStocks: [rs('SOLD')]
      }
    ]
  });
  render(RollingStockSelector, { selectedId: null });
  await fireEvent.click(await screen.findByRole('button', { name: 'Select Rolling Stock' }));
  expect(await screen.findByText(/OWNED/)).toBeInTheDocument();
  expect(screen.queryByText(/DELETED/)).toBeNull();
  expect(screen.queryByText(/SOLD/)).toBeNull();
});
