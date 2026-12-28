import { describe, expect, it, vi } from 'vitest';

vi.mock('#lib/paraglide/messages.js', () => ({
  error_required: () => 'Required',
  maintenance_add_event_type_required: () => 'Type required',
  maintenance_schedule_next_date_too_early: () => 'Too early',
  purchase_validation_future_date: () => 'In the future'
}));

import { maintenanceSchema } from '#lib/features/maintenance/schemas/maintenance-form.ts';

describe('maintenanceSchema', () => {
  it('accepts a complete valid maintenance event', () => {
    const result = maintenanceSchema.safeParse({
      selectedLocoId: 'rolling-stock-1',
      datePerformed: '2026-11-27',
      maintenanceType: 'CLEANING',
      notes: 'Lubricated axles',
      initialCondition: 'Good',
      nextMaintenanceDate: '2026-12-27'
    });

    expect(result.success).toBe(true);
  });

  it('requires a selected rolling stock', () => {
    for (const selectedLocoId of [null, '', '   ']) {
      const result = maintenanceSchema.safeParse({
        selectedLocoId,
        datePerformed: '2026-11-27',
        maintenanceType: 'LUBRICATION'
      });

      expect(result.success).toBe(false);
      if (!result.success) {
        expect(result.error.issues[0].message).toBe('Required');
      }
    }
  });

  it('requires a maintenance type', () => {
    for (const maintenanceType of [null, '', undefined]) {
      const result = maintenanceSchema.safeParse({
        selectedLocoId: 'rolling-stock-1',
        datePerformed: '2026-11-27',
        maintenanceType
      });

      expect(result.error?.issues.map(({ path }) => path[0])).toEqual(['maintenanceType']);
    }
  });

  it('requires a date even though optional fields have defaults', () => {
    const result = maintenanceSchema.safeParse({
      selectedLocoId: 'rolling-stock-1',
      datePerformed: '',
      maintenanceType: 'LUBRICATION'
    });

    expect(result.success).toBe(false);
  });

  it.each([
    ['2999-01-01', null, 'datePerformed', 'In the future'],
    ['2026-02-01', '2026-01-31', 'nextMaintenanceDate', 'Too early']
  ])('refuses a service of %s with the next on %s', (datePerformed, next, field, message) => {
    const { error } = maintenanceSchema.safeParse({
      selectedLocoId: 'rolling-stock-1',
      datePerformed,
      maintenanceType: 'LUBRICATION',
      nextMaintenanceDate: next
    });

    expect(error?.issues.map(({ path, message }) => [path[0], message])).toEqual([
      [field, message]
    ]);
  });

  it('defaults optional fields to null or empty strings', () => {
    const result = maintenanceSchema.parse({
      selectedLocoId: 'rolling-stock-1',
      datePerformed: '2026-11-27',
      maintenanceType: 'LUBRICATION'
    });

    expect(result).toEqual({
      selectedLocoId: 'rolling-stock-1',
      datePerformed: '2026-11-27',
      maintenanceType: 'LUBRICATION',
      notes: '',
      initialCondition: '',
      nextMaintenanceDate: null,
      spareProductId: '',
      sparePieces: null
    });
  });

  it('rejects non-string rolling-stock and date values', () => {
    expect(
      maintenanceSchema.safeParse({
        selectedLocoId: 42,
        datePerformed: '2026-11-27',
        maintenanceType: 'LUBRICATION'
      }).success
    ).toBe(false);
    expect(
      maintenanceSchema.safeParse({
        selectedLocoId: 'rolling-stock-1',
        datePerformed: 20261127,
        maintenanceType: 'LUBRICATION'
      }).success
    ).toBe(false);
  });

  it('preserves meaningful maintenance notes and next-date values', () => {
    const result = maintenanceSchema.parse({
      selectedLocoId: 'rolling-stock-1',
      datePerformed: '2026-11-27',
      maintenanceType: 'REPRESENTATIVE',
      notes: 'Changed carbon brushes',
      initialCondition: 'Intermittent',
      nextMaintenanceDate: '2027-01-15'
    });

    expect(result.notes).toBe('Changed carbon brushes');
    expect(result.initialCondition).toBe('Intermittent');
    expect(result.nextMaintenanceDate).toBe('2027-01-15');
  });
});
