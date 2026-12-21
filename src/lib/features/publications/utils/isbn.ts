function checkDigit13(firstTwelve: string): string {
  const sum = [...firstTwelve].reduce(
    (total, digit, index) => total + Number(digit) * (index % 2 === 0 ? 1 : 3),
    0
  );
  return String((10 - (sum % 10)) % 10);
}

/** Reads an ISBN-10 or ISBN-13 as the 13 digits the app stores, or null when it is not valid. */
export function toIsbn13(text: string): string | null {
  const isbn = text.replace(/[\s-]/g, '').toUpperCase();
  if (/^97[89]\d{10}$/.test(isbn)) {
    return checkDigit13(isbn.slice(0, 12)) === isbn[12] ? isbn : null;
  }
  if (!/^\d{9}[\dX]$/.test(isbn)) return null;
  const sum = [...isbn].reduce(
    (total, digit, index) => total + (digit === 'X' ? 10 : Number(digit)) * (10 - index),
    0
  );
  if (sum % 11 !== 0) return null;
  const body = `978${isbn.slice(0, 9)}`;
  return body + checkDigit13(body);
}
