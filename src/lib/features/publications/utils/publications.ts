import type {
  MagazineSeriesView,
  MissingIssues,
  Publication,
  PublicationPeriod,
  PublicationStatus,
  PublicationView
} from '#lib/bindings.ts';
import * as m from '#lib/paraglide/messages.js';
import type { Facet } from '#lib/state/facet-filters.svelte.ts';
import { sortedBy, type Sort } from '#lib/utils/sorting.ts';
import { toIsbn13 } from './isbn';

/** The columns that the list can be sorted by */
export type PublicationColumn = 'title' | 'type' | 'period' | 'publisher' | 'status';

const TYPES: Record<Publication['details']['type'], () => string> = {
  BOOK: m.publications_type_books,
  MAGAZINE: m.publications_type_magazines
};

const STATUSES: Record<PublicationStatus | 'NONE', () => string> = {
  OWNED: m.publications_status_owned,
  WANTED: m.publications_status_wanted,
  NONE: m.publications_status_none
};

/** When it came out, which is not known for every book */
function publicationYear({ details }: Publication): number | null {
  return details.type === 'BOOK' ? (details.publicationYear ?? null) : details.period.year;
}

/** What the publications can be filtered by */
export const PUBLICATION_FACETS: readonly Facet<PublicationView>[] = [
  {
    id: 'type',
    title: m.publications_type,
    valueOf: ({ publication }) => publication.details.type,
    label: (value) => TYPES[value as keyof typeof TYPES](),
    order: Object.keys(TYPES)
  },
  {
    id: 'status',
    title: m.publications_status,
    valueOf: ({ ownership }) => ownership?.status ?? 'NONE',
    label: (value) => STATUSES[value as keyof typeof STATUSES](),
    // "Neither" says little without the other options
    chip: (value) =>
      value === 'NONE'
        ? `${m.publications_status()}: ${m.publications_status_none()}`
        : STATUSES[value as keyof typeof STATUSES](),
    order: Object.keys(STATUSES)
  },
  {
    id: 'year',
    title: m.publications_year,
    valueOf: ({ publication }) => publicationYear(publication)?.toString() ?? null,
    descending: true
  }
];

/** The publications of one magazine, or the books when there is no magazine */
export interface PublicationGroup {
  series: MagazineSeriesView | null;
  items: PublicationView[];
}

/** The ISO 639-1 codes the backend accepts */
const LANGUAGE_CODES = (
  'aa ab ae af ak am an ar as av ay az ba be bg bi bm bn bo br bs ca ce ch co cr cs cu cv cy da ' +
  'de dv dz ee el en eo es et eu fa ff fi fj fo fr fy ga gd gl gn gu gv ha he hi ho hr ht hu hy ' +
  'hz ia id ie ig ii ik io is it iu ja jv ka kg ki kj kk kl km kn ko kr ks ku kv kw ky la lb lg ' +
  'li ln lo lt lu lv mg mh mi mk ml mn mr ms mt my na nb nd ne ng nl nn no nr nv ny oc oj om or ' +
  'os pa pi pl ps pt qu rm rn ro ru rw sa sc sd se sg si sk sl sm sn so sq sr ss st su sv sw ta ' +
  'te tg th ti tk tl tn to tr ts tt tw ty ug uk ur uz ve vi vo wa wo xh yi yo za zh zu'
).split(' ');

export function languageName(code: string, locale: string): string {
  const name = new Intl.DisplayNames([locale], { type: 'language' }).of(code) ?? code;
  return name.charAt(0).toLocaleUpperCase(locale) + name.slice(1);
}

export function languageOptions(locale: string): { value: string; label: string }[] {
  return LANGUAGE_CODES.map((value) => ({ value, label: languageName(value, locale) })).sort(
    (a, b) => a.label.localeCompare(b.label, locale)
  );
}

export function monthOptions(locale: string): { value: string; label: string }[] {
  const format = new Intl.DateTimeFormat(locale, { month: 'long' });
  return Array.from({ length: 12 }, (_, index) => ({
    value: String(index + 1),
    label: format.format(new Date(2024, index, 1))
  }));
}

export function periodLabel(period: PublicationPeriod, locale: string): string {
  const { year } = period;
  if (period.kind === 'year') return String(year);
  if (period.kind === 'quarter') {
    return m.publications_quarter_label({ quarter: period.quarter, year });
  }
  const format = new Intl.DateTimeFormat(locale, { month: 'long', year: 'numeric' });
  return period.kind === 'month'
    ? format.format(new Date(year, period.month - 1, 1))
    : format.formatRange(new Date(year, period.start - 1, 1), new Date(year, period.end - 1, 1));
}

