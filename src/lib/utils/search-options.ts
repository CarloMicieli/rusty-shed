import type { SelectOption } from '#lib/types/select-option.ts';

/** Without case and accents, so that "marklin" finds Märklin */
const fold = (text: string) =>
  text
    .normalize('NFD')
    .replace(/[\u0300-\u036f]/g, '')
    .toLowerCase();

/** The options with the text in their label or detail; all of them without a text */
export function searchOptions<T extends Pick<SelectOption, 'label' | 'detail'>>(
  options: T[],
  text: string
): T[] {
  const wanted = fold(text.trim());
  if (wanted === '') return options;
  return options.filter(({ label, detail }) => fold(`${label} ${detail ?? ''}`).includes(wanted));
}

/** Whether an option has this name, whatever the case and the accents */
export function hasOptionNamed(options: SelectOption[], name: string): boolean {
  const wanted = fold(name.trim());
  return options.some(({ label }) => fold(label.trim()) === wanted);
}
