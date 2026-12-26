import { describe, expect, it } from 'vitest';
import type { PublicationView } from '#lib/bindings.ts';
import { toIsbn13 } from '#lib/features/publications/utils/isbn.ts';
import {
  filterPublications,
  groupBySeries,
  languageOptions,
  missingLabel,
  periodLabel,
  publicationTitle,
  sortPublications
} from '#lib/features/publications/utils/publications.ts';
import { makeBook, makeIssue, owned, wanted } from './fixtures';

const steam = makeBook('Steam', owned('2025-03-01'), { isbn: '9780306406157' });
const alps = makeBook('Alpine Lines', wanted, { authors: ['Käthe Müller'], publisher: 'Orell' });
const june = makeIssue('iTreni', '9', { kind: 'month', year: 2025, month: 6 }, owned('2025-06-01'));
const summer = makeIssue('iTreni', '10', { kind: 'monthRange', year: 2025, start: 7, end: 8 });
const old = makeIssue('Voies', '125', { kind: 'year', year: 1999 }, wanted);
const all = [steam, old, summer, alps, june];

const titles = (views: PublicationView[]) =>
  views.map(({ publication }) => publicationTitle(publication));
const find = (query: string) =>
  titles(filterPublications(all, { query, type: 'ALL', status: 'ALL' }));

describe('filterPublications', () => {
  it.each([
    ['steam', ['Steam']],
    ['NOCK allan', ['Steam']],
    ['muller', ['Alpine Lines']],
    ['orell', ['Alpine Lines']],
    ['itreni 10', ['iTreni no. 10']],
    ['978-0-306-40615-7', ['Steam']],
    ['978-0-306', ['Steam']],
    ['0-306-40615-2', ['Steam']],
    ['nothing', []],
    ['  ', titles(all)]
  ])('finds "%s"', (query, expected) => {
    expect(find(query)).toEqual(expected);
  });

  it('combines the type, the status and the search', () => {
    const filter = (type: 'ALL' | 'BOOK' | 'MAGAZINE', status: 'OWNED' | 'WANTED' | 'NONE') =>
      titles(filterPublications(all, { query: '', type, status }));
    expect(filter('BOOK', 'WANTED')).toEqual(['Alpine Lines']);
    expect(filter('MAGAZINE', 'OWNED')).toEqual(['iTreni no. 9']);
    expect(filter('ALL', 'NONE')).toEqual(['iTreni no. 10']);
    expect(
      filterPublications(all, { query: 'steam', type: 'MAGAZINE', status: 'ALL' })
    ).toHaveLength(0);
  });
});

describe('sortPublications', () => {
  it.each([
    ['TITLE', ['Alpine Lines', 'iTreni no. 9', 'iTreni no. 10', 'Steam', 'Voies no. 125']],
    ['NEWEST', ['iTreni no. 10', 'iTreni no. 9', 'Voies no. 125', 'Alpine Lines', 'Steam']],
    ['OLDEST', ['Voies no. 125', 'iTreni no. 9', 'iTreni no. 10', 'Alpine Lines', 'Steam']],
    ['ACQUIRED', ['iTreni no. 9', 'Steam', 'Alpine Lines', 'iTreni no. 10', 'Voies no. 125']]
  ] as const)('sorts by %s', (sort, expected) => {
    expect(titles(sortPublications(all, sort, 'en'))).toEqual(expected);
  });
});

describe('groupBySeries', () => {
  it('lists the magazines by name and the books last, without empty groups', () => {
    const series = ['Voies', 'iTreni', 'Unread'].map((name) => ({
      id: `trn:magazine-series:${name.toLowerCase()}`,
      name,
      missing: []
    }));
    const groups = groupBySeries(all, series, 'en');
    expect(groups.map(({ series, items }) => [series?.name, titles(items)])).toEqual([
      ['iTreni', ['iTreni no. 10', 'iTreni no. 9']],
      ['Voies', ['Voies no. 125']],
      [undefined, ['Steam', 'Alpine Lines']]
    ]);
  });
});

describe('labels', () => {
  it('writes the period in the language of the user', () => {
    expect(periodLabel({ kind: 'month', year: 2025, month: 1 }, 'it')).toBe('gennaio 2025');
    expect(periodLabel({ kind: 'monthRange', year: 2025, start: 7, end: 8 }, 'en')).toMatch(
      /^July\s–\sAugust 2025$/
    );
    expect(periodLabel({ kind: 'quarter', year: 2025, quarter: 2 }, 'en')).toBe('Q2 2025');
    expect(periodLabel({ kind: 'year', year: 1999 }, 'en')).toBe('1999');
  });

  it('names special issues without the abbreviation of number', () => {
    const special = makeIssue('iTreni', 'Speciale', { kind: 'year', year: 2025 });
    expect(publicationTitle(special.publication)).toBe('iTreni Speciale');
  });

  it('writes gaps as a number or a range', () => {
    expect(missingLabel({ from: 101, to: 101, year: null })).toBe('101');
    expect(missingLabel({ from: 2, to: 4, year: 2025 })).toBe('2–4 (2025)');
  });

  it('names every language', () => {
    const languages = languageOptions('en');
    expect(languages).toHaveLength(183);
    expect(languages).toContainEqual({ value: 'es', label: 'Spanish' });
  });
});

describe('toIsbn13', () => {
  it.each(['978-0-306-40615-7', '9780306406157', '0-306-40615-2'])('accepts %s', (isbn) => {
    expect(toIsbn13(isbn)).toBe('9780306406157');
  });

  it('accepts X as the last digit', () => {
    expect(toIsbn13('0 8044 2957 x')).toBe('9780804429573');
  });

  it.each(['', '9780306406158', '0306406153', '4006381333931', '03064X6152', '97803064O6157'])(
    'refuses "%s"',
    (isbn) => {
      expect(toIsbn13(isbn)).toBeNull();
    }
  );
});
