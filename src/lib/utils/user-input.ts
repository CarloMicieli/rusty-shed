import * as m from '#lib/paraglide/messages.js';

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

const CURRENCY = String.raw`(?:\p{Sc}|EUR|USD|GBP|JPY|CHF|Fr\.?)`;
/** An optional currency and sign around the digits, with the ",-" that some shops put for no cents */
const PRICE = new RegExp(
  `^(-?)\\s*${CURRENCY}?\\s*(-?)\\s*(\\d.*?|[.,]\\d+)(?:[.,]--?)?\\s*${CURRENCY}?$`,
  'iu'
);
/** 1234 or 1234,5: with two decimals at most, so three digits can only be a group of thousands */
const PLAIN_NUMBER = /^(\d*)(?:[.,](\d{0,2}))?$/;
/** 1.234.567,89: the same separator between all the groups, and another one for the decimals */
const GROUPED_NUMBER = /^([1-9]\d{0,2}([.,'’\s])\d{3}(?:\2\d{3})*)(?:(?!\2)[.,](\d{0,2}))?$/;

/**
 * An amount in cents, null for an empty text, or NaN when it isn't clear which amount is meant.
 * Accepts a dot or a comma for the decimals, thousands separators and a currency.
 */
export function parseCents(text: string): number | null {
  const trimmed = text.trim().replace(/[−–—]/g, '-');
  if (trimmed === '') return null;
  const [, sign, innerSign, digits] = PRICE.exec(trimmed) ?? [];
  if (!digits || (sign && innerSign)) return NaN;

  const plain = PLAIN_NUMBER.exec(digits);
  const grouped = GROUPED_NUMBER.exec(digits);
  const units = plain?.[1] ?? grouped?.[1].replace(/\D/g, '');
  if (units === undefined) return NaN;
  const decimals = plain?.[2] ?? grouped?.[3] ?? '';

  const cents = Number(units + decimals.padEnd(2, '0'));
  if (!Number.isSafeInteger(cents)) return NaN;
  return cents !== 0 && (sign || innerSign) ? -cents : cents;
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
