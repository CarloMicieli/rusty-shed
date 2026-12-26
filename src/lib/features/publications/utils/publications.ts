import type {
  MagazineSeriesView,
  MissingIssues,
  Publication,
  PublicationPeriod,
  PublicationStatus,
  PublicationView
} from '#lib/bindings.ts';
import * as m from '#lib/paraglide/messages.js';
import { toIsbn13 } from './isbn';

export type TypeFilter = 'ALL' | Publication['details']['type'];
export type StatusFilter = 'ALL' | 'NONE' | PublicationStatus;
export type PublicationSort = 'TITLE' | 'NEWEST' | 'OLDEST' | 'ACQUIRED';

export interface PublicationFilters {
  query: string;
  type: TypeFilter;
  status: StatusFilter;
}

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
    : [details.series.name, details.number];
}

export function filterPublications(
  views: PublicationView[],
  { query, type, status }: PublicationFilters
): PublicationView[] {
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

  return views.filter(
    ({ publication, ownership }) =>
      (type === 'ALL' || publication.details.type === type) &&
      (status === 'ALL' || (ownership?.status ?? 'NONE') === status) &&
      isFound(publication)
  );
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

export function sortPublications(
  views: PublicationView[],
  sort: PublicationSort,
  locale: string
): PublicationView[] {
  const collator = new Intl.Collator(locale, { numeric: true, sensitivity: 'base' });
  const name = ({ publication: { details } }: PublicationView) =>
    details.type === 'BOOK' ? details.title : details.series.name;
  const period = ({ publication: { details } }: PublicationView) =>
    details.type === 'MAGAZINE' ? periodKey(details.period) : null;
  const number = ({ publication: { details } }: PublicationView) =>
    details.type === 'MAGAZINE' ? details.number : '';

  const byTitle = (a: PublicationView, b: PublicationView) =>
    collator.compare(name(a), name(b)) ||
    (period(a) ?? 0) - (period(b) ?? 0) ||
    collator.compare(number(a), number(b));

  function byPeriod(a: PublicationView, b: PublicationView, direction: 1 | -1): number {
    const [first, second] = [period(a), period(b)];
    // Books have no period and come last
    if (first === null || second === null) {
      return Number(first === null) - Number(second === null) || byTitle(a, b);
    }
    return (
      direction * (first - second) ||
      collator.compare(name(a), name(b)) ||
      direction * collator.compare(number(a), number(b))
    );
  }

  const acquired = ({ ownership }: PublicationView) => ownership?.acquiredAt ?? '';

  return views.toSorted((a, b) => {
    switch (sort) {
      case 'NEWEST':
        return byPeriod(a, b, -1);
      case 'OLDEST':
        return byPeriod(a, b, 1);
      case 'ACQUIRED':
        return acquired(b).localeCompare(acquired(a)) || byTitle(a, b);
      default:
        return byTitle(a, b);
    }
  });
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
