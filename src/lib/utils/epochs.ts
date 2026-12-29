export const BASE_EPOCHS = ['I', 'II', 'III', 'IV', 'V', 'Vm', 'VI'] as const;

export type BaseEpoch = (typeof BASE_EPOCHS)[number];

/** The years of each epoch, both included. The current one has no end yet. */
export const EPOCH_YEARS: Record<BaseEpoch, { start: number; end: number | null }> = {
  I: { start: 1835, end: 1920 },
  II: { start: 1920, end: 1945 },
  III: { start: 1945, end: 1970 },
  IV: { start: 1970, end: 1990 },
  V: { start: 1990, end: 2006 },
  Vm: { start: 2000, end: 2006 },
  VI: { start: 2007, end: null }
};

interface EpochPart {
  base: BaseEpoch;
  half: string | null;
}

/** The epochs of a text such as "IVb/V", or none when one of them doesn't exist */
function parseEpoch(epoch: string): EpochPart[] {
  const parts = epoch.split('/').map((text): EpochPart | null => {
    const [, name, half] = /^\s*(Vm|VI|IV|V|I{1,3})([ab])?\s*$/i.exec(text) ?? [];
    const base = BASE_EPOCHS.find((base) => base.toLowerCase() === name?.toLowerCase());
    return base ? { base, half: half?.toLowerCase() ?? null } : null;
  });
  return parts.every((part) => part !== null) ? parts : [];
}

/** The number of an epoch, or of the first of two, from 1 to 6. Museum models (Vm) have none. */
export function firstEpochNumber(epoch: string): number | null {
  const base = parseEpoch(epoch)[0]?.base;
  if (!base || base === 'Vm') return null;
  return BASE_EPOCHS.filter((name) => name !== 'Vm').indexOf(base) + 1;
}

function isSameTime(a: EpochPart, b: EpochPart): boolean {
  if (a.base === b.base) return a.half === null || b.half === null || a.half === b.half;
  // The only two epochs that share more than a year
  return [a.base, b.base].every((base) => base === 'V' || base === 'Vm');
}

/** Whether two epochs have a time in common. There is nothing to object to an unknown one. */
export function epochsMeet(a: string, b: string): boolean {
  const others = parseEpoch(b);
  const parts = parseEpoch(a);
  if (parts.length === 0 || others.length === 0) return true;
  return parts.some((part) => others.some((other) => isSameTime(part, other)));
}

/**
 * Whether an epoch and a span of years have a year in common. A missing year leaves the span open.
 * Half epochs count as the whole, as they have no years of their own.
 */
export function epochMeetsYears(
  epoch: string,
  firstYear: number | null | undefined,
  lastYear: number | null | undefined
): boolean {
  const parts = parseEpoch(epoch);
  if (parts.length === 0) return true;
  return parts.some(({ base }) => {
    const { start, end } = EPOCH_YEARS[base];
    return (firstYear ?? start) <= (end ?? Infinity) && (lastYear ?? Infinity) >= start;
  });
}
