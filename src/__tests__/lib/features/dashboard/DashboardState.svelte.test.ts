import { beforeEach, describe, expect, it, vi } from 'vitest';

const invoke = vi.hoisted(() => vi.fn());
vi.mock('@tauri-apps/api/core', () => ({ invoke }));

import { DashboardState } from '#lib/features/dashboard/index.ts';

const refusal = { DatabaseError: { message: 'locked', error_id: 'e-1' } };
const called = () => invoke.mock.calls.map(([command]) => command as string);

/** Leaves the answers to the test */
function hold() {
  const answers: { resolve: (data: unknown) => void; reject: (error: unknown) => void }[] = [];
  invoke.mockImplementation(
    () => new Promise((resolve, reject) => answers.push({ resolve, reject }))
  );
  return answers;
}

const loads = [
  {
    name: 'budget',
    command: 'get_budget_dashboard',
    load: (state: DashboardState) => state.loadBudget(),
    read: (state: DashboardState): unknown => state.budget,
    older: { totalSpent: 1 },
    newer: { totalSpent: 2 }
  },
  {
    name: 'other items',
    command: 'get_other_item_counts',
    load: (state: DashboardState) => state.loadOtherItems(),
    read: (state: DashboardState): unknown => state.otherItems,
    older: { trackPieces: 1 },
    newer: { trackPieces: 2 }
  },
  {
    name: 'due services',
    command: 'get_maintenance_dashboard',
    load: (state: DashboardState) => state.loadDueMaintenance(),
    read: (state: DashboardState): unknown => state.dueMaintenance,
    older: [{ id: 'card-1' }],
    newer: [{ id: 'card-2' }]
  }
];

describe('DashboardState', () => {
  beforeEach(() => {
    invoke.mockReset();
    vi.spyOn(console, 'error').mockImplementation(() => {});
  });

  it('starts with nothing', () => {
    const state = new DashboardState();
    expect(state.budget).toBeNull();
    expect(state.otherItems).toBeNull();
    expect(state.dueMaintenance).toEqual([]);
    expect(state.dueMaintenanceFailed).toBe(false);
  });

  describe.each(loads)('$name', ({ command, load, read, older, newer }) => {
    it('is read again on every load, and kept when that fails', async () => {
      const state = new DashboardState();
      invoke.mockResolvedValueOnce(older);
      await load(state);
      expect(read(state)).toEqual(older);

      invoke.mockRejectedValueOnce(refusal);
      await load(state);
      expect(read(state)).toEqual(older);

      invoke.mockResolvedValueOnce(newer);
      await load(state);
      expect(read(state)).toEqual(newer);
      expect(called()).toEqual([command, command, command]);
    });

    it('ignores an older answer that arrives last', async () => {
      const state = new DashboardState();
      const answers = hold();
      const first = load(state);
      const second = load(state);
      answers[1].resolve(newer);
      await second;
      answers[0].resolve(older);
      await first;
      expect(read(state)).toEqual(newer);
    });
  });

  it('tells whether the due services could be read the last time', async () => {
    const state = new DashboardState();
    invoke.mockRejectedValueOnce(refusal);
    await state.loadDueMaintenance();
    expect(state.dueMaintenanceFailed).toBe(true);

    invoke.mockResolvedValueOnce([]);
    await state.loadDueMaintenance();
    expect(state.dueMaintenanceFailed).toBe(false);
  });

  it('ignores an older failure that arrives last', async () => {
    const state = new DashboardState();
    const answers = hold();
    const first = state.loadDueMaintenance();
    const second = state.loadDueMaintenance();
    answers[1].resolve([]);
    await second;
    answers[0].reject(refusal);
    await first;
    expect(state.dueMaintenanceFailed).toBe(false);
  });
});
