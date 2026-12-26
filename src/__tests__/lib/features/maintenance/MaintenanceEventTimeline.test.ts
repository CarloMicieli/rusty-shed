import { cleanup, fireEvent, render, screen } from '@testing-library/svelte';
import { beforeEach, describe, expect, it, vi } from 'vitest';
import type { MaintenanceCardEventView } from '#lib/bindings.ts';
import MaintenanceEventTimeline from '#lib/features/maintenance/components/MaintenanceEventTimeline.svelte';

const events: MaintenanceCardEventView[] = [
  { id: 'old', datePerformed: '2025-01-01', maintenanceType: 'LUBRICATION', notes: null },
  { id: 'new', datePerformed: '2026-01-01', maintenanceType: 'GEAR_GREASE', notes: 'Worm gear' }
];

describe('MaintenanceEventTimeline', () => {
  beforeEach(() => cleanup());

  it('names the work done, most recent first', () => {
    render(MaintenanceEventTimeline, { props: { events } });

    const rows = screen.getAllByRole('listitem');
    expect(rows[0]).toHaveTextContent('Gear Grease');
    expect(rows[0]).toHaveTextContent('Worm gear');
    expect(rows[1]).toHaveTextContent('Lubrication');
  });

  it('shows the parts used and says that deleting returns them', async () => {
    const sparePart = { spareProductId: 'close', name: 'Close couplers', quantity: 4 };
    const service: MaintenanceCardEventView = {
      id: 'couplers',
      datePerformed: '2026-02-01',
      maintenanceType: 'COUPLER_CHANGE',
      notes: null,
      sparePart
    };
    render(MaintenanceEventTimeline, { props: { events: [service], onDeleteEvent: vi.fn() } });
    expect(screen.getByRole('listitem')).toHaveTextContent('Parts used: 4 × Close couplers');

    await fireEvent.click(screen.getByRole('button', { name: /Coupler Change/ }));
    expect(await screen.findByRole('alertdialog')).toHaveTextContent(
      'Pieces returned to stock: 4 × Close couplers'
    );
  });

  it('deletes a service only after confirming', async () => {
    const onDeleteEvent = vi.fn();
    render(MaintenanceEventTimeline, { props: { events, onDeleteEvent } });

    await fireEvent.click(screen.getByRole('button', { name: /Gear Grease/ }));
    expect(onDeleteEvent).not.toHaveBeenCalled();

    await fireEvent.click(await screen.findByRole('button', { name: 'Delete' }));
    expect(onDeleteEvent).toHaveBeenCalledExactlyOnceWith('new');
  });
});
