import { describe, expect, it } from 'vitest';
import {
  publicationForm,
  publicationSchema,
  toOwnership,
  toPurchase,
  toPublicationArgs,
  type PublicationForm
} from '#lib/features/publications/schemas/publication-forms.ts';
import { makeBook, makeIssue } from './fixtures';

const book = publicationForm(makeBook('Steam'));
const issue = publicationForm(makeIssue('iTreni', '9', { kind: 'month', year: 2025, month: 6 }));

function failingPaths(input: PublicationForm): string[] {
  const result = publicationSchema().safeParse(input);
  return result.success ? [] : result.error.issues.map((one) => one.path.join('.'));
}

describe('publication form', () => {
  it('asks only for what the type needs', () => {
    const common = { language: 'en' };
    expect(failingPaths(publicationForm(null, common))).toEqual(['title', 'authors', 'publisher']);
    expect(failingPaths(publicationForm(null, { ...common, type: 'MAGAZINE' }))).toEqual([
      'seriesName',
      'number',
      'year',
      'month'
    ]);
    expect(failingPaths(publicationForm(null))).toContain('language');
  });

  it.each([
    ['isbn', { isbn: '123' }],
    ['pages', { pages: 0 }],
    ['pages', { pages: 1.5 }],
    ['authors', { authors: [' ', ''] }],
    ['coverPrice', { coverPrice: 0 }],
    ['publicationYear', { publicationYear: 98 }]
  ])('refuses a wrong %s', (field, change) => {
    expect(failingPaths({ ...book, ...change })).toEqual([field]);
  });

  it('checks the fields of the chosen kind of period', () => {
    const range = { ...issue, periodKind: 'monthRange' as const, month: '7' };
    expect(failingPaths({ ...range, endMonth: '' })).toEqual(['endMonth']);
    expect(failingPaths({ ...range, endMonth: '7' })).toEqual(['endMonth']);
    expect(failingPaths({ ...range, endMonth: '10' })).toEqual([]);
    expect(failingPaths({ ...issue, periodKind: 'quarter' })).toEqual(['quarter']);
    expect(failingPaths({ ...issue, periodKind: 'year', month: '' })).toEqual([]);
    expect(failingPaths({ ...issue, year: 25 })).toEqual(['year']);
  });

  it.each([
    { kind: 'month', year: 2025, month: 6 },
    { kind: 'monthRange', year: 2025, start: 7, end: 8 },
    { kind: 'quarter', year: 2025, quarter: 4 },
    { kind: 'year', year: 2025 }
  ] as const)('keeps a period of the kind $kind', (period) => {
    const form = publicationForm(makeIssue('iTreni', '9', period));
    expect(failingPaths(form)).toEqual([]);
    expect(toPublicationArgs(form).details).toEqual({
      type: 'MAGAZINE',
      seriesName: 'iTreni',
      publisher: null,
      number: '9',
      period
    });
  });

  it('leaves out blank texts of a book', () => {
    const args = toPublicationArgs({ ...book, title: ' Steam ', authors: ['A ', ''], isbn: ' ' });
    expect(args.details).toEqual({
      type: 'BOOK',
      title: 'Steam',
      authors: ['A'],
      publisher: 'Ian Allan',
      isbn: null,
      edition: null,
      publicationYear: null
    });
  });

  it('keeps the publisher of a magazine apart from the one of a book', () => {
    const view = makeIssue('iTreni', '9', { kind: 'year', year: 2025 }, null, 'ETR');
    const form = publicationForm(view);
    expect(toPublicationArgs(form).details).toMatchObject({ publisher: 'ETR' });
    expect(toPublicationArgs({ ...form, seriesPublisher: ' ' }).details).toMatchObject({
      publisher: null
    });
    expect(failingPaths({ ...form, seriesPublisher: '' })).toEqual([]);
  });

  it('keeps the year of a book', () => {
    const form = publicationForm(makeBook('Steam', null, { publicationYear: 1998 }));
    expect(failingPaths(form)).toEqual([]);
    expect(toPublicationArgs(form).details).toMatchObject({ publicationYear: 1998 });
  });

  it('keeps the cover price in its own currency, apart from what was paid', () => {
    const coverPrice = { amount: 2500, currency: 'GBP' as const };
    const form = publicationForm(makeBook('Steam', null, { coverPrice }));
    expect(toPublicationArgs(form).coverPrice).toEqual(coverPrice);
    expect(toPurchase({ ...form, acquiredAt: '2025-01-31' })).toBeNull();
    expect(toPublicationArgs({ ...form, coverPrice: null }).coverPrice).toBeNull();
  });

  it('keeps the description in every language, and drops the blank ones', () => {
    const form = publicationForm(
      makeBook('Steam', null, { descriptions: { en: 'Engines', it: 'Vaporiere' } })
    );
    expect(form.descriptions).toEqual({ en: 'Engines', it: 'Vaporiere', de: '', fr: '' });
    expect(toPublicationArgs(form).descriptions).toEqual({
      en: 'Engines',
      it: 'Vaporiere',
      de: null,
      fr: null
    });

    const descriptions = { en: ' ', it: null, de: ' Dampfloks ', fr: 'Vapeur' };
    expect(toPublicationArgs({ ...form, descriptions }).descriptions).toEqual({
      en: null,
      it: null,
      de: 'Dampfloks',
      fr: 'Vapeur'
    });
  });

  it('keeps the date only of what is owned', () => {
    const values = { acquiredAt: '2025-01-31', notes: ' Gift ' };
    expect(toOwnership({ status: 'OWNED', ...values })).toEqual({
      status: 'OWNED',
      acquiredAt: '2025-01-31',
      notes: 'Gift'
    });
    expect(toOwnership({ status: 'WANTED', ...values })?.acquiredAt).toBeNull();
    expect(toOwnership({ status: 'NONE', ...values })).toBeNull();
  });

  it('needs a price and a day for the purchase of what is owned', () => {
    const owned = { ...book, status: 'OWNED' as const, sellerId: 'trn:seller:shop' };
    expect(failingPaths(owned)).toEqual(['price', 'acquiredAt']);
    expect(failingPaths({ ...owned, status: 'WANTED' })).toEqual([]);
    expect(toPurchase({ ...owned, price: 900 })).toBeNull();

    const bought = { ...owned, price: 900, currency: 'USD' as const, acquiredAt: '2025-01-31' };
    expect(failingPaths(bought)).toEqual([]);
    expect(toPurchase(bought)).toEqual({
      price: { amount: 900, currency: 'USD' },
      sellerId: 'trn:seller:shop',
      purchaseDate: '2025-01-31'
    });
    expect(toPurchase({ ...bought, status: 'WANTED' })).toBeNull();
  });
});
