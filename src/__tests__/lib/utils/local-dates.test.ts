import { afterAll, afterEach, beforeAll, beforeEach, describe, expect, it, vi } from 'vitest';
import { getLocalTimeZone, resetLocalTimeZone, today } from '@internationalized/date';
import type { CollectionItemView, MaintenanceCardView } from '#lib/bindings.ts';
import { attentionItems } from '#lib/features/dashboard/home-items.ts';
import { groupMaintenance, isDue } from '#lib/features/maintenance/utils/maintenance-entries.ts';
import { getUrgencyLevel } from '#lib/features/maintenance/utils/urgency.ts';

const card = (nextMaintenanceDate: string) =>
  ({
    id: nextMaintenanceDate,
    ownedRollingStockId: nextMaintenanceDate,
    nextMaintenanceDate
  }) as MaintenanceCardView;

const preorder = (expectedDate: string) =>
  ({
    id: expectedDate,
    removedDate: null,
    rollingStocks: [],
    railwayModel: { description: expectedDate },
    purchaseInfo: {
      kind: 'preOrdered',
      data: {
        expectedDate,
        totalPrice: { amount: 100, currency: 'EUR' },
        deposit: { amount: 0, currency: 'EUR' }
      }
    }
  }) as unknown as CollectionItemView;

/** The local day is the 16th in both, while in UTC it is still the 15th or already the 17th */
describe.each([
  { timeZone: 'Europe/Rome', hour: 0, utcDay: '2026-06-15' },
  { timeZone: 'America/New_York', hour: 23, utcDay: '2026-06-17' }
])('the current day in $timeZone at $hour:30', ({ timeZone, hour, utcDay }) => {
  beforeAll(() => {
    vi.stubEnv('TZ', timeZone);
    resetLocalTimeZone();
  });

  beforeEach(() => {
    vi.useFakeTimers({ toFake: ['Date'] });
    vi.setSystemTime(new Date(2026, 5, 16, hour, 30));
  });

  afterEach(() => {
    vi.useRealTimers();
  });

  afterAll(() => {
    vi.unstubAllEnvs();
    resetLocalTimeZone();
  });

  it('is another day in UTC, or these tests would prove nothing', () => {
    expect(new Date().toISOString().slice(0, 10)).toBe(utcDay);
  });

  it('is the date that purchase forms start from', () => {
    expect(today(getLocalTimeZone()).toString()).toBe('2026-06-16');
  });

  it('makes a service due on its day, not one day off', () => {
    expect(isDue(card('2026-06-16'))).toBe(true);
    expect(isDue(card('2026-06-17'))).toBe(false);

    const groups = groupMaintenance(['2026-06-17', '2026-06-16', '2026-06-15'].map(card), []);
    expect(groups.due.map((entry) => entry.card.id)).toEqual(['2026-06-15', '2026-06-16']);
    expect(groups.upcoming.map((entry) => entry.card.id)).toEqual(['2026-06-17']);
  });

  it('makes a service overdue only from the next day', () => {
    expect(getUrgencyLevel('2026-06-15')).toBe('overdue');
    expect(getUrgencyLevel('2026-06-16')).toBe('warning');
    expect(getUrgencyLevel('2026-06-23')).toBe('warning');
    expect(getUrgencyLevel('2026-06-24')).toBe('normal');
  });

  it('makes a preorder late only from the next day, and announces it 30 days before', () => {
    const items = attentionItems(
      ['2026-06-15', '2026-06-16', '2026-07-16', '2026-07-17'].map(preorder),
      []
    );
    expect(items.map((item) => [item.date, item.kind === 'preorder' && item.isLate])).toEqual([
      ['2026-06-15', true],
      ['2026-06-16', false],
      ['2026-07-16', false]
    ]);
  });
});
