import { describe, expect, it } from 'vitest';
import {
  acceptedFamily,
  matchDetails,
  placeSummary
} from '#lib/features/train-formations/utils/vehicle-match.ts';
import { makeCandidate, makeElement, makePrototype, noDetails } from '../fixtures';

const place = makeElement({
  match_rule: 'FAMILY',
  prototype: makePrototype({
    railwayCompanyName: 'FS',
    category: 'PASSENGER_CAR',
    seriesCode: 'UIC-X Tipo 1968',
    familyCode: 'UIC-X',
    rollingStockType: 'COMPARTMENT_COACH',
    serviceLevel: 'SECOND'
  })
});

describe('acceptedFamily', () => {
  it('is the family only when the place accepts it', () => {
    expect(acceptedFamily(place)).toBe('UIC-X');
    expect(acceptedFamily({ ...place, match_rule: 'PROTOTYPE' })).toBeNull();
  });
});

describe('matchDetails', () => {
  it('names the class that was expected and the one that is there', () => {
    const vehicle = makeCandidate(
      'first class',
      { outcome: 'SUBSTITUTE', closeness: 'FAMILY', different: ['SERVICE_LEVEL'] },
      { series_code: 'UIC-X Tipo 1982', service_level: 'FIRST' }
    );
    expect(matchDetails(place, vehicle)).toEqual([
      'Service Level: expected 2nd class, this is 1st class'
    ]);
  });

  it('names each difference, and the company when it is another one', () => {
    const vehicle = makeCandidate(
      'van',
      { outcome: 'SUBSTITUTE', closeness: 'OTHER', different: ['PROTOTYPE', 'TYPE'] },
      { series_code: 'Dms 905', railway_company_name: 'DB', rolling_stock_type: 'BAGGAGE_CAR' }
    );
    const type = 'Type: expected Compartment coach, this is Baggage car';
    expect(matchDetails({ ...place, match_rule: 'PROTOTYPE' }, vehicle)).toEqual([
      'Vehicle: expected UIC-X Tipo 1968 · FS, this is Dms 905 · DB',
      type
    ]);
    expect(matchDetails(place, vehicle)[0]).toBe(
      'Vehicle: expected UIC-X · FS, this is Dms 905 · DB'
    );
    expect(matchDetails(place, vehicle, 'PROTOTYPE')).toEqual([type]);
  });

  it('does not call missing data a difference', () => {
    const vehicle = makeCandidate(
      'no class',
      { outcome: 'UNKNOWN', unknown: ['SERVICE_LEVEL'] },
      { service_level: null }
    );
    expect(matchDetails(place, vehicle)).toEqual([
      'Service Level: expected 2nd class, not known for this model'
    ]);
  });

  it('names what the details of the place ask for', () => {
    const described = {
      ...place,
      details: {
        ...noDetails,
        service_level: 'FIRST',
        livery: 'Red and grey',
        road_number: '61 83'
      }
    } as const;
    const different = makeCandidate(
      'other',
      { outcome: 'SUBSTITUTE', different: ['SERVICE_LEVEL', 'LIVERY', 'ROAD_NUMBER'] },
      { livery: 'XMPR', road_number: '61 84' }
    );
    expect(matchDetails(described, different)).toEqual([
      'Service Level: expected 1st class, this is 2nd class',
      'Livery: expected Red and grey, this is XMPR',
      'Road Number: expected 61 83, this is 61 84'
    ]);
    expect(placeSummary(described)).toBe('1st class · Red and grey · 61 83');
    expect(placeSummary(place)).toBe('');
  });
});