export function publicationTitle({ details }: Publication): string {
  if (details.type === 'BOOK') return details.title;
  const { series, number } = details;
  // "no." reads well before numbers only, not before "Special"
  return /^\d/.test(number)
    ? m.publications_issue_title({ series: series.name, number })
    : `${series.name} ${number}`;
}

/** Its own for a book, and the one of its magazine for an issue, if it is known */
export function publisherOf({ details }: Publication): string | null {
  return details.type === 'BOOK' ? details.publisher : (details.series.publisher ?? null);
}

export function missingLabel({ from, to, year }: MissingIssues): string {
  const numbers = from === to ? String(from) : `${from}–${to}`;
  return year == null ? numbers : `${numbers} (${year})`;
}

function normalize(text: string): string {
  return text
    .normalize('NFD')
    .replace(/\p{Diacritic}/gu, '')
    .toLowerCase();
}

function searchedTexts({ details }: Publication): string[] {
  return details.type === 'BOOK'
    ? [details.title, ...details.authors, details.publisher, details.isbn ?? '']
    : [details.series.name, details.number, details.series.publisher ?? ''];
}

export function searchPublications(views: PublicationView[], query: string): PublicationView[] {
  const words = normalize(query).split(/\s+/).filter(Boolean);
  const isbn = toIsbn13(query);

  function isFound({ details, ...rest }: Publication): boolean {
    if (isbn && details.type === 'BOOK' && details.isbn === isbn) return true;
    const texts = normalize(searchedTexts({ details, ...rest }).join('\n'));
    // An ISBN may be typed with hyphens, but is stored without
    return words.every(
      (word) =>
        texts.includes(word) || (/^\d[\d-]*$/.test(word) && texts.includes(word.replace(/-/g, '')))
    );
  }

  return views.filter(({ publication }) => isFound(publication));
}

/** Year, first and last month, for comparing */
function periodKey(period: PublicationPeriod): number {
  const [start, end] =
    period.kind === 'month'
      ? [period.month, period.month]
      : period.kind === 'monthRange'
        ? [period.start, period.end]
        : period.kind === 'quarter'
          ? [period.quarter * 3 - 2, period.quarter * 3]
          : [1, 12];
  return period.year * 10_000 + start * 100 + end;
}

function sortValue(
  { publication, ownership }: PublicationView,
  column: PublicationColumn
): string | number | null {
  const { details } = publication;
  switch (column) {
    case 'title':
      return details.type === 'BOOK' ? details.title : details.series.name;
    case 'type':
      return TYPES[details.type]();
    case 'period':
      return details.type === 'MAGAZINE' ? periodKey(details.period) : null;
    case 'publisher':
      return publisherOf(publication);
    case 'status':
      return ownership ? STATUSES[ownership.status]() : null;
  }
}

/** Equal ones are sorted by title, and the issues of a magazine by period and number */
export function sortPublications(
  views: PublicationView[],
  { key, descending }: Sort<PublicationColumn>
): PublicationView[] {
  const issueNumber = ({ publication: { details } }: PublicationView) =>
    details.type === 'MAGAZINE' ? details.number : null;
  // Equal ones keep their order, so the last sort is the one that counts most
  const by = (items: PublicationView[], column: PublicationColumn, isReversed: boolean) =>
    sortedBy(
      items,
      isReversed,
      (view) => sortValue(view, column),
      () => ''
    );
  const byTitle = (isReversed: boolean) => {
    const byNumber = sortedBy(views, isReversed, issueNumber, () => '');
    return by(by(byNumber, 'period', isReversed), 'title', isReversed);
  };

  return key === 'title' ? byTitle(descending) : by(byTitle(false), key, descending);
}

/** One group per magazine by name, then the books; the order inside each one is kept. */
export function groupBySeries(
  views: PublicationView[],
  series: MagazineSeriesView[],
  locale: string
): PublicationGroup[] {
  const groups: PublicationGroup[] = series
    .toSorted((a, b) => a.name.localeCompare(b.name, locale, { numeric: true }))
    .map((one) => ({
      series: one,
      items: views.filter(
        ({ publication: { details } }) =>
          details.type === 'MAGAZINE' && details.series.id === one.id
      )
    }));
  const books = views.filter(({ publication }) => publication.details.type === 'BOOK');
  return [...groups, { series: null, items: books }].filter((group) => group.items.length > 0);
}
