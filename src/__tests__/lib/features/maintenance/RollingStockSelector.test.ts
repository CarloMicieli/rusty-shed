import { render, screen, waitFor } from '@testing-library/svelte';
import { expect, it, vi } from 'vitest';
const { invoke } = vi.hoisted(() => ({ invoke: vi.fn() }));
vi.mock('@tauri-apps/api/core', () => ({ invoke }));
import RollingStockSelector from '#lib/features/maintenance/components/RollingStockSelector.svelte';
it('offers only vehicles that are still owned', async () => {
  const rs = (id: string) => ({ id, railwayCompanyName: 'FS', series: id, roadNumber: null });
  invoke.mockResolvedValue({
    items: [
      { id: '1', removedDate: null, purchaseInfo: null, rollingStocks: [rs('OWNED')] },
      { id: '2', removedDate: '2026-01-01', purchaseInfo: null, rollingStocks: [rs('DELETED')] },
      {
        id: '3',
        removedDate: '2026-01-01',
        purchaseInfo: { kind: 'sold', data: {} },
        rollingStocks: [rs('SOLD')]
      }
    ]
  });
  render(RollingStockSelector, { selectedId: null });
  await waitFor(() => expect(screen.getByText(/OWNED/)).toBeInTheDocument());
  expect(screen.queryByText(/DELETED/)).toBeNull();
  expect(screen.queryByText(/SOLD/)).toBeNull();
});
