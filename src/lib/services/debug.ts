import { commands, type DatabaseTableStat } from '#lib/bindings.ts';
import type { SafeResult } from '#lib/shared/domain/index.ts';
import { safeCmd } from '#lib/shared/services/index.ts';

const DEFAULT_LOG_LIMIT = 100;

/** Load SQLite table statistics for the Debug page. */
export function fetchDbStats(): Promise<SafeResult<DatabaseTableStat[]>> {
  return safeCmd(() => commands.getDbStats());
}

/** Load recent persisted application log lines for the Debug page. */
export function fetchRecentLogs(limit = DEFAULT_LOG_LIMIT): Promise<SafeResult<string[]>> {
  return safeCmd(() => commands.getRecentLogs(limit));
}

export type { DatabaseTableStat };
