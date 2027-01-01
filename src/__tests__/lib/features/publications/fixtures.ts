import type {
  LocalizedField,
  MonetaryAmount,
  Ownership,
  PublicationPeriod,
  PublicationView
} from '#lib/bindings.ts';

export function owned(acquiredAt: string | null = null, notes: string | null = null): Ownership {
  return { status: 'OWNED', acquiredAt, notes };
}

export const wanted: Ownership = { status: 'WANTED', acquiredAt: null, notes: null };

export function makeBook(
  title: string,
  ownership: Ownership | null = null,
  overrides: {
    authors?: string[];
    publisher?: string;
    isbn?: string | null;
    publicationYear?: number;
    coverPrice?: MonetaryAmount;
    description?: LocalizedField;
  } = {}
): PublicationView {
  return {
    publication: {
      id: `trn:publication:${title.toLowerCase().replaceAll(' ', '-')}`,
      language: 'en',
      pages: 200,
      coverPrice: overrides.coverPrice ?? null,
      details: {
        type: 'BOOK',
        title,
        authors: overrides.authors ?? ['O. S. Nock'],
        publisher: overrides.publisher ?? 'Ian Allan',
        isbn: overrides.isbn ?? null,
        edition: null,
        publicationYear: overrides.publicationYear ?? null
      }
    },
    description: overrides.description ?? null,
    ownership,
    purchase: null
  };
}

export function makeIssue(
  series: string,
  number: string,
  period: PublicationPeriod,
  ownership: Ownership | null = null,
  publisher: string | null = null
): PublicationView {
  const slug = series.toLowerCase().replaceAll(' ', '-');
  return {
    publication: {
      id: `trn:publication:${slug}-issue-${number}`,
      language: 'it',
      pages: null,
      coverPrice: null,
      details: {
        type: 'MAGAZINE',
        series: { id: `trn:magazine-series:${slug}`, name: series, publisher },
        number,
        period
      }
    },
    description: null,
    ownership,
    purchase: null
  };
}
