import type { PrototypeView } from '#lib/bindings.ts';

/** What a symbol is chosen by; a `PrototypeView` has all of it */
export type SymbolVehicle = Partial<
  Pick<PrototypeView, 'id' | 'railwayCompanyId' | 'familyCode' | 'category' | 'rollingStockType'>
>;

export const FALLBACK_SYMBOL = 'generic/generic-vehicle';

/** "trn:prototype:fs-e656" is "fs-e656" */
function localPart(id: string): string {
  return id.slice(id.lastIndexOf(':') + 1);
}

/** "ALn 442/448" is "aln-442-448" */
function fileName(text: string): string {
  return text
    .toLowerCase()
    .replace(/[^a-z0-9]+/g, '-')
    .replace(/^-|-$/g, '');
}

/** The end of the files for a livery, or null when it is of another company than the vehicle */
function liverySuffix(liveryId: string | null, company: string | null): string | null {
  if (!liveryId || !company) return null;
  const livery = localPart(liveryId);
  return livery.startsWith(`${company}-`) ? `--${livery.slice(company.length + 1)}` : null;
}

/** The names of the symbols that can stand for the vehicle, the most specific one first */
function candidates(vehicle: SymbolVehicle, liveryId: string | null): string[] {
  const { id, railwayCompanyId, familyCode, category, rollingStockType } = vehicle;
  const company = railwayCompanyId ? localPart(railwayCompanyId) : null;
  const type = rollingStockType ? fileName(rollingStockType) : null;
  const suffix = liverySuffix(liveryId, company);

  const drawings: string[] = [];
  if (id) drawings.push(`prototypes/${localPart(id)}`);
  // The coaches and the vans of a family look nothing like each other
  if (company && familyCode && type) {
    drawings.push(`families/${company}-${fileName(familyCode)}.${type}`);
  }

  const generic: string[] = [];
  // Railcars and electric units both have power cars and trailer cars
  if (category && type) generic.push(`generic/${fileName(category)}.${type}`);
  if (type) generic.push(`generic/${type}`);
  if (category) generic.push(`generic/${fileName(category)}`);

  return [
    ...drawings.flatMap((name) => (suffix ? [`${name}${suffix}`, name] : [name])),
    ...generic
  ];
}

/** The name of the most specific symbol that exists, such as `prototypes/fs-e633` */
export function findSymbol(
  exists: (name: string) => boolean,
  vehicle: SymbolVehicle,
  liveryId: string | null = null
): string {
  return candidates(vehicle, liveryId).find(exists) ?? FALLBACK_SYMBOL;
}

/** The name of a symbol from the path that Vite gives its file */
export function symbolName(path: string): string {
  return path.replace(/^.*\/symbols\//, '').replace(/\.svg$/, '');
}

/** Whether the symbol was drawn for one livery, and has its colours already */
export function isLiverySymbol(name: string): boolean {
  return name.includes('--');
}
