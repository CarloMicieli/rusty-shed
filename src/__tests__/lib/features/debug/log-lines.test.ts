import { describe, expect, it } from 'vitest';
import {
  logMatchesQuery,
  parseLogLine,
  parseLogLines
} from '#lib/features/debug/utils/log-lines.ts';

const LINE =
  '[2026-12-20][19:14:08][rusty_shed_lib::sellers::interface::command_handlers][INFO] Fetching all sellers';

describe('parseLogLine', () => {
  it('splits a log line into its parts and drops the crate prefix', () => {
    expect(parseLogLine(LINE, 3)).toEqual({
      id: 3,
      date: '2026-12-20',
      time: '19:14:08',
      target: 'rusty_shed_lib::sellers::interface::command_handlers',
      shortTarget: 'sellers::interface::command_handlers',
      level: 'info',
      message: 'Fetching all sellers',
      raw: LINE
    });
  });

  it('reads every level, ignoring case', () => {
    const level = (name: string) => parseLogLine(`[2026-12-20][19:14:08][a][${name}] x`).level;
    expect(['ERROR', 'WARN', 'Info', 'DEBUG', 'TRACE'].map(level)).toEqual([
      'error',
      'warn',
      'info',
      'debug',
      'trace'
    ]);
  });

  it('keeps a line in another format as unknown', () => {
    const entry = parseLogLine('something odd');
    expect(entry.level).toBe('unknown');
    expect(entry.date).toBeNull();
    expect(entry.message).toBe('something odd');
  });

  it('treats an unrecognised level as unknown', () => {
    expect(parseLogLine('[2026-12-20][19:14:08][a][FATAL] x').level).toBe('unknown');
  });
});

describe('parseLogLines', () => {
  it('appends continuation lines to the entry before them', () => {
    const entries = parseLogLines([LINE, '  at frame 1', '  at frame 2', LINE]);
    expect(entries).toHaveLength(2);
    expect(entries[0].message).toBe('Fetching all sellers\n  at frame 1\n  at frame 2');
    expect(entries.map((entry) => entry.id)).toEqual([0, 1]);
  });

  it('keeps a leading unrecognised line as its own entry', () => {
    expect(parseLogLines(['orphan', LINE]).map((entry) => entry.level)).toEqual([
      'unknown',
      'info'
    ]);
  });
});

describe('logMatchesQuery', () => {
  it('matches the target and message, case-insensitively', () => {
    const entry = parseLogLine(LINE);
    expect(logMatchesQuery(entry, '')).toBe(true);
    expect(logMatchesQuery(entry, 'fetching')).toBe(true);
    expect(logMatchesQuery(entry, 'sellers::interface')).toBe(true);
    expect(logMatchesQuery(entry, 'missing')).toBe(false);
  });
});
