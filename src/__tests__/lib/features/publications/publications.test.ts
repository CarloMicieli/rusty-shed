import { describe, expect, it } from 'vitest';
import type { PublicationView } from '#lib/bindings.ts';
import { toIsbn13 } from '#lib/features/publications/utils/isbn.ts';
import {
  groupBySeries,
  languageOptions,
  missingLabel,
  periodLabel,
  publicationTitle,
  searchPublications,
  sortPublications
} from '#lib/features/publications/utils/publications.ts';
import type { PublicationColumn } from '#lib/features/publications/utils/publications.ts';
import { makeBook, makeIssue, owned, wanted } from './fixtures';

const steam = makeBook('Steam', owned('2025-03-01'), { isbn: '9780306406157' });
const alps = makeBook('Alpine Lines', wanted, { authors: ['Käthe Müller'], publisher: 'Orell' });
const june = makeIssue(
  'iTreni',
  '9',
  { kind: 'month', year: 2025, month: 6 },
  owned('2025-06-01'),
  'ETR'
);
const summer = makeIssue(
  'iTreni',
  '10',
  { kind: 'monthRange', year: 2025, start: 7, end: 8 },
  null,
  'ETR'
);
const old = makeIssue('Voies', '125', { kind: 'year', year: 1999 }, wanted);
const all = [steam, old, summer, alps, june];

const titles = (views: PublicationView[]) =>
  views.map(({ publication }) => publicationTitle(publication));
const find = (query: string) => titles(searchPublications(all, query));

describe('searchPublications', () => {
  it.each([
    ['steam', ['Steam']],
    ['NOCK allan', ['Steam']],
    ['muller', ['Alpine Lines']],
    ['orell', ['Alpine Lines']],
    ['etr', ['iTreni no. 10', 'iTreni no. 9']],
    ['itreni 10', ['iTreni no. 10']],
    ['978-0-306-40615-7', ['Steam']],
    ['978-0-306', ['Steam']],
    ['0-306-40615-2', ['Steam']],
    ['nothing', []],
    ['  ', titles(all)]
  ])('finds "%s"', (query, expected) => {
    expect(find(query)).toEqual(expected);
  });
});

describe('sortPublications', () => {
  const sorted = (key: PublicationColumn, descending = false) =>
    titles(sortPublications(all, { key, descending }));

  it('sorts by title, with the issues of a magazine in order', () => {
    const expected = ['Alpine Lines', 'iTreni no. 9', 'iTreni no. 10', 'Steam', 'Voies no. 125'];
    expect(sorted('title')).toEqual(expected);
    expect(sorted('title', true)).toEqual(expected.toReversed());
  });

  it('sorts by period, with the books last in both directions', () => {
    const books = ['Alpine Lines', 'Steam'];
    const issues = ['Voies no. 125', 'iTreni no. 9', 'iTreni no. 10'];
    expect(sorted('period')).toEqual([...issues, ...books]);
    expect(sorted('period', true)).toEqual([...issues.toReversed(), ...books]);
  });

  it('sorts by publisher, with the magazines without one last', () => {
    const issues = ['iTreni no. 9', 'iTreni no. 10'];
    expect(sorted('publisher')).toEqual([...issues, 'Steam', 'Alpine Lines', 'Voies no. 125']);
    expect(sorted('publisher', true)).toEqual([
      'Alpine Lines',
      'Steam',
      ...issues,
      'Voies no. 125'
    ]);
  });

  it('sorts by type and by status, then by title', () => {
    const [alpine, nine, ten, steamTitle, voies] = sorted('title');
    expect(sorted('type')).toEqual([alpine, steamTitle, nine, ten, voies]);
    expect(sorted('status')).toEqual([nine, steamTitle, alpine, voies, ten]);
  });
});

describe('groupBySeries', () => {
  it('lists the magazines by name and the books last, without empty groups', () => {
    const series = ['Voies', 'iTreni', 'Unread'].map((name) => ({
      id: `trn:magazine-series:${name.toLowerCase()}`,
      name,
      publisher: null,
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
