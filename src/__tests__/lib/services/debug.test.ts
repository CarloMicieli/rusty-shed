import { beforeEach, describe, expect, it, vi } from 'vitest';

const commands = vi.hoisted(() => ({ getDbStats: vi.fn(), getRecentLogs: vi.fn() }));

vi.mock('#lib/bindings.ts', () => ({ commands }));

import { fetchDbStats, fetchRecentLogs } from '#lib/services/debug.ts';

describe('debug service', () => {
  beforeEach(() => {
    vi.clearAllMocks();
  });

  it('fetchDbStats reads the statistics', async () => {
    commands.getDbStats.mockResolvedValueOnce([]);

    expect(await fetchDbStats()).toEqual({ ok: true, data: [] });
    expect(commands.getDbStats).toHaveBeenCalledOnce();
  });

  it('fetchRecentLogs uses default and explicit limits', async () => {
    commands.getRecentLogs.mockResolvedValue([]);

    await fetchRecentLogs();
    await fetchRecentLogs(25);

    expect(commands.getRecentLogs).toHaveBeenNthCalledWith(1, 100);
    expect(commands.getRecentLogs).toHaveBeenNthCalledWith(2, 25);
  });
});
