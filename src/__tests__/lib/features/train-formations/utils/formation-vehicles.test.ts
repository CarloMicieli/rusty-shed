import { afterEach, describe, expect, it } from 'vitest';
import type { DepotVehicle } from '#lib/features/depot/utils/depot-vehicles.ts';
import {
  assignableVehicles,
  formationMatches,
  moveItem,
  yearRange
} from '#lib/features/train-formations/utils/formation-vehicles.ts';
import { categoryName } from '#lib/features/train-formations/utils/category-name.ts';
import { overwriteGetLocale } from '#lib/paraglide/runtime.js';
import { makeCategory, makeDetail, makeElement, makePrototype, makeSummary } from '../fixtures';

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
  ])('series %s: %s', (seriesCode, title, same) => {
    const result = assignableVehicles(makePrototype({ seriesCode }), [vehicle(title)], []);
    expect(titles(same ? result.sameSeries : result.others)).toEqual([title]);
  });

  it('offers only the same kind, without the vehicles already in the train', () => {
    const result = assignableVehicles(
      makePrototype({ seriesCode: 'E.656' }),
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
    const railcar = makePrototype({ category: 'RAILCAR', seriesCode: 'ALe 601' });
    const result = assignableVehicles(
      railcar,
      [vehicle('ALe 601', 'railcarsAndMultipleUnits')],
      []
    );
    expect(titles(result.sameSeries)).toEqual(['ALe 601']);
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

describe('formationMatches', () => {
  afterEach(() => overwriteGetLocale(() => 'en'));

  it.each([
    [1971, 1979, '1971', true],
    [1971, 1979, '1975', true],
    [1971, 1979, ' 1979 ', true],
    [1971, 1979, '1980', false],
    [1971, 1979, '197', true],
    [1971, null, '1990', true],
    [1971, null, '1970', false],
    [null, 1979, '1960', true],
    [null, null, '1975', false]
  ])('%s to %s, searched for "%s"', (start_year, end_year, query, expected) => {
    expect(formationMatches(makeSummary({ name: 'TEE', start_year, end_year }), query)).toBe(
      expected
    );
  });

  it('finds a built-in category by the name it has on screen', () => {
    const freight = makeSummary({
      category: makeCategory({ id: 'trn:formation-category:freight', name: 'Freight' })
    });
    expect(formationMatches(freight, 'freight')).toBe(true);
    overwriteGetLocale(() => 'it');
    expect(formationMatches(freight, 'merci')).toBe(true);
    expect(formationMatches(freight, 'freight')).toBe(false);
  });
});

describe('categoryName', () => {
  afterEach(() => overwriteGetLocale(() => 'en'));

  it('translates the built-in categories only', () => {
    overwriteGetLocale(() => 'it');
    expect(categoryName({ id: 'trn:formation-category:regional', name: 'Regional' })).toBe(
      'Regionale'
    );
    expect(categoryName(makeCategory())).toBe('EuroCity');
    expect(categoryName({ id: 'mine', name: 'Regional' })).toBe('Regional');
  });
});
