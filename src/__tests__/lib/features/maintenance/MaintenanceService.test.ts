import { beforeEach, describe, expect, it, vi } from 'vitest';

const invoke = vi.hoisted(() => vi.fn());
vi.mock('@tauri-apps/api/core', () => ({ invoke }));

import type { AddMaintenanceArgs, LogMaintenanceArgs } from '#lib/bindings.ts';
import * as service from '#lib/features/maintenance/services/MaintenanceService.ts';

const event: AddMaintenanceArgs = {
  maintenanceCardId: 'mc-99',
  datePerformed: '2026-02-15',
  maintenanceType: null,
  notes: null,
  nextMaintenanceDate: null
};
const log: LogMaintenanceArgs = {
  ownedRollingStockId: 'rs-42',
  datePerformed: '2026-02-15',
  maintenanceType: 'WHEEL_CLEANING',
  notes: 'Lubricated axles',
  nextMaintenanceDate: null,
  sparePart: null
};

type Call = [string, () => Promise<unknown>, string, unknown];
const calls: Call[] = [
  ['getCards', () => service.getCards(), 'get_maintenance_cards', undefined],
  ['getCard', () => service.getCard('mc-1'), 'get_maintenance_card', { cardId: 'mc-1' }],
  [
    'createCard',
    () => service.createCard('rs-42'),
    'add_maintenance_card',
    { ownedRollingStockId: 'rs-42' }
  ],
  ['addEvent', () => service.addEvent(event), 'add_maintenance_event', { input: event }],
  ['deleteEvent', () => service.deleteEvent('e1'), 'delete_maintenance_event', { eventId: 'e1' }],
  ['logMaintenance', () => service.logMaintenance(log), 'log_maintenance', { input: log }],
  ['getSpareProducts', () => service.getSpareProducts(), 'get_spare_products', undefined]
];

describe('MaintenanceService', () => {
  beforeEach(() => {
    invoke.mockReset();
  });

  it.each(calls)('%s calls its command and returns the answer', async (_, run, command, args) => {
    invoke.mockResolvedValue('answer');
    expect(await run()).toEqual({ ok: true, data: 'answer' });
    expect(invoke.mock.calls.map((call) => call.slice(0, 2))).toEqual([[command, args]]);
  });

  it.each(calls)('%s returns a failure instead of throwing it', async (_, run) => {
    invoke.mockRejectedValue({ DatabaseError: { message: 'locked', error_id: 'e1' } });
    expect(await run()).toMatchObject({
      ok: false,
      error: { kind: 'database', message: 'locked' }
    });
  });

  it('reads the models with every card for the form of a service', async () => {
    invoke.mockImplementation(async (command: string) =>
      command === 'get_collection' ? { items: ['item'] } : ['card']
    );
    expect(await service.getServiceFormData()).toEqual({
      ok: true,
      data: { items: ['item'], cards: ['card'] }
    });
  });

  it('needs both the models and the cards', async () => {
    invoke.mockImplementation(async (command: string) => {
      if (command === 'get_collection') return { items: [] };
      throw new Error('locked');
    });
    expect(await service.getServiceFormData()).toMatchObject({ ok: false });
  });
});
