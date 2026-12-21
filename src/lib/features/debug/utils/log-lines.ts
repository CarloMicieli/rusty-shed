export const LOG_LEVELS = ['error', 'warn', 'info', 'debug', 'trace', 'unknown'] as const;

export type LogLevel = (typeof LOG_LEVELS)[number];

export interface LogEntry {
  /** Position in the file, so entries keep a stable identity */
  id: number;
  date: string | null;
  time: string | null;
  target: string | null;
  /** The module path without the crate prefix */
  shortTarget: string | null;
  level: LogLevel;
  message: string;
  raw: string;
}

// [2026-12-20][19:14:08][rusty_shed_lib::sellers::command_handlers][INFO] message
const LOG_LINE =
  /^\[(\d{4}-\d{2}-\d{2})\]\[(\d{2}:\d{2}:\d{2})\]\[([^\]]*)\]\[([A-Za-z]+)\]\s?(.*)$/s;
const CRATE_PREFIX = 'rusty_shed_lib::';

function toLevel(value: string): LogLevel {
  const level = value.toLowerCase();
  return (LOG_LEVELS as readonly string[]).includes(level) && level !== 'unknown'
    ? (level as LogLevel)
    : 'unknown';
}

/** Parse one line of the application log. Lines in another format keep their raw text. */
export function parseLogLine(line: string, id = 0): LogEntry {
  const match = LOG_LINE.exec(line);
  if (!match) {
    return {
      id,
      date: null,
      time: null,
      target: null,
      shortTarget: null,
      level: 'unknown',
      message: line,
      raw: line
    };
  }

  const [, date, time, target, level, message] = match;
  return {
    id,
    date,
    time,
    target,
    shortTarget: target.startsWith(CRATE_PREFIX) ? target.slice(CRATE_PREFIX.length) : target,
    level: toLevel(level),
    message,
    raw: line
  };
}

/**
 * Parse the log lines, oldest first. A line that is not in the log format continues the
 * entry before it (stack traces and multi-line messages), so it is appended to that message.
 */
export function parseLogLines(lines: readonly string[]): LogEntry[] {
  const entries: LogEntry[] = [];
  for (const line of lines) {
    const entry = parseLogLine(line, entries.length);
    const previous = entries.at(-1);
    if (entry.level === 'unknown' && entry.date === null && previous) {
      previous.message += `\n${line}`;
      previous.raw += `\n${line}`;
    } else {
      entries.push(entry);
    }
  }
  return entries;
}

/** Whether an entry contains the (already lower-cased) search text */
export function logMatchesQuery(entry: LogEntry, query: string): boolean {
  return query === '' || entry.raw.toLowerCase().includes(query);
}
