import { describe, expect, it } from 'vitest';
import type { DepotVehicle } from '$lib/features/depot/utils/depot-vehicles';
import {
  assignableVehicles,
  filterPrototypes,
  moveItem,
  yearRange
} from '$lib/features/train-formations/utils/formation-vehicles';
import { makeDetail, makeElement, makePrototype, makePrototypeGroup } from '../fixtures';

const vehicle = (title: string, group: DepotVehicle['group'] = 'locomotives'): DepotVehicle => ({
  id: title,
  collectionItemId: `trn:collection-item:${title}`,
  railwayModelId: 'model',
  group,
  title,
  description: null,
  company: 'FS',
  livery: null,
  epoch: null,
  manufacturer: 'ACME',
  productCode: '60001',
  dccAddress: null,
  control: null
});

describe('assignableVehicles', () => {
  const titles = (vehicles: DepotVehicle[]) => vehicles.map((other) => other.title);

  it.each([
    ['D.445', 'D445 1032', true],
    ['E.444', 'E.444.005', true],
    ['E.444', 'E.444R 071', true],
    ['E.444', 'E.4440', false],
    ['Re 4/4 II', 'Re 4/4 II 11108', true],
    ['ALn 56 (Fiat)', 'ALn 56.1234', true],
    ['E.646', 'E.645 016', false]
  ])('series %s: %s', (series_code, title, same) => {
    const result = assignableVehicles(makePrototype({ series_code }), [vehicle(title)], []);
    expect(titles(same ? result.sameSeries : result.others)).toEqual([title]);
  });

  it('offers only the same kind, without the vehicles already in the train', () => {
    const result = assignableVehicles(
      makePrototype({ series_code: 'E.656' }),
      [
        vehicle('E.656.10'),
        vehicle('E.656.9'),
        vehicle('E.656.1'),
        vehicle('UIC-X', 'passengerCars')
      ],
      [makeElement({ owned_rolling_stock_id: 'E.656.1' })]
    );
    expect(titles(result.sameSeries)).toEqual(['E.656.9', 'E.656.10']);
    expect(result.others).toEqual([]);
  });

  it('takes railcars and multiple units for each other', () => {
    const railcar = makePrototype({ specification_type: 'RAILCAR', series_code: 'ALe 601' });
    const result = assignableVehicles(
      railcar,
      [vehicle('ALe 601', 'railcarsAndMultipleUnits')],
      []
    );
    expect(titles(result.sameSeries)).toEqual(['ALe 601']);
  });
});

describe('filterPrototypes', () => {
  const groups = [
    makePrototypeGroup({
      company_name: 'FS',
      prototypes: [
        makePrototype({ id: 'loco', series_code: 'D.143', friendly_name: 'Truman' }),
        makePrototype({ id: 'car', series_code: 'UIC-X', specification_type: 'PASSENGER_CAR' })
      ]
    })
  ];
  const ids = (query: string, kind: Parameters<typeof filterPrototypes>[2] = null) =>
    filterPrototypes(groups, query, kind).flatMap((group) => group.prototypes.map(({ id }) => id));

  it('searches the series, the name and the company', () => {
    expect(ids('uic')).toEqual(['car']);
    expect(ids(' truman ')).toEqual(['loco']);
    expect(ids('fs')).toEqual(['loco', 'car']);
    expect(filterPrototypes(groups, 'nothing', null)).toEqual([]);
  });

  it('filters by kind', () => {
    expect(ids('', 'PASSENGER_CAR')).toEqual(['car']);
  });
});

describe('yearRange', () => {
  it.each([
    [1971, 1979, '1971–1979'],
    [1971, null, '1971–'],
    [null, 1979, '–1979'],
    [1971, 1971, '1971'],
    [null, null, null]
  ])('%s to %s', (start_year, end_year, expected) => {
    expect(yearRange(makeDetail({ start_year, end_year }))).toBe(expected);
  });
});

describe('moveItem', () => {
  it('moves an item without changing the original', () => {
    const items = ['a', 'b', 'c'];
    expect(moveItem(items, 2, 0)).toEqual(['c', 'a', 'b']);
    expect(moveItem(items, 0, 1)).toEqual(['b', 'a', 'c']);
    expect(items).toEqual(['a', 'b', 'c']);
  });
});
