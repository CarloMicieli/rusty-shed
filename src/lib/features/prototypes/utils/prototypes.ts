import type {
  CommandError,
  Language,
  LiveryView,
  LocalizedText,
  LocalizedText_Serialize,
  PrototypeView,
  RollingStockCategory
} from '$lib/bindings';
import * as m from '$lib/paraglide/messages.js';

export const LANGUAGES = ['en', 'it', 'de', 'fr'] as const satisfies readonly Language[];

export function languageName(language: Language): string {
  switch (language) {
    case 'en':
      return m.language_name_en();
    case 'it':
      return m.language_name_it();
    case 'de':
      return m.language_name_de();
    case 'fr':
      return m.language_name_fr();
  }
}

export function localizedText(text?: LocalizedText | null): LocalizedText_Serialize {
  return {
    en: text?.en ?? null,
    it: text?.it ?? null,
    de: text?.de ?? null,
    fr: text?.fr ?? null
  };
}

/** What identifies the vehicle within its company: "E.646 · First series" */
export function prototypeName(prototype: Pick<PrototypeView, 'seriesCode' | 'seriesLabel'>) {
  return [prototype.seriesCode, prototype.seriesLabel].filter(Boolean).join(' · ');
}

export function hasServiceLevel(category: RollingStockCategory | null): boolean {
  return category !== null && category !== 'LOCOMOTIVE' && category !== 'FREIGHT_CAR';
}

/** "E 656" finds "E.656", and "castano isabella" finds "Castano / Isabella" */
function comparable(text: string): string {
  return text
    .normalize('NFD')
    .replace(/[^\p{L}\p{N}]/gu, '')
    .toLowerCase();
}

function includesText(values: (string | null | undefined)[], query: string): boolean {
  const wanted = comparable(query);
  return wanted === '' || values.some((value) => value && comparable(value).includes(wanted));
}

interface Filter {
  query?: string;
  companyId?: string | null;
}

export function filterPrototypes(
  prototypes: PrototypeView[],
  { query = '', companyId, category }: Filter & { category?: RollingStockCategory | null }
): PrototypeView[] {
  return prototypes.filter(
    (prototype) =>
      (!companyId || prototype.railwayCompanyId === companyId) &&
      (!category || prototype.category === category) &&
      includesText(
        [prototypeName(prototype), prototype.friendlyName, prototype.railwayCompanyName],
        query
      )
  );
}

export function filterLiveries(
  liveries: LiveryView[],
  { query = '', companyId }: Filter
): LiveryView[] {
  return liveries.filter(
    (livery) =>
      (!companyId || livery.railwayCompanyId === companyId) &&
      includesText([livery.name, livery.railwayCompanyName], query)
  );
}

export interface CompanyGroup<T> {
  companyId: string;
  companyName: string;
  items: T[];
}

/** Splits a list by company, in the order in which the companies first appear */
export function groupByCompany<T extends PrototypeView | LiveryView>(
  items: T[]
): CompanyGroup<T>[] {
  const groups: Record<string, CompanyGroup<T>> = {};
  for (const item of items) {
    groups[item.railwayCompanyId] ??= {
      companyId: item.railwayCompanyId,
      companyName: item.railwayCompanyName,
      items: []
    };
    groups[item.railwayCompanyId].items.push(item);
  }
  return Object.values(groups);
}

/** Whether the change was refused because the name is taken */
export function isConflict(error: unknown): error is Extract<CommandError, { Conflict: unknown }> {
  return typeof error === 'object' && error !== null && 'Conflict' in error;
}
