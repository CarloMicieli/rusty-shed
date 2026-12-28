import { describe, it, expect, vi, beforeEach } from 'vitest';

const invoke = vi.hoisted(() => vi.fn());
vi.mock('@tauri-apps/api/core', () => ({ invoke }));

import MaintenanceDetailState from '#lib/features/maintenance/MaintenanceDetailState.svelte.ts';
import type { MaintenanceCardView } from '#lib/bindings.ts';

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
    vi.resetAllMocks();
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
      invoke.mockResolvedValueOnce(card);

      const state = new MaintenanceDetailState();
      await state.loadCard('mc-1');

      expect(state.card).toEqual(card);
      expect(state.isLoading).toBe(false);
      expect(state.error).toBeNull();
    });

    it('sets card to null when not found', async () => {
      invoke.mockResolvedValueOnce(null);

      const state = new MaintenanceDetailState();
      await state.loadCard('missing-id');

      expect(state.card).toBeNull();
    });

    it('sets error on failure', async () => {
      invoke.mockRejectedValueOnce({ DatabaseError: { message: 'DB error', error_id: 'e1' } });

      const state = new MaintenanceDetailState();
      await state.loadCard('mc-1');

      expect(state.card).toBeNull();
      expect(state.error).toBe("The database can't be read or changed.");
    });
  });

  it('waits for the newest load, and ignores an older answer', async () => {
    let answerFirst = (_card: unknown) => {};
    let answerSecond = (_card: unknown) => {};
    invoke
      .mockReturnValueOnce(new Promise((resolve) => (answerFirst = resolve)))
      .mockReturnValueOnce(new Promise((resolve) => (answerSecond = resolve)));
    const state = new MaintenanceDetailState();
    let isFirstDone = false;
    const first = state.loadCard('mc-1').then(() => (isFirstDone = true));
    void state.loadCard('mc-1');

    // The page leaves when there is no card after a load: this one must not end yet
    answerFirst(null);
    await new Promise((resolve) => setTimeout(resolve));
    expect(isFirstDone).toBe(false);

    answerSecond(makeCard('mc-1'));
    await first;
    expect(state.card?.id).toBe('mc-1');
  });

  it('loads the card again once a service is deleted', async () => {
    invoke
      .mockResolvedValueOnce(makeCard('mc-1'))
      .mockResolvedValueOnce(null)
      .mockResolvedValueOnce(makeCard('mc-1'));
    const state = new MaintenanceDetailState();
    await state.loadCard('mc-1');

    expect(await state.deleteEvent('e1')).toEqual({ ok: true, data: null });
    expect(invoke.mock.calls.map(([command, args]) => [command, args])).toEqual([
      ['get_maintenance_card', { cardId: 'mc-1' }],
      ['delete_maintenance_event', { eventId: 'e1' }],
      ['get_maintenance_card', { cardId: 'mc-1' }]
    ]);
  });

  describe('addEvent', () => {
    it('optimistically prepends event before backend resolves', async () => {
      const card = makeCard('trn:maintenance-card:test-card');
      invoke.mockResolvedValueOnce(card);

      const state = new MaintenanceDetailState();
      await state.loadCard('trn:maintenance-card:test-card');
      expect(state.card!.events).toHaveLength(0);

      // Mock add_maintenance_event to be pending (never resolves immediately)
      let resolveAddEvent!: (v: unknown) => void;
      const pendingAdd = new Promise<unknown>((r) => {
        resolveAddEvent = r as (v: unknown) => void;
      });
      invoke.mockImplementationOnce(() => pendingAdd);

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
      resolveAddEvent(null);
      await addPromise;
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
      expect(invoke).not.toHaveBeenCalled();
    });
  });

  describe('when a change to the events fails', () => {
    const event = (id: string) => ({
      id,
      datePerformed: '2026-01-01',
      maintenanceType: null,
      notes: null
    });
    const failure = { DatabaseError: { message: 'locked', error_id: 'e1' } };
    const refused = { ok: false, error: { kind: 'database', message: 'locked' } };

    async function openCard() {
      const card = { ...makeCard('card-1'), events: [event('e1'), event('e2')] };
      invoke.mockResolvedValueOnce(card);
      const state = new MaintenanceDetailState();
      await state.loadCard('card-1');
      return state;
    }

    const eventIds = (state: MaintenanceDetailState) => state.card?.events.map(({ id }) => id);

    it('takes back an event that was not added', async () => {
      const state = await openCard();
      invoke.mockRejectedValueOnce(failure);
      const result = await state.addEvent({
        maintenanceCardId: 'card-1',
        datePerformed: '2026-03-05',
        maintenanceType: null,
        notes: null,
        nextMaintenanceDate: null
      });
      expect(result).toMatchObject(refused);
      expect(eventIds(state)).toEqual(['e1', 'e2']);
    });

    it('keeps an event that was not deleted, in its place', async () => {
      const state = await openCard();
      invoke.mockRejectedValueOnce(failure);
      const deletion = state.deleteEvent('e1');
      expect(eventIds(state)).toEqual(['e1', 'e2']);
      expect(await deletion).toMatchObject(refused);
      expect(eventIds(state)).toEqual(['e1', 'e2']);
    });

    it('keeps an event that was loaded while a deletion was failing', async () => {
      const state = await openCard();
      let fail = () => {};
      invoke.mockReturnValueOnce(new Promise((_, reject) => (fail = () => reject(failure))));
      const deletion = state.deleteEvent('e1');
      const events = [event('e3'), event('e1'), event('e2')];
      invoke.mockResolvedValueOnce({ ...makeCard('card-1'), events });
      await state.loadCard('card-1');

      fail();
      expect(await deletion).toMatchObject(refused);
      expect(eventIds(state)).toEqual(['e3', 'e1', 'e2']);
    });
  });
});
