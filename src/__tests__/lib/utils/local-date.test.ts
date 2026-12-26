import { afterEach, describe, expect, it, vi } from 'vitest';
import { todayIsoDate, toIsoDate } from '#lib/utils/local-date.ts';

afterEach(() => {
  vi.useRealTimers();
  vi.unstubAllEnvs();
});

describe('todayIsoDate', () => {
  it.each([
    ['UTC', '2026-06-15T23:30:00Z', '2026-06-15'],
    ['Europe/Rome', '2026-06-15T22:30:00Z', '2026-06-16'],
    ['Europe/Rome', '2026-12-31T23:30:00Z', '2027-01-01'],
    ['America/Los_Angeles', '2026-06-16T01:00:00Z', '2026-06-15'],
    ['America/Los_Angeles', '2027-01-01T05:00:00Z', '2026-12-31']
  ])('gives the calendar day in %s at %s', (timeZone, instant, expected) => {
    vi.stubEnv('TZ', timeZone);
    vi.useFakeTimers({ toFake: ['Date'] });
    vi.setSystemTime(new Date(instant));

    expect(todayIsoDate()).toBe(expected);
  });
});

describe('toIsoDate', () => {
  it('pads the month and the day', () => {
    expect(toIsoDate(new Date(2026, 0, 5))).toBe('2026-01-05');
  });
});
