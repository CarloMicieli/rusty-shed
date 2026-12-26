import { cleanup, fireEvent, render, screen } from '@testing-library/svelte';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import MaintenanceCardItem from '#lib/features/maintenance/components/MaintenanceCardItem.svelte';
import type { MaintenanceCardView } from '#lib/bindings.ts';

vi.mock('$app/paths', () => ({
  resolve: (value: string) => (value.startsWith('/') ? value : `/${value}`)
}));

vi.mock('#lib/features/settings/RegionalManager.svelte.ts', () => ({
  regionalManager: { formatDate: (date: string) => `<${date}>` }
}));

function makeEntry(overrides: Partial<MaintenanceCardView> = {}) {
  return {
    card: {
      id: 'card-1',
      ownedRollingStockId: 'owned-1',
      lastMaintenanceDate: '2026-01-01',
      nextMaintenanceDate: '2026-01-20',
      events: [],
      displayInfo: null,
      ...overrides
    } as MaintenanceCardView,
    title: 'Roco BR 218',
    vehicle: '218 217-8',
    item: null
  };
}

describe('MaintenanceCardItem', () => {
  beforeEach(() => {
    cleanup();
    vi.useFakeTimers({ toFake: ['Date'] });
    vi.setSystemTime(new Date(2026, 0, 10));
  });

  afterEach(() => {
    vi.useRealTimers();
  });

  it('highlights the date once the service is due', () => {
    render(MaintenanceCardItem, {
      props: { entry: makeEntry({ nextMaintenanceDate: '2026-01-05' }), onLogService: vi.fn() }
    });

    expect(screen.getByText(/<2026-01-05>/)).toHaveClass('font-medium');
  });

  it('does not highlight a date still to come', () => {
    render(MaintenanceCardItem, { props: { entry: makeEntry(), onLogService: vi.fn() } });

    expect(screen.getByText(/<2026-01-20>/)).not.toHaveClass('font-medium');
    expect(screen.getByText(/<2026-01-01>/)).toBeInTheDocument();
  });

  it('shows only the last service when no date is set', () => {
    render(MaintenanceCardItem, {
      props: { entry: makeEntry({ nextMaintenanceDate: null }), onLogService: vi.fn() }
    });

    expect(screen.queryByText(/Due:/)).not.toBeInTheDocument();
    expect(screen.getByText(/<2026-01-01>/)).toBeInTheDocument();
  });

  it('links to the encoded card and logs a service for its vehicle', async () => {
    const onLogService = vi.fn();
    render(MaintenanceCardItem, {
      props: { entry: makeEntry({ id: 'card with spaces' }), onLogService }
    });

    expect(screen.getByRole('link')).toHaveAttribute('href', '/maintenance/card%20with%20spaces');
    await fireEvent.click(screen.getByRole('button'));
    expect(onLogService).toHaveBeenCalledWith('owned-1');
  });
});
