import type { DatabaseTableStat } from '#lib/bindings.ts';

export interface DbSummary {
  tableCount: number;
  totalRows: number;
  /** Null when SQLite could not report any size */
  totalBytes: number | null;
}

export type DbSortKey = 'name' | 'rows' | 'size';

export interface DbSort {
  key: DbSortKey;
  descending: boolean;
}

export function summarizeDbStats(stats: readonly DatabaseTableStat[]): DbSummary {
  const sizes = stats.map((stat) => stat.estimatedBytes).filter((bytes) => bytes != null);
  return {
    tableCount: stats.length,
    totalRows: stats.reduce((total, stat) => total + stat.rowCount, 0),
    totalBytes: sizes.length === 0 ? null : sizes.reduce((total, bytes) => total + bytes, 0)
  };
}

export function sortDbStats(
  stats: readonly DatabaseTableStat[],
  sort: DbSort
): DatabaseTableStat[] {
  const direction = sort.descending ? -1 : 1;
  const value = (stat: DatabaseTableStat) =>
    sort.key === 'rows' ? stat.rowCount : (stat.estimatedBytes ?? -1);

  return [...stats].sort((a, b) =>
    sort.key === 'name'
      ? direction * a.tableName.localeCompare(b.tableName)
      : direction * (value(a) - value(b)) || a.tableName.localeCompare(b.tableName)
  );
}

const UNITS = ['byte', 'kilobyte', 'megabyte', 'gigabyte'] as const;

/** A size in the largest sensible unit, formatted for the given locale */
export function formatBytes(bytes: number, locale: string): string {
  let value = bytes;
  let unit = 0;
  while (value >= 1024 && unit < UNITS.length - 1) {
    value /= 1024;
    unit += 1;
  }
  return new Intl.NumberFormat(locale, {
    style: 'unit',
    unit: UNITS[unit],
    unitDisplay: 'narrow',
    maximumFractionDigits: unit === 0 || value >= 100 ? 0 : 1
  }).format(value);
}
