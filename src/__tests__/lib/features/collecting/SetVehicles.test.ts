import { beforeEach, describe, expect, it, vi } from 'vitest';
import { render, screen, within } from '@testing-library/svelte';

const commands = vi.hoisted(() => ({ getFormationUsages: vi.fn() }));
vi.mock('#lib/bindings.ts', () => ({ commands }));

import type { CollectionItemView } from '#lib/bindings.ts';
import SetVehicles from '#lib/features/collecting/components/SetVehicles.svelte';
import { FormationUsageState } from '#lib/state/formation-usage.svelte.ts';

const vehicle = (id: string, roadNumber: string) => ({ id, series: 'Bz', roadNumber });

const set = (overrides: object = {}) =>
  ({
    id: 'set',
    railwayModel: { description: 'Three coaches' },
    removedDate: null,
    purchaseInfo: null,
    rollingStocks: [vehicle('a', '1'), vehicle('b', '2'), vehicle('c', '3')],
    ...overrides
  }) as unknown as CollectionItemView;

const usageOf = (vehicleId: string, formation: string) => ({
  owned_rolling_stock_id: vehicleId,
  formation_id: formation,
  formation_name: formation
});

async function renderSet(item: CollectionItemView, ...usages: ReturnType<typeof usageOf>[]) {
  commands.getFormationUsages.mockResolvedValue(usages);
  const usage = new FormationUsageState();
  await usage.load();
  render(SetVehicles, { item, usage });
}

describe('SetVehicles', () => {
  beforeEach(() => {
    vi.resetAllMocks();
  });

  it('lists the formations of each vehicle, and counts a vehicle once', async () => {
    // The last one is in another copy of the same set
    await renderSet(
      set(),
      usageOf('a', 'Local'),
      usageOf('a', 'Rapido'),
      usageOf('b', 'Local'),
      usageOf('copy-c', 'Local')
    );
    expect(screen.getByText('2 of 3 used in formations')).toBeInTheDocument();
    const [first, , third] = screen.getAllByTestId('set-vehicle');
    expect(
      within(first)
        .getAllByRole('link')
        .map((link) => link.getAttribute('href'))
    ).toEqual(['/train-formations/Local', '/train-formations/Rapido']);
    expect(third).toHaveTextContent('In no formation');
  });

  it('says when every vehicle is used', async () => {
    await renderSet(set(), usageOf('a', 'X'), usageOf('b', 'X'), usageOf('c', 'X'));
    expect(screen.getByText('All used in formations')).toBeInTheDocument();
    expect(screen.queryByText(/no longer have this set/)).not.toBeInTheDocument();
  });

  it('points out the places that a sold set still has', async () => {
    const sold = set({ removedDate: '2026-01-01', purchaseInfo: { kind: 'sold' } });
    await renderSet(sold, usageOf('a', 'X'));
    expect(screen.getByText(/no longer have this set/)).toBeInTheDocument();
  });

  it('does not call a vehicle free when its use is unknown', async () => {
    vi.spyOn(console, 'error').mockImplementation(() => {});
    commands.getFormationUsages.mockRejectedValue(new Error('Database unavailable'));
    const usage = new FormationUsageState();
    await usage.load();
    render(SetVehicles, { item: set(), usage });
    expect(screen.getByText(/Couldn't check which formations/)).toBeInTheDocument();
    expect(screen.getAllByTestId('set-vehicle')).toHaveLength(3);
    expect(screen.queryByText('In no formation')).not.toBeInTheDocument();
  });
});
