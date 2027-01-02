import { z } from 'zod';
import type {
  LocalizedText,
  Ownership,
  PublicationArgs,
  PublicationPeriod,
  PublicationPurchase,
  PublicationView
} from '#lib/bindings.ts';
import { toIsbn13 } from '../utils/isbn';
import * as m from '#lib/paraglide/messages.js';
import { currencySchema, purchaseDateSchema } from '#lib/schemas/common.ts';
import { localizedText } from '#lib/utils/localized-text.ts';
import { preferredCurrency } from '#lib/utils/preferred-currency.ts';

const MAX_PAGES = 2_147_483_647;

/** Built when a form is created: its messages follow the language in use. */
export function publicationSchema() {
  return z
    .object({
      type: z.enum(['BOOK', 'MAGAZINE']),
      language: z.string().min(1, m.publications_validation_language()),
      pages: z.number().nullable().default(null),
      /** The price printed on it, in minor units */
      coverPrice: z.number().nullable().default(null),
      coverCurrency: currencySchema,
      /** The description in every language; a blank text removes that language */
      descriptions: z.object({
        en: z.string().nullable(),
        it: z.string().nullable(),
        de: z.string().nullable(),
        fr: z.string().nullable()
      }),
      title: z.string(),
      authors: z.array(z.string()),
      publisher: z.string(),
      isbn: z.string(),
      edition: z.string(),
      /** Of a book; an issue has it in its period */
      publicationYear: z.number().nullable().default(null),
      seriesName: z.string(),
      /** Of the magazine, and so of all its issues */
      seriesPublisher: z.string(),
      number: z.string(),
      periodKind: z.enum(['month', 'monthRange', 'quarter', 'year']),
      year: z.number().nullable().default(null),
      /** Months and quarters are the values of select fields */
      month: z.string(),
      endMonth: z.string(),
      quarter: z.string(),
      /** Used for new publications only */
      status: z.enum(['OWNED', 'WANTED', 'NONE']),
      acquiredAt: z.string().nullable().default(null),
      notes: z.string(),
      /** What was paid for an owned one, in minor units. It has no purchase without a price. */
      price: z.number().nullable().default(null),
      currency: currencySchema,
      sellerId: z.string()
    })
    .superRefine((form, context) => {
      const check = (valid: boolean, field: keyof typeof form, message: string) => {
        if (!valid) context.addIssue({ code: 'custom', path: [field], message });
      };
      const isWhole = (value: number | null, min: number, max: number) =>
        value !== null && Number.isInteger(value) && value >= min && value <= max;

      const isYear = (value: number | null) => isWhole(value, 1800, 9999);

      check(
        form.pages === null || isWhole(form.pages, 1, MAX_PAGES),
        'pages',
        m.publications_validation_pages()
      );
      check(
        form.coverPrice === null || form.coverPrice > 0,
        'coverPrice',
        m.publications_validation_cover_price()
      );
      // Without a price there is nowhere to keep the seller
      if (form.status === 'OWNED' && (form.price !== null || form.sellerId)) {
        const purchase = publicationPurchaseSchema().safeParse({
          price: form.price,
          purchaseDate: form.acquiredAt ?? ''
        });
        for (const { path, message } of purchase.error?.issues ?? []) {
          check(false, path[0] === 'price' ? 'price' : 'acquiredAt', message);
        }
      }
      if (form.type === 'BOOK') {
        check(form.title.trim() !== '', 'title', m.publications_validation_title());
        check(
          form.authors.some((author) => author.trim()),
          'authors',
          m.publications_validation_author()
        );
        check(form.publisher.trim() !== '', 'publisher', m.publications_validation_publisher());
        check(
          form.isbn.trim() === '' || toIsbn13(form.isbn) !== null,
          'isbn',
          m.publications_validation_isbn()
        );
        check(
          form.publicationYear === null || isYear(form.publicationYear),
          'publicationYear',
          m.publications_validation_year()
        );
        return;
      }
      check(form.seriesName.trim() !== '', 'seriesName', m.publications_validation_magazine());
      check(form.number.trim() !== '', 'number', m.publications_validation_number());
      check(isYear(form.year), 'year', m.publications_validation_year());
      if (form.periodKind === 'month' || form.periodKind === 'monthRange') {
        check(form.month !== '', 'month', m.publications_validation_month());
      }
      if (form.periodKind === 'monthRange') {
        check(
          Number(form.endMonth) > Number(form.month),
          'endMonth',
          m.publications_validation_end_month()
        );
      }
      if (form.periodKind === 'quarter') {
        check(form.quarter !== '', 'quarter', m.publications_validation_quarter());
      }
    });
}

export type PublicationForm = z.infer<ReturnType<typeof publicationSchema>>;

