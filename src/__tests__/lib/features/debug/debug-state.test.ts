import { beforeEach, describe, expect, it, vi } from 'vitest';

const { mockFetchDbStats, mockFetchRecentLogs } = vi.hoisted(() => ({
  mockFetchDbStats: vi.fn(),
  mockFetchRecentLogs: vi.fn()
}));

vi.mock('#lib/services/debug.ts', () => ({
  fetchDbStats: mockFetchDbStats,
  fetchRecentLogs: mockFetchRecentLogs
}));

vi.mock('#lib/shared/domain/index.ts', async (original) => ({
  ...(await original<object>()),
  getToastMessage: vi.fn((error: unknown) => String(error))
}));

import { DebugState } from '#lib/features/debug/DebugState.svelte.ts';

const line = (level: string, message: string) =>
  `[2026-12-20][19:14:08][rusty_shed_lib::a][${level}] ${message}`;

const LOGS = [line('INFO', 'first'), line('ERROR', 'second boom'), line('INFO', 'third')];

describe('DebugState', () => {
  beforeEach(() => {
    vi.clearAllMocks();
    mockFetchDbStats.mockResolvedValue({
      ok: true,
      data: [
        { tableName: 'small', rowCount: 1, estimatedBytes: 10 },
        { tableName: 'big', rowCount: 9, estimatedBytes: 100 }
      ]
    });
    mockFetchRecentLogs.mockResolvedValue({ ok: true, data: LOGS });
  });

  it('loads the logs newest first', async () => {
    const state = new DebugState();
    await state.load();

    expect(state.filteredLogs.map((entry) => entry.message)).toEqual([
      'third',
      'second boom',
      'first'
    ]);
    expect(state.summary.totalRows).toBe(10);
  });

  it('lists only the levels in the log, counting what matches the search', async () => {
    const state = new DebugState();
    await state.load();
    state.setQuery('boom');

    expect(state.levelOptions).toEqual([
      { level: 'error', count: 1, selected: false },
      { level: 'info', count: 0, selected: false }
    ]);
  });

  it('filters by level and clears the filters', async () => {
    const state = new DebugState();
    await state.load();

    state.toggleLevel('error');
    expect(state.filteredLogs.map((entry) => entry.message)).toEqual(['second boom']);
    expect(state.hasFilters).toBe(true);

    state.toggleLevel('error');
    expect(state.filteredLogs).toHaveLength(3);

    state.toggleLevel('info');
    state.setQuery('third');
    expect(state.filteredLogs).toHaveLength(1);
    state.clearFilters();
    expect(state.filteredLogs).toHaveLength(3);
    expect(state.hasFilters).toBe(false);
  });

  it('sorts tables by size, biggest first, and toggles the direction', async () => {
    const state = new DebugState();
    await state.load();

    expect(state.sortedStats.map((stat) => stat.tableName)).toEqual(['big', 'small']);
    state.toggleSort('size');
    expect(state.sortedStats.map((stat) => stat.tableName)).toEqual(['small', 'big']);
    state.toggleSort('name');
    expect(state.sort).toEqual({ key: 'name', descending: false });
  });

  it('keeps the two panels independent when one fails', async () => {
    mockFetchRecentLogs.mockResolvedValue({ ok: false, error: 'log unavailable' });
    const state = new DebugState();
    await state.load();

    expect(state.logsError).toBe('log unavailable');
    expect(state.statsError).toBeNull();
    expect(state.stats).toHaveLength(2);
  });
});
