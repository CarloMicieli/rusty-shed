import { SvelteSet } from 'svelte/reactivity';
import type { DatabaseTableStat } from '#lib/bindings.ts';
import { fetchDbStats, fetchRecentLogs } from '#lib/services/debug.ts';
import { getErrorMessage } from '#lib/shared/domain/index.ts';
import { logged } from '#lib/shared/services/index.ts';
import { sortDbStats, summarizeDbStats, type DbSort, type DbSortKey } from './utils/db-stats';
import {
  LOG_LEVELS,
  logMatchesQuery,
  parseLogLines,
  type LogEntry,
  type LogLevel
} from './utils/log-lines';

export class DebugState {
  #stats = $state.raw<DatabaseTableStat[]>([]);
  #statsLoading = $state(true);
  #statsError = $state<string | null>(null);
  #logs = $state.raw<LogEntry[]>([]);
  #logsLoading = $state(true);
  #logsError = $state<string | null>(null);
  #query = $state('');
  #sort = $state.raw<DbSort>({ key: 'size', descending: true });
  // Empty means every level
  #levels = new SvelteSet<LogLevel>();

  summary = $derived(summarizeDbStats(this.#stats));
  sortedStats = $derived(sortDbStats(this.#stats, this.#sort));

  /** The levels found in the log, with how many lines match the search for each */
  levelOptions = $derived.by(() => {
    const query = this.#query.trim().toLowerCase();
    const matching = this.#logs.filter((entry) => logMatchesQuery(entry, query));
    return LOG_LEVELS.filter((level) => this.#logs.some((entry) => entry.level === level)).map(
      (level) => ({
        level,
        count: matching.filter((entry) => entry.level === level).length,
        selected: this.#levels.has(level)
      })
    );
  });

  /** Matching log entries, newest first */
  filteredLogs = $derived.by(() => {
    const query = this.#query.trim().toLowerCase();
    return this.#logs
      .filter(
        (entry) =>
          (this.#levels.size === 0 || this.#levels.has(entry.level)) &&
          logMatchesQuery(entry, query)
      )
      .reverse();
  });

  get stats() {
    return this.#stats;
  }

  get statsLoading() {
    return this.#statsLoading;
  }

  get statsError() {
    return this.#statsError;
  }

  get logs() {
    return this.#logs;
  }

  get logsLoading() {
    return this.#logsLoading;
  }

  get logsError() {
    return this.#logsError;
  }

  get query() {
    return this.#query;
  }

  get sort() {
    return this.#sort;
  }

  get hasFilters() {
    return this.#levels.size > 0 || this.#query.trim() !== '';
  }

  async load() {
    await Promise.all([this.loadStats(), this.loadLogs()]);
  }

  async loadStats() {
    this.#statsLoading = true;
    const result = await logged('[Debug] Failed to read the size of the tables', fetchDbStats());
    if (result.ok) {
      this.#stats = result.data;
      this.#statsError = null;
    } else {
      this.#statsError = getErrorMessage(result.error);
    }
    this.#statsLoading = false;
  }

  async loadLogs() {
    this.#logsLoading = true;
    const result = await logged('[Debug] Failed to read the log', fetchRecentLogs());
    if (result.ok) {
      this.#logs = parseLogLines(result.data);
      this.#logsError = null;
    } else {
      this.#logsError = getErrorMessage(result.error);
    }
    this.#logsLoading = false;
  }

  setQuery(query: string) {
    this.#query = query;
  }

  toggleLevel(level: LogLevel) {
    if (!this.#levels.delete(level)) {
      this.#levels.add(level);
    }
  }

  clearFilters() {
    this.#query = '';
    this.#levels.clear();
  }

  toggleSort(key: DbSortKey) {
    this.#sort =
      this.#sort.key === key
        ? { key, descending: !this.#sort.descending }
        : { key, descending: key !== 'name' };
  }
}
