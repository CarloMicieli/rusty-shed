import { afterEach, describe, expect, it } from 'vitest';
import type { DepotVehicle } from '#lib/features/depot/utils/depot-vehicles.ts';
import {
  candidateGroups,
  elementLivery,
  formationMatches,
  moveItem,
  nextEmptyPlace,
  routeLabel,
  yearRange
} from '#lib/features/train-formations/utils/formation-vehicles.ts';
import { categoryName } from '#lib/features/train-formations/utils/category-name.ts';
import { overwriteGetLocale } from '#lib/paraglide/runtime.js';
import {
  makeCandidate,
  makeCategory,
  makeDetail,
  makeElement,
  noDetails,
  makePrototype,
  makeSummary
} from '../fixtures';

const vehicle = (title: string, group: DepotVehicle['group'] = 'locomotives'): DepotVehicle => ({
  id: title,
  collectionItemId: `trn:collection-item:${title}`,
  railwayModelId: 'model',
  group,
  title,
  description: null,
  company: 'FS',
  livery: null,
  prototype: null,
  scale: 'H0',
  epoch: null,
  manufacturer: 'ACME',
  productCode: '60001',
  dccAddress: null,
  control: null
});

describe('elementLivery', () => {
  it('prefers the livery of the model to the one of the real vehicle', () => {
    const details = { ...noDetails, livery_id: 'trn:livery:fs-castano' };
    const model = (livery_id: string | null) =>
      ({ livery_id }) as ReturnType<typeof makeElement>['assigned_vehicle'];

    expect(elementLivery(makeElement({ details, assigned_vehicle: model('mine') }))).toBe('mine');
    expect(elementLivery(makeElement({ details, assigned_vehicle: model(null) }))).toBe(
      'trn:livery:fs-castano'
    );
    expect(elementLivery(makeElement({ details }))).toBe('trn:livery:fs-castano');
    expect(elementLivery(makeElement())).toBeNull();
  });
});

describe('candidateGroups', () => {
  it('puts the best matches first, without the vehicles already in the train', () => {
    const groups = candidateGroups(
      makeElement(),
      [
        makeCandidate('E.636.1', { closeness: 'OTHER' }),
        makeCandidate('E.656.10', { closeness: 'FAMILY_AND_TYPE' }),
        makeCandidate('E.656.9', { closeness: 'FAMILY_AND_TYPE' }),
        makeCandidate('E.656.401'),
        makeCandidate('E.656.402'),
        makeCandidate('E.656.300', { closeness: 'FAMILY' }),
        makeCandidate('not in the depot')
      ],
      ['E.636.1', 'E.656.10', 'E.656.9', 'E.656.401', 'E.656.402', 'E.656.300'].map((title) =>
        vehicle(title)
      ),
      [makeElement({ owned_rolling_stock_id: 'E.656.402' })]
    );
    expect(groups.map(({ id, items }) => [id, items.map((item) => item.vehicle.title)])).toEqual([
      ['PROTOTYPE', ['E.656.401']],
      ['FAMILY_AND_TYPE', ['E.656.9', 'E.656.10']],
      ['FAMILY', ['E.656.300']],
      ['OTHER', ['E.636.1']]
    ]);
  });

  it('puts the wagons after all the coaches in the place of a coach', () => {
    const other = { closeness: 'OTHER', outcome: 'SUBSTITUTE' } as const;
    const titles = (category: 'PASSENGER_CAR' | 'FREIGHT_CAR') =>
      candidateGroups(
        makeElement({ prototype: makePrototype({ category }) }),
        [
          makeCandidate('A wagon', other, { category: 'FREIGHT_CAR' }),
          makeCandidate('B coach', other),
          makeCandidate('C wagon', other, { category: 'FREIGHT_CAR' }),
          makeCandidate('D coach', other)
        ],
        ['D coach', 'C wagon', 'B coach', 'A wagon'].map((title) => vehicle(title)),
        []
      ).map(({ items }) => items.map((item) => item.vehicle.title));
    expect(titles('PASSENGER_CAR')).toEqual([['B coach', 'D coach', 'A wagon', 'C wagon']]);
    expect(titles('FREIGHT_CAR')).toEqual([['A wagon', 'B coach', 'C wagon', 'D coach']]);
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

describe('routeLabel', () => {
  it.each([
    [null, null, null, ''],
    [null, null, 'TEE 57', 'TEE 57'],
    ['Milano', 'Zürich', 'TEE 57', 'TEE 57 · Milano → Zürich'],
    ['Milano', null, null, 'Milano →'],
    [null, 'Zürich', null, '→ Zürich']
  ])('from %s to %s as %s', (origin, destination, train_number, expected) => {
    expect(routeLabel({ origin, destination, train_number })).toBe(expected);
  });
});

describe('nextEmptyPlace', () => {
  const place = (id: string, hasModel: boolean) =>
    makeElement({
      id,
      assigned_vehicle: hasModel
        ? {
            collection_item_id: 'item',
            railway_model_id: 'model',
            series_code: null,
            road_number: null,
            livery: null,
            epoch: 'IV',
            ...makeCandidate(id)
          }
        : null
    });
  const train = [place('a', false), place('b', true), place('c', false), place('d', true)];

  it.each([
    ['a', 'c'],
    ['b', 'c'],
    ['c', 'a'],
    ['d', 'a']
  ])('after %s is %s', (current, next) => {
    expect(nextEmptyPlace(train, current)?.id).toBe(next);
  });

  it('is never the current one', () => {
    expect(nextEmptyPlace(train.slice(0, 2), 'a')).toBeNull();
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

  it('finds a train by its number and by where it ran', () => {
    const route = { origin: 'Milano', destination: 'Zürich', train_number: 'TEE 57' };
    const train = makeSummary({ route });
    for (const query of ['milano', 'zürich', 'tee 57']) {
      expect(formationMatches(train, query)).toBe(true);
    }
    expect(formationMatches(train, 'Basel')).toBe(false);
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
