import { describe, expect, it } from 'vitest';
import { describeIssue } from '#lib/features/backup/import/utils/import-issues.ts';

describe('describeIssue', () => {
  it('names a part of a record, which the counts do not list', () => {
    expect(
      describeIssue({
        recordType: 'formationElements',
        record: 'IC 540 #3',
        reason: 'missingReference',
        detail: null
      })
    ).toEqual({
      message: 'Train formation vehicles: IC 540 #3',
      detail:
        'Left out: it refers to something that is neither in the archive nor in your collection'
    });
  });

  it('names a whole record like the counts do, and adds what the backend said', () => {
    expect(
      describeIssue({
        recordType: 'sellers',
        record: 'Model Shop',
        reason: 'invalidValue',
        detail: 'email'
      })
    ).toEqual({
      message: 'Sellers: Model Shop',
      detail: 'Left out: a value is not allowed (email)'
    });
  });

  it('tells that a place in a train was imported without its repeated vehicle', () => {
    expect(
      describeIssue({
        recordType: 'formationElements',
        record: 'IC 540: 3',
        reason: 'repeatedVehicle',
        detail: null
      }).detail
    ).toBe('Imported without its model, which already has another place in the same formation');
  });

  it.each([
    [
      'formationElements',
      'placeWithoutVehicle',
      "Imported without its model, which doesn't match any model in your collection"
    ],
    [
      'maintenanceCards',
      'unmatchedVehicle',
      'Left out: the article is already in your collection, but without this model'
    ],
    [
      'digitalRollingStocks',
      'vehicleKept',
      'Left out: this model is already in your collection and keeps the data it has there'
    ]
  ] as const)('explains what happened to %s: %s', (recordType, reason, detail) => {
    expect(describeIssue({ recordType, record: 'ACME 1', reason, detail: null }).detail).toBe(
      detail
    );
  });
});
