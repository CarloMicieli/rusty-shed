import * as m from '$lib/paraglide/messages';

/** What the user typed can't be saved; the message tells them why */
export class InvalidInputError extends Error {
  override name = 'InvalidInputError';
}

/** A length in any unit, or null for an empty text. Accepts a decimal comma. */
export function parsePositiveNumber(text: string): number | null {
  const trimmed = text.trim();
  if (trimmed === '') return null;
  const value = Number(trimmed.replace(',', '.'));
  if (!Number.isFinite(value) || value <= 0) throw new InvalidInputError(m.input_invalid_length());
  return value;
}

/** A year, a month or a quarter as the backend expects it, or an empty text to clear the date */
export function parseDeliveryDate(text: string): string {
  const trimmed = text.trim().toUpperCase();
  if (trimmed === '' || /^[1-9]\d{3}(\/(0?[1-9]|1[0-2]|Q[1-4]))?$/.test(trimmed)) return trimmed;
  throw new InvalidInputError(m.input_invalid_delivery_date());
}

/** "2027/Q2" reads better as "Q2 2027", and "2024/05" as "05/2024" */
export function formatDeliveryDate(date: string): string {
  const [year, part] = date.split('/');
  if (!part) return year;
  return part.startsWith('Q') ? `${part} ${year}` : `${part}/${year}`;
}
