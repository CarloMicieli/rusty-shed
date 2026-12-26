import { describe, expect, it } from 'vitest';
import type { DatabaseTableStat } from '#lib/bindings.ts';
import { formatBytes, sortDbStats, summarizeDbStats } from '#lib/features/debug/utils/db-stats.ts';

const STATS: DatabaseTableStat[] = [
  { tableName: 'b_models', rowCount: 10, estimatedBytes: 2048 },
  { tableName: 'a_sellers', rowCount: 30, estimatedBytes: 1024 },
  { tableName: 'c_unknown', rowCount: 5, estimatedBytes: null }
];

describe('summarizeDbStats', () => {
  it('totals the rows and the known sizes', () => {
    expect(summarizeDbStats(STATS)).toEqual({ tableCount: 3, totalRows: 45, totalBytes: 3072 });
  });

  it('reports no size when none is available', () => {
    expect(summarizeDbStats([STATS[2]]).totalBytes).toBeNull();
    expect(summarizeDbStats([])).toEqual({ tableCount: 0, totalRows: 0, totalBytes: null });
  });
});

describe('sortDbStats', () => {
  const names = (key: 'name' | 'rows' | 'size', descending: boolean) =>
    sortDbStats(STATS, { key, descending }).map((stat) => stat.tableName);

  it('sorts by name', () => {
    expect(names('name', false)).toEqual(['a_sellers', 'b_models', 'c_unknown']);
  });

  it('sorts by rows', () => {
    expect(names('rows', true)).toEqual(['a_sellers', 'b_models', 'c_unknown']);
  });

  it('puts tables without a size last when sorting by size, biggest first', () => {
    expect(names('size', true)).toEqual(['b_models', 'a_sellers', 'c_unknown']);
  });

  it('does not change the input', () => {
    sortDbStats(STATS, { key: 'rows', descending: true });
    expect(STATS[0].tableName).toBe('b_models');
  });
});

describe('formatBytes', () => {
  it('picks the largest sensible unit', () => {
    expect(formatBytes(512, 'en')).toBe('512B');
    expect(formatBytes(2048, 'en')).toBe('2kB');
    expect(formatBytes(1536, 'en')).toBe('1.5kB');
    expect(formatBytes(5 * 1024 * 1024, 'en')).toBe('5MB');
  });

  it('uses the decimal separator of the locale', () => {
    expect(formatBytes(1536, 'it')).toContain('1,5');
  });
});