function periodFields(period: PublicationPeriod): Partial<PublicationForm> {
  const { kind, year } = period;
  switch (kind) {
    case 'month':
      return { periodKind: kind, year, month: String(period.month) };
    case 'monthRange':
      return {
        periodKind: kind,
        year,
        month: String(period.start),
        endMonth: String(period.end)
      };
    case 'quarter':
      return { periodKind: kind, year, quarter: String(period.quarter) };
    case 'year':
      return { periodKind: kind, year };
  }
}

/** Empty texts rather than null, so that typing and erasing leaves the form unchanged */
function descriptionFields(text?: LocalizedText): PublicationForm['descriptions'] {
  const { en, it, de, fr } = localizedText(text);
  return { en: en ?? '', it: it ?? '', de: de ?? '', fr: fr ?? '' };
}

function trimmedTexts({ en, it, de, fr }: PublicationForm['descriptions']) {
  const trimmed = (text: string | null) => text?.trim() || null;
  return { en: trimmed(en), it: trimmed(it), de: trimmed(de), fr: trimmed(fr) };
}

/** @param defaults What a new publication starts with */
export function publicationForm(
  view: PublicationView | null,
  defaults: Partial<PublicationForm> = {}
): PublicationForm {
  const empty: PublicationForm = {
    type: 'BOOK',
    language: '',
    pages: null,
    coverPrice: null,
    coverCurrency: preferredCurrency(),
    descriptions: descriptionFields(),
    title: '',
    authors: [''],
    publisher: '',
    isbn: '',
    edition: '',
    publicationYear: null,
    seriesName: '',
    seriesPublisher: '',
    number: '',
    periodKind: 'month',
    year: null,
    month: '',
    endMonth: '',
    quarter: '',
    status: 'OWNED',
    acquiredAt: null,
    notes: '',
    price: null,
    currency: preferredCurrency(),
    sellerId: ''
  };
  if (!view) return { ...empty, ...defaults };

  const { language, pages = null, coverPrice, details } = view.publication;
  const common: PublicationForm = {
    ...empty,
    type: details.type,
    language,
    pages,
    coverPrice: coverPrice?.amount ?? null,
    coverCurrency: coverPrice?.currency ?? empty.coverCurrency,
    descriptions: descriptionFields(view.descriptions)
  };
  if (details.type === 'BOOK') {
    return {
      ...common,
      title: details.title,
      authors: [...details.authors],
      publisher: details.publisher,
      isbn: details.isbn ?? '',
      edition: details.edition ?? '',
      publicationYear: details.publicationYear ?? null
    };
  }
  return {
    ...common,
    seriesName: details.series.name,
    seriesPublisher: details.series.publisher ?? '',
    number: details.number,
    ...periodFields(details.period)
  };
}

function toPeriod(form: PublicationForm): PublicationPeriod {
  const year = form.year ?? 0;
  switch (form.periodKind) {
    case 'month':
      return { kind: 'month', year, month: Number(form.month) };
    case 'monthRange':
      return { kind: 'monthRange', year, start: Number(form.month), end: Number(form.endMonth) };
    case 'quarter':
      return { kind: 'quarter', year, quarter: Number(form.quarter) };
    case 'year':
      return { kind: 'year', year };
  }
}

export function toPublicationArgs(form: PublicationForm): PublicationArgs {
  return {
    language: form.language,
    pages: form.pages,
    coverPrice:
      form.coverPrice === null ? null : { amount: form.coverPrice, currency: form.coverCurrency },
    descriptions: trimmedTexts(form.descriptions),
    details:
      form.type === 'BOOK'
        ? {
            type: 'BOOK',
            title: form.title.trim(),
            authors: form.authors.map((author) => author.trim()).filter(Boolean),
            publisher: form.publisher.trim(),
            isbn: form.isbn.trim() || null,
            edition: form.edition.trim() || null,
            publicationYear: form.publicationYear
          }
        : {
            type: 'MAGAZINE',
            seriesName: form.seriesName.trim(),
            publisher: form.seriesPublisher.trim() || null,
            number: form.number.trim(),
            period: toPeriod(form)
          }
  };
}

export function toOwnership({
  status,
  acquiredAt,
  notes
}: Pick<PublicationForm, 'status' | 'acquiredAt' | 'notes'>): Ownership | null {
  if (status === 'NONE') return null;
  return {
    status,
    // What is only wanted has no date
    acquiredAt: status === 'OWNED' ? acquiredAt : null,
    notes: notes.trim() || null
  };
}

/** What was paid for a new publication, on the day it was acquired */
export function toPurchase(form: PublicationForm): PublicationPurchase | null {
  if (form.status !== 'OWNED' || form.price === null || !form.acquiredAt) return null;
  return {
    price: { amount: form.price, currency: form.currency },
    sellerId: form.sellerId || null,
    purchaseDate: form.acquiredAt
  };
}

export function publicationPurchaseSchema() {
  return z.object({
    /** Minor units; empty while it is being typed */
    price: z
      .number()
      .nullable()
      .refine((price) => price !== null && price > 0, m.track_purchase_validation_price()),
    purchaseDate: purchaseDateSchema
  });
}
