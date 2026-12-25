/** Local calendar date as YYYY-MM-DD, which sorts and compares as text */
export function toIsoDate(date: Date): string {
  const pad = (n: number) => String(n).padStart(2, '0');
  return `${date.getFullYear()}-${pad(date.getMonth() + 1)}-${pad(date.getDate())}`;
}

/** Today's date for the user, not in UTC as `toISOString()` gives it */
export function todayIsoDate(): string {
  return toIsoDate(new Date());
}
