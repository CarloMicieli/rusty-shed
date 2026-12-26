import { describe, it, expect, vi, beforeEach } from 'vitest';

vi.mock('#lib/shared/services/TauriAdapter.ts', () => ({
  safeInvoke: vi.fn()
}));

import { safeInvoke } from '#lib/shared/services/TauriAdapter.ts';
import MaintenanceDetailState from '#lib/features/maintenance/MaintenanceDetailState.svelte.ts';
import type { MaintenanceCardView } from '#lib/bindings.ts';

const mockSafeInvoke = vi.mocked(safeInvoke);

function makeCard(id: string): MaintenanceCardView {
  return {
    id: id as MaintenanceCardView['id'],
    ownedRollingStockId:
      'trn:owned-rolling-stock:test' as MaintenanceCardView['ownedRollingStockId'],
    lastMaintenanceDate: null,
    nextMaintenanceDate: null,
    events: [],
    displayInfo: null
  };
}

describe('MaintenanceDetailState', () => {
  beforeEach(() => {
    vi.clearAllMocks();
  });

  it('starts with null card', () => {
    const state = new MaintenanceDetailState();
    expect(state.card).toBeNull();
    expect(state.isLoading).toBe(false);
    expect(state.error).toBeNull();
  });

  describe('loadCard', () => {
    it('populates card on success', async () => {
      const card = makeCard('mc-1');
      mockSafeInvoke.mockResolvedValueOnce({ ok: true, data: card });

      const state = new MaintenanceDetailState();
      await state.loadCard('mc-1');

      expect(state.card).toEqual(card);
      expect(state.isLoading).toBe(false);
      expect(state.error).toBeNull();
    });

    it('sets card to null when not found', async () => {
      mockSafeInvoke.mockResolvedValueOnce({ ok: true, data: null });

      const state = new MaintenanceDetailState();
      await state.loadCard('missing-id');

      expect(state.card).toBeNull();
    });

    it('sets error on failure', async () => {
      mockSafeInvoke.mockResolvedValueOnce({
        ok: false,
        error: { kind: 'database', message: 'DB error', retryable: true }
      });

      const state = new MaintenanceDetailState();
      await state.loadCard('mc-1');

      expect(state.card).toBeNull();
      expect(state.error).toBe('DB error');
    });
  });

  describe('addEvent', () => {
    it('optimistically prepends event before backend resolves', async () => {
      const card = makeCard('trn:maintenance-card:test-card');
      mockSafeInvoke.mockResolvedValueOnce({ ok: true, data: card });

      const state = new MaintenanceDetailState();
      await state.loadCard('trn:maintenance-card:test-card');
      expect(state.card!.events).toHaveLength(0);

      // Mock add_maintenance_event to be pending (never resolves immediately)
      let resolveAddEvent!: (v: unknown) => void;
      const pendingAdd = new Promise<Awaited<ReturnType<typeof safeInvoke>>>((r) => {
        resolveAddEvent = r as (v: unknown) => void;
      });
      mockSafeInvoke.mockImplementationOnce(() => pendingAdd);

      const eventArgs = {
        id: 'new-event-id',
        maintenanceCardId: 'trn:maintenance-card:test-card',
        datePerformed: '2026-03-05',
        maintenanceType: null,
        notes: null,
        nextMaintenanceDate: null
      };

      // Start addEvent but do NOT await — optimistic update should happen synchronously
      const addPromise = state.addEvent(eventArgs);

      // Optimistic update: event should already be prepended
      expect(state.card!.events).toHaveLength(1);
      expect(state.card!.events[0].id).toBeTruthy();

      // Resolve the backend call to clean up
      resolveAddEvent({ ok: null, data: null });
      await addPromise.catch(() => {});
    });

    it('does nothing when card is null', async () => {
      const state = new MaintenanceDetailState();
      // No card loaded — addEvent should be a no-op
      await state.addEvent({
        maintenanceCardId: 'mc-1',
        datePerformed: '2026-03-05',
        maintenanceType: null,
        notes: null,
        nextMaintenanceDate: null
      });
      expect(mockSafeInvoke).not.toHaveBeenCalled();
    });
  });

  describe('when a change to the events fails', () => {
    const event = (id: string) => ({
      id,
      datePerformed: '2026-01-01',
      maintenanceType: null,
      notes: null
    });
    const failure = {
      ok: false as const,
      error: { kind: 'database' as const, message: 'locked', retryable: true }
    };

    async function openCard() {
      const card = { ...makeCard('card-1'), events: [event('e1'), event('e2')] };
      mockSafeInvoke.mockResolvedValueOnce({ ok: true, data: card });
      const state = new MaintenanceDetailState();
      await state.loadCard('card-1');
      return state;
    }

    const eventIds = (state: MaintenanceDetailState) => state.card?.events.map(({ id }) => id);

    it('takes back an event that was not added', async () => {
      const state = await openCard();
      mockSafeInvoke.mockResolvedValueOnce(failure);
      await expect(
        state.addEvent({
          maintenanceCardId: 'card-1',
          datePerformed: '2026-03-05',
          maintenanceType: null,
          notes: null,
          nextMaintenanceDate: null
        })
      ).rejects.toThrow('locked');
      expect(eventIds(state)).toEqual(['e1', 'e2']);
    });

    it('keeps an event that was not deleted, in its place', async () => {
      const state = await openCard();
      mockSafeInvoke.mockResolvedValueOnce(failure);
      const deletion = state.deleteEvent('e1');
      expect(eventIds(state)).toEqual(['e1', 'e2']);
      await expect(deletion).rejects.toThrow('locked');
      expect(eventIds(state)).toEqual(['e1', 'e2']);
    });

    it('keeps an event that was loaded while a deletion was failing', async () => {
      const state = await openCard();
      let fail = () => {};
      mockSafeInvoke.mockReturnValueOnce(new Promise((resolve) => (fail = () => resolve(failure))));
      const deletion = state.deleteEvent('e1');
      const events = [event('e3'), event('e1'), event('e2')];
      mockSafeInvoke.mockResolvedValueOnce({ ok: true, data: { ...makeCard('card-1'), events } });
      await state.loadCard('card-1');

      fail();
      await expect(deletion).rejects.toThrow('locked');
      expect(eventIds(state)).toEqual(['e3', 'e1', 'e2']);
    });
  });
});
