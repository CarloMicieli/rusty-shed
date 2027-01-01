import { findSymbol, isLiverySymbol, symbolName, type SymbolVehicle } from './find-symbol';
import { liveryColours } from './livery-colours';

/** Every symbol is drawn in the middle of the same box, on the same rail */
export const SYMBOL_BOX = { width: 280, height: 60 } as const;

export interface RollingStockSymbol {
  name: string;
  /** What is inside the `<svg>` element */
  content: string;
  /** Over the buffers, in the units of the drawing */
  length: number;
  /** The CSS variables with the colours of the livery, as far as the drawing has those parts */
  variables: string[];
}

// Most of the size of the app's pages: import it only where the symbols are shown
const files = new Map(
  Object.entries(
    import.meta.glob<string>('./symbols/*/*.svg', { query: '?raw', import: 'default', eager: true })
  ).map(([path, svg]) => [symbolName(path), svg])
);

export function rollingStockSymbol(
  vehicle: SymbolVehicle,
  liveryId: string | null = null
): RollingStockSymbol {
  const name = findSymbol((candidate) => files.has(candidate), vehicle, liveryId);
  const svg = files.get(name) ?? '';
  const colours = isLiverySymbol(name) ? null : liveryColours(liveryId, vehicle.category);
  return {
    name,
    content: svg.replace(/^\s*<svg[^>]*>|<\/svg>\s*$/g, ''),
    length: Number(/ data-length="([\d.]+)"/.exec(svg)?.[1] ?? SYMBOL_BOX.width),
    variables: Object.entries(colours ?? {})
      .filter(([part]) => svg.includes(`var(--symbol-${part},`))
      .map(([part, colour]) => `--symbol-${part}: ${colour}`)
  };
}

/** Whether the symbol looks different in the livery than in its usual colours */
export function hasLiveryColours(vehicle: SymbolVehicle, liveryId: string): boolean {
  const { name, variables } = rollingStockSymbol(vehicle, liveryId);
  return isLiverySymbol(name) || variables.length > 0;
}
