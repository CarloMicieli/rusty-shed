import type { SelectOption } from '#lib/types/select-option.ts';

/** Without case and accents, so that "marklin" finds Märklin */
const fold = (text: string) =>
  text
    .normalize('NFD')
    .replace(/[\u0300-\u036f]/g, '')
    .toLowerCase();

/** The options with the text in their label or detail; all of them without a text */
export function searchOptions(options: SelectOption[], text: string): SelectOption[] {
  const wanted = fold(text.trim());
  if (wanted === '') return options;
  return options.filter(({ label, detail }) => fold(`${label} ${detail ?? ''}`).includes(wanted));
}
