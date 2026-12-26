import { beforeEach, describe, expect, it, vi } from 'vitest';
import type { BudgetDashboardSummary } from '#lib/bindings.ts';
// Compiles every message before the first test, so that it does not count against its timeout
import '#lib/shared/services/TauriAdapter.ts';

function makeSummary(seed: number): BudgetDashboardSummary {
  return {
    totalSpent: seed
  } as unknown as BudgetDashboardSummary;
}

function createDeferred<T>() {
  let resolve!: (value: T) => void;
  let reject!: (reason?: unknown) => void;

  const promise = new Promise<T>((res, rej) => {
    resolve = res;
    reject = rej;
  });

  return { promise, resolve, reject };
}

async function loadFinanceState(options: { browser: boolean }) {
  vi.resetModules();

  const invokeMock = vi.fn();
  const listenMock = vi.fn();

  vi.doMock('$app/env', () => ({
    browser: options.browser,
    building: false,
    dev: false,
    version: 'test'
  }));

  vi.doMock('@tauri-apps/api/core', () => ({
    invoke: invokeMock
  }));

  vi.doMock('@tauri-apps/api/event', () => ({
    listen: listenMock
  }));

  const module = await import('#lib/state/finance.svelte.ts');

  return {
    financeState: module.financeState,
    invokeMock,
    listenMock
  };
}

