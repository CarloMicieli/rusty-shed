/** Series and running number, which often starts with the series: "E.444.005" says it all */
export function vehicleName(
  seriesCode: string | null | undefined,
  roadNumber: string | null | undefined
): string | null {
  if (seriesCode && roadNumber?.startsWith(seriesCode)) return roadNumber;
  return [seriesCode, roadNumber].filter(Boolean).join(' ') || null;
}
