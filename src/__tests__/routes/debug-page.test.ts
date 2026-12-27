import { beforeEach, describe, expect, it, vi } from 'vitest';
import { fireEvent, render, screen, waitFor } from '@testing-library/svelte';

const { mockFetchDbStats, mockFetchRecentLogs } = vi.hoisted(() => ({
  mockFetchDbStats: vi.fn(),
  mockFetchRecentLogs: vi.fn()
}));

vi.mock('#lib/paraglide/messages.js', async (importOriginal) => {
  const actual = (await importOriginal()) as Record<string, unknown>;
  return Object.fromEntries(
    Object.entries(actual).map(([key, value]) => [
      key,
      typeof value === 'function' ? () => key : value
    ])
  );
});

vi.mock('#lib/services/debug.ts', () => ({
  fetchDbStats: mockFetchDbStats,
  fetchRecentLogs: mockFetchRecentLogs
}));

vi.mock('#lib/shared/domain/index.ts', async (original) => ({
  ...(await original<object>()),
  getToastMessage: vi.fn((error: unknown) => String(error))
}));

vi.mock('#lib/toaster.ts', () => ({
  toaster: { success: vi.fn(), error: vi.fn() }
}));

import DebugPage from '../../routes/debug/+page.svelte';

const MOCK_DB_STATS = [
  { tableName: 'collection_items', rowCount: 42, estimatedBytes: 2048 },
  { tableName: 'sellers', rowCount: 0, estimatedBytes: null }
];

const line = (level: string, message: string) =>
  `[2026-12-20][19:14:08][rusty_shed_lib::sellers::handlers][${level}] ${message}`;

const MOCK_LOGS = [line('INFO', 'log one'), line('ERROR', 'log two')];

describe('routes/debug/+page.svelte', () => {
  beforeEach(() => {
    vi.clearAllMocks();
  });

  it('shows loading placeholders while debug data is being fetched', () => {
    mockFetchDbStats.mockImplementation(() => new Promise(() => {}));
    mockFetchRecentLogs.mockImplementation(() => new Promise(() => {}));

    render(DebugPage);

    expect(screen.getAllByRole('status', { name: 'debug_loading' })).toHaveLength(2);
  });

  it('renders the summary, tables and parsed log lines after a successful load', async () => {
    mockFetchDbStats.mockResolvedValue({ ok: true, data: MOCK_DB_STATS });
    mockFetchRecentLogs.mockResolvedValue({ ok: true, data: MOCK_LOGS });

    render(DebugPage);

    await waitFor(() => {
      expect(screen.getAllByText('collection_items').length).toBeGreaterThan(0);
    });

    expect(screen.getByText('debug_summary_tables')).toBeInTheDocument();
    expect(screen.getAllByText('2kB').length).toBeGreaterThan(0);
    expect(screen.getByText('log one')).toBeInTheDocument();
    expect(screen.getByText('log two')).toBeInTheDocument();
    expect(screen.getAllByText('sellers::handlers')).toHaveLength(2);
  });

  it('shows the newest log line first', async () => {
    mockFetchDbStats.mockResolvedValue({ ok: true, data: MOCK_DB_STATS });
    mockFetchRecentLogs.mockResolvedValue({ ok: true, data: MOCK_LOGS });

    render(DebugPage);

    const newest = await screen.findByText('log two');
    const oldest = screen.getByText('log one');
    expect(newest.compareDocumentPosition(oldest) & Node.DOCUMENT_POSITION_FOLLOWING).toBeTruthy();
  });

  it('filters the log by level and by search text', async () => {
    mockFetchDbStats.mockResolvedValue({ ok: true, data: MOCK_DB_STATS });
    mockFetchRecentLogs.mockResolvedValue({ ok: true, data: MOCK_LOGS });

    render(DebugPage);
    await screen.findByText('log one');

    await fireEvent.click(screen.getByRole('button', { name: /debug_logs_level_error/ }));
    expect(screen.queryByText('log one')).not.toBeInTheDocument();
    expect(screen.getByText('log two')).toBeInTheDocument();

    await fireEvent.click(screen.getByRole('button', { name: /debug_logs_level_error/ }));
    await fireEvent.input(screen.getByPlaceholderText('debug_logs_search_placeholder'), {
      target: { value: 'nothing like this' }
    });

    expect(screen.getByText('debug_logs_no_results')).toBeInTheDocument();
    await fireEvent.click(screen.getByText('collection_clear_filters'));
    expect(screen.getByText('log one')).toBeInTheDocument();
  });

  it('shows retry controls when either debug panel fails to load', async () => {
    mockFetchDbStats.mockResolvedValue({ ok: false, error: 'db unavailable' });
    mockFetchRecentLogs.mockResolvedValue({ ok: false, error: 'log unavailable' });

    render(DebugPage);

    await waitFor(() => {
      expect(screen.getAllByText('errors_retry_page')).toHaveLength(2);
    });
    expect(screen.getByText('db unavailable')).toBeInTheDocument();
    expect(screen.getByText('log unavailable')).toBeInTheDocument();
  });

  it('refreshes log lines when the refresh button is pressed', async () => {
    mockFetchDbStats.mockResolvedValue({ ok: true, data: MOCK_DB_STATS });
    mockFetchRecentLogs
      .mockResolvedValueOnce({ ok: true, data: [line('INFO', 'initial log')] })
      .mockResolvedValueOnce({ ok: true, data: [line('INFO', 'refreshed log')] });

    render(DebugPage);
    await screen.findByText('initial log');

    await fireEvent.click(screen.getByText('debug_logs_refresh'));

    await waitFor(() => {
      expect(mockFetchRecentLogs).toHaveBeenCalledTimes(2);
      expect(screen.getByText('refreshed log')).toBeInTheDocument();
    });
    expect(mockFetchDbStats).toHaveBeenCalledTimes(1);
  });

  it('copies the visible log lines', async () => {
    mockFetchDbStats.mockResolvedValue({ ok: true, data: MOCK_DB_STATS });
    mockFetchRecentLogs.mockResolvedValue({ ok: true, data: MOCK_LOGS });
    const writeText = vi.fn().mockResolvedValue(undefined);
    Object.defineProperty(navigator, 'clipboard', { value: { writeText }, configurable: true });

    render(DebugPage);
    await screen.findByText('log one');
    await fireEvent.click(screen.getByText('debug_logs_copy'));

    expect(writeText).toHaveBeenCalledWith(MOCK_LOGS.join('\n'));
  });
});
