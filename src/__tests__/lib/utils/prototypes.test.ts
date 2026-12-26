import { describe, expect, it } from 'vitest';
import {
  filterLiveries,
  filterPrototypes,
  groupByCompany,
  hasServiceLevel,
  prototypeName
} from '#lib/utils/prototypes.ts';
import { isConflict } from '#lib/shared/services/index.ts';
import { coach, e646, e656, makeLivery } from '../features/prototypes/fixtures';

const all = [e646, coach, e656];
const ids = (items: { id: string }[]) => items.map(({ id }) => id);

describe('filterPrototypes', () => {
  it.each([
    ['E 646', [e646]],
    ['e646 first', [e646]],
    [' caimano ', [e656]],
    ['db', [coach]],
    ['nothing', []],
    ['', all]
  ])('searches the class, the series, the nickname and the company: "%s"', (query, expected) => {
    expect(ids(filterPrototypes(all, { query }))).toEqual(ids(expected));
  });

  it('filters by company and category', () => {
    expect(filterPrototypes(all, { companyId: coach.railwayCompanyId })).toEqual([coach]);
    expect(filterPrototypes(all, { category: 'LOCOMOTIVE' })).toEqual([e646, e656]);
  });
});

describe('filterLiveries', () => {
  it('ignores spaces, punctuation and accents', () => {
    const livery = makeLivery({ name: 'Livrée béton / gris' });
    expect(filterLiveries([livery], { query: 'beton-gris' })).toEqual([livery]);
    expect(filterLiveries([livery], { companyId: 'another' })).toEqual([]);
  });
});

describe('groupByCompany', () => {
  it('keeps the vehicles of a company together', () => {
    const groups = groupByCompany(all);
    expect(groups.map((group) => [group.companyName, ids(group.items)])).toEqual([
      ['FS', ids([e646, e656])],
      ['DB', ids([coach])]
    ]);
  });
});

describe('prototypes', () => {
  it('names the series when there is one', () => {
    expect(prototypeName(e646)).toBe('E.646 · First series');
    expect(prototypeName(e656)).toBe('E.656');
  });

  it('knows which vehicles have a class', () => {
    expect(hasServiceLevel('PASSENGER_CAR')).toBe(true);
    expect(hasServiceLevel('RAILCAR')).toBe(true);
    expect(hasServiceLevel('FREIGHT_CAR')).toBe(false);
    expect(hasServiceLevel(null)).toBe(false);
  });

  it('recognises a name that is taken', () => {
    expect(isConflict({ Conflict: { message: 'taken' } })).toBe(true);
    expect(isConflict(new Error('boom'))).toBe(false);
  });
});
