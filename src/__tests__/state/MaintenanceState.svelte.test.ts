import { describe, it, expect, vi, beforeEach } from 'vitest';

const invoke = vi.hoisted(() => vi.fn());
vi.mock('@tauri-apps/api/core', () => ({ invoke }));

import MaintenanceState from '#lib/features/maintenance/MaintenanceState.svelte.ts';
import type { MaintenanceCardView } from '#lib/bindings.ts';

// ─── helpers ──────────────────────────────────────────────────────────────

function makeCard(id: string, overrides: Partial<MaintenanceCardView> = {}): MaintenanceCardView {
  return {
    id: { value: id } as unknown as MaintenanceCardView['id'],
    rollingStockName: `RS-${id}`,
    lastMaintenanceDate: null,
    nextDueDate: null,
    intervalDays: 90,
    isOverdue: false,
    daysSinceLast: null,
    daysUntilDue: null,
    maintenanceCount: 0,
    ...overrides
  } as unknown as MaintenanceCardView;
}

// ─── tests ────────────────────────────────────────────────────────────────

describe('MaintenanceState', () => {
  beforeEach(() => {
    vi.resetAllMocks();
    vi.spyOn(console, 'error').mockImplementation(() => {});
  });

  it('starts with empty state', () => {
    const state = new MaintenanceState();
    expect(state.cards).toHaveLength(0);
    expect(state.isLoading).toBe(false);
    expect(state.error).toBeNull();
    expect(state.hasCards).toBe(false);
  });

  describe('loadCards', () => {
    it('populates cards on success', async () => {
      const cards = [makeCard('mc-1'), makeCard('mc-2')];
      invoke.mockResolvedValueOnce(cards);

      const state = new MaintenanceState();
      await state.loadCards();

      expect(state.cards).toHaveLength(2);
      expect(state.hasCards).toBe(true);
      expect(state.isLoading).toBe(false);
      expect(state.error).toBeNull();
    });

    it('sets error on failure', async () => {
      invoke.mockRejectedValueOnce({ DatabaseError: { message: 'DB error', error_id: 'e1' } });

      const state = new MaintenanceState();
      await state.loadCards();

      expect(state.cards).toHaveLength(0);
      expect(state.error).toBe("The database can't be read or changed.");
      expect(state.isLoading).toBe(false);
    });

    it('sets isLoading=false after unexpected exception', async () => {
      invoke.mockRejectedValueOnce(new Error('Network timeout'));

      const state = new MaintenanceState();
      await state.loadCards();

      expect(state.isLoading).toBe(false);
      expect(state.error).toBe('An unexpected error occurred.');
    });

    it('clears previous error on successful reload', async () => {
      // First call fails
      invoke.mockRejectedValueOnce(new Error('Oops'));
      // Second call succeeds
      invoke.mockResolvedValueOnce([makeCard('mc-1')]);
      // Third call (retry's loadCards inside createMaintenanceCard) not needed here

      const state = new MaintenanceState();
      await state.loadCards();
      expect(state.error).toBe('An unexpected error occurred.');

      await state.retry();
      expect(state.error).toBeNull();
      expect(state.cards).toHaveLength(1);
    });
  });

  describe('hasCards', () => {
    it('returns true when cards are loaded', async () => {
      invoke.mockResolvedValueOnce([makeCard('mc-1')]);
      const state = new MaintenanceState();
      await state.loadCards();
      expect(state.hasCards).toBe(true);
    });

    it('returns false when cards array is empty', async () => {
      invoke.mockResolvedValueOnce([]);
      const state = new MaintenanceState();
      await state.loadCards();
      expect(state.hasCards).toBe(false);
    });
  });

  describe('createMaintenanceCard', () => {
    it('creates card and refreshes dashboard', async () => {
      const cardId = {
        value: 'card-new'
      } as unknown as import('#lib/bindings.ts').MaintenanceCardId;
      const dashboardCards = [makeCard('mc-1')];

      invoke
        .mockResolvedValueOnce(cardId) // add_maintenance_card
        .mockResolvedValueOnce(dashboardCards); // get_maintenance_cards

      const state = new MaintenanceState();
      await state.createMaintenanceCard({
        value: 'rs-1'
      } as unknown as import('#lib/bindings.ts').OwnedRollingStockId);

      expect(state.cards).toHaveLength(1);
    });

    it('returns the error when creation fails', async () => {
      invoke.mockRejectedValueOnce(new Error('Invalid RS ID'));

      const state = new MaintenanceState();
      const result = await state.createMaintenanceCard({
        value: 'bad-id'
      } as unknown as import('#lib/bindings.ts').OwnedRollingStockId);
      expect(result).toMatchObject({ ok: false, error: { message: 'Invalid RS ID' } });
      expect(invoke).toHaveBeenCalledOnce();
    });
  });

  describe('addMaintenanceEvent', () => {
    it('adds event and refreshes dashboard', async () => {
      const dashboardCards = [makeCard('mc-1')];

      invoke
        .mockResolvedValueOnce(null) // add_maintenance_event
        .mockResolvedValueOnce(dashboardCards); // get_maintenance_cards

      const state = new MaintenanceState();
      await state.addMaintenanceEvent({
        maintenanceCardId: 'mc-1',
        datePerformed: '2026-01-15',
        maintenanceType: null,
        notes: null,
        nextMaintenanceDate: null
      });

      expect(state.cards).toHaveLength(1);
    });

    it('returns the error when the event fails', async () => {
      invoke.mockRejectedValueOnce(new Error('Card not found'));

      const state = new MaintenanceState();
      const result = await state.addMaintenanceEvent({
        maintenanceCardId: 'bad-id',
        datePerformed: '2026-01-15',
        maintenanceType: null,
        notes: null,
        nextMaintenanceDate: null
      });
      expect(result).toMatchObject({ ok: false, error: { message: 'Card not found' } });
      expect(invoke).toHaveBeenCalledOnce();
    });
  });

  describe('retry', () => {
    it('calls loadCards again', async () => {
      invoke.mockResolvedValue([]);
      const state = new MaintenanceState();
      await state.retry();
      expect(invoke.mock.calls.map(([command]) => command)).toEqual(['get_maintenance_cards']);
    });
  });

  it('shows the newest cards when an older load answers last', async () => {
    let answerFirst = (_cards: MaintenanceCardView[]) => {};
    invoke
      .mockReturnValueOnce(new Promise((resolve) => (answerFirst = resolve)))
      .mockResolvedValueOnce([makeCard('new')]);
    const state = new MaintenanceState();

    const first = state.loadCards();
    await state.loadCards();
    answerFirst([makeCard('old-1'), makeCard('old-2')]);
    await first;

    expect(state.cards.map(({ id }) => id)).toEqual([{ value: 'new' }]);
  });

  it('does not show the spinner for a load that a newer one replaced', async () => {
    vi.useFakeTimers();
    try {
      invoke.mockReturnValueOnce(new Promise(() => {})).mockResolvedValueOnce([]);
      const state = new MaintenanceState();
      void state.loadCards();
      await state.loadCards();

      await vi.advanceTimersByTimeAsync(200);
      expect(state.isLoading).toBe(false);
    } finally {
      vi.useRealTimers();
    }
  });
});
