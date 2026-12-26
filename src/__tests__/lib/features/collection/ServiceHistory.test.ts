import { cleanup, fireEvent, render, screen } from '@testing-library/svelte';
import { beforeEach, describe, expect, it, vi } from 'vitest';
import type { CollectionItemView, MaintenanceCardView } from '#lib/bindings.ts';

vi.mock('#lib/features/settings/RegionalManager.svelte.ts', () => ({
  regionalManager: { formatDate: (date: string) => date }
}));

import ServiceHistory from '#lib/features/collection/components/ServiceHistory.svelte';

function makeItem(...roadNumbers: string[]) {
  return {
    rollingStocks: roadNumbers.map((roadNumber, i) => ({ id: `owned-${i}`, roadNumber }))
  } as unknown as CollectionItemView;
}

function makeCard(index: number, dates: string[], next: string | null = null): MaintenanceCardView {
  return {
    id: `card-${index}`,
    ownedRollingStockId: `owned-${index}`,
    lastMaintenanceDate: dates[0] ?? null,
    nextMaintenanceDate: next,
    displayInfo: null,
    events: dates.map((datePerformed) => ({
      id: `${index}-${datePerformed}`,
      datePerformed,
      maintenanceType: 'LUBRICATION',
      notes: null
    }))
  };
}

describe('ServiceHistory', () => {
  beforeEach(() => cleanup());

  it('is closed and says when the last service was', () => {
    const { container } = render(ServiceHistory, {
      item: makeItem('E.444.005'),
      cards: [makeCard(0, ['2026-03-01', '2025-01-01'], '2026-12-12')]
    });

    expect(container.querySelector('details')?.open).toBe(false);
    expect(screen.getByText('Last: 2026-03-01')).toBeInTheDocument();
    expect(screen.getByText('Next service: 2026-12-12')).toBeInTheDocument();
    expect(screen.queryByText('E.444.005')).toBeNull();
  });

  it('merges the vehicles of a set by date and names each one', () => {
    const { container } = render(ServiceHistory, {
      item: makeItem('Bn 1', 'Bn 2'),
      cards: [makeCard(0, ['2026-01-01', '2024-01-01']), makeCard(1, ['2025-01-01'])]
    });

    const rows = [...container.querySelectorAll('li')].map((row) => row.textContent);
    expect(rows).toHaveLength(3);
    expect(rows[0]).toContain('Bn 1');
    expect(rows[1]).toContain('Bn 2');
    expect(rows[2]).toContain('Bn 1');
  });

  it('shows the latest five until asked for more', async () => {
    const dates = [1, 2, 3, 4, 5, 6, 7].map((month) => `2025-0${month}-01`);
    const { container } = render(ServiceHistory, {
      item: makeItem('E.444.005'),
      cards: [makeCard(0, dates)]
    });

    expect(container.querySelectorAll('li')).toHaveLength(5);
    expect(container.querySelector('li')).toHaveTextContent('2025-07-01');

    await fireEvent.click(screen.getByText('Show all 7 services'));
    expect(container.querySelectorAll('li')).toHaveLength(7);
  });

  it('says so when nothing was ever recorded', () => {
    render(ServiceHistory, { item: makeItem('E.444.005'), cards: [] });
    expect(screen.getByText('No events logged yet.')).toBeInTheDocument();
  });
});