describe('financeState', () => {
  beforeEach(() => {
    vi.clearAllMocks();
  });

  it('ensureLoaded uses cached data after first load', async () => {
    const firstSummary = makeSummary(1);
    const { financeState, invokeMock } = await loadFinanceState({ browser: true });
    invokeMock.mockResolvedValueOnce(firstSummary);

    const firstResult = await financeState.ensureLoaded();
    const secondResult = await financeState.ensureLoaded();

    expect(firstResult).toEqual(firstSummary);
    expect(secondResult).toEqual(firstSummary);
    expect(invokeMock).toHaveBeenCalledTimes(1);
  });

  it('refresh forces a second backend load even when data is cached', async () => {
    const firstSummary = makeSummary(1);
    const refreshedSummary = makeSummary(2);
    const { financeState, invokeMock } = await loadFinanceState({ browser: true });

    invokeMock.mockResolvedValueOnce(firstSummary).mockResolvedValueOnce(refreshedSummary);

    await financeState.ensureLoaded();
    const refreshedResult = await financeState.refresh();

    expect(refreshedResult).toEqual(refreshedSummary);
    expect(financeState.data).toEqual(refreshedSummary);
    expect(invokeMock).toHaveBeenCalledTimes(2);
  });

  it('deduplicates in-flight ensureLoaded requests', async () => {
    const summary = makeSummary(3);
    const deferred = createDeferred<BudgetDashboardSummary>();
    const { financeState, invokeMock } = await loadFinanceState({ browser: true });

    invokeMock.mockReturnValueOnce(deferred.promise);

    const firstRequest = financeState.ensureLoaded();
    const secondRequest = financeState.ensureLoaded();

    expect(financeState.loading).toBe(true);
    expect(invokeMock).toHaveBeenCalledTimes(1);

    deferred.resolve(summary);

    await expect(firstRequest).resolves.toEqual(summary);
    await expect(secondRequest).resolves.toEqual(summary);
    expect(financeState.loading).toBe(false);
  });

  it('captures invoke failures in error and returns null', async () => {
    const { financeState, invokeMock } = await loadFinanceState({ browser: true });

    invokeMock.mockRejectedValueOnce(new Error('budget load failed'));

    await expect(financeState.ensureLoaded()).resolves.toBeNull();

    expect(financeState.error).toBe('budget load failed');
    expect(financeState.loading).toBe(false);
    expect(financeState.hasFetched).toBe(false);
  });

  it('startListening is a no-op outside browser', async () => {
    const { financeState, listenMock } = await loadFinanceState({ browser: false });

    await financeState.startListening();
    financeState.stopListening();

    expect(listenMock).not.toHaveBeenCalled();
  });

  it('prevents duplicate listeners and supports stop/start lifecycle', async () => {
    const initialSummary = makeSummary(4);
    const refreshedSummary = makeSummary(5);
    const unlistenMock = vi.fn();
    const { financeState, invokeMock, listenMock } = await loadFinanceState({ browser: true });

    invokeMock.mockResolvedValueOnce(initialSummary).mockResolvedValueOnce(refreshedSummary);
    listenMock.mockImplementationOnce(async (_event: string, callback: () => void) => {
      setTimeout(() => callback(), 0);
      return unlistenMock;
    });
    listenMock.mockResolvedValueOnce(unlistenMock);

    await financeState.ensureLoaded();

    await financeState.startListening();
    await financeState.startListening();

    expect(listenMock).toHaveBeenCalledTimes(1);

    await vi.waitFor(() => {
      expect(invokeMock).toHaveBeenCalledTimes(2);
    });

    financeState.stopListening();
    expect(unlistenMock).toHaveBeenCalledTimes(1);

    await financeState.startListening();
    expect(listenMock).toHaveBeenCalledTimes(2);
  });

  it('should reload after a change that arrives during a load', async () => {
    const { financeState, invokeMock } = await loadFinanceState({ browser: true });
    const stale = createDeferred<BudgetDashboardSummary>();
    invokeMock.mockReturnValueOnce(stale.promise).mockResolvedValueOnce(makeSummary(2));

    const loading = financeState.ensureLoaded();
    const refreshing = financeState.refresh();
    stale.resolve(makeSummary(1));

    await expect(refreshing).resolves.toEqual(makeSummary(2));
    await expect(loading).resolves.toEqual(makeSummary(2));
    expect(financeState.data).toEqual(makeSummary(2));
    expect(invokeMock).toHaveBeenCalledTimes(2);
  });

  it('should reload only once for several changes during a load', async () => {
    const { financeState, invokeMock } = await loadFinanceState({ browser: true });
    const stale = createDeferred<BudgetDashboardSummary>();
    invokeMock.mockReturnValueOnce(stale.promise).mockResolvedValue(makeSummary(2));

    const requests = [financeState.ensureLoaded(), financeState.refresh(), financeState.refresh()];
    stale.resolve(makeSummary(1));
    await Promise.all(requests);

    expect(invokeMock).toHaveBeenCalledTimes(2);
  });

  it('should show the backend message when a command is rejected', async () => {
    const { financeState, invokeMock } = await loadFinanceState({ browser: true });
    invokeMock.mockRejectedValueOnce({
      DatabaseError: { message: 'disk I/O error', error_id: 'ERR-1' }
    });

    await financeState.ensureLoaded();

    expect(financeState.error).toBe('disk I/O error');
  });

  it('should release a listener that arrives after stopListening', async () => {
    const { financeState, listenMock } = await loadFinanceState({ browser: true });
    const listening = createDeferred<() => void>();
    const unlisten = vi.fn();
    listenMock.mockReturnValueOnce(listening.promise);

    const starting = financeState.startListening();
    financeState.stopListening();
    listening.resolve(unlisten);
    await starting;

    expect(unlisten).toHaveBeenCalledTimes(1);
  });

  it('should register one listener for overlapping starts', async () => {
    const { financeState, listenMock } = await loadFinanceState({ browser: true });
    const unlisten = vi.fn();
    listenMock.mockResolvedValue(unlisten);

    await Promise.all([financeState.startListening(), financeState.startListening()]);

    expect(listenMock).toHaveBeenCalledTimes(1);
    expect(unlisten).not.toHaveBeenCalled();
  });

  it('should keep the listener when started again before the first one arrives', async () => {
    const { financeState, listenMock } = await loadFinanceState({ browser: true });
    const first = createDeferred<() => void>();
    const stale = vi.fn();
    const current = vi.fn();
    listenMock.mockReturnValueOnce(first.promise).mockResolvedValueOnce(current);

    const starting = financeState.startListening();
    financeState.stopListening();
    await financeState.startListening();
    first.resolve(stale);
    await starting;

    expect(stale).toHaveBeenCalledTimes(1);
    expect(current).not.toHaveBeenCalled();
    financeState.stopListening();
    expect(current).toHaveBeenCalledTimes(1);
  });
});
