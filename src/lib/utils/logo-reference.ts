/** How to show a symbol that the page already has */
export interface LogoReference {
  /** The id of the symbol in the page */
  symbolId: string;
  width: number;
  height: number;
}

/** Reads the id and the proportions of an SVG `<symbol>` */
export function toLogoReference(symbol: string): LogoReference | null {
  const [, symbolId, box] = /^<symbol id="([^"]+)" viewBox="([^"]+)"/.exec(symbol) ?? [];
  const [, , width, height] = box?.split(' ').map(Number) ?? [];
  if (!symbolId || !width || !height) return null;
  return { symbolId, width, height };
}

/** The width / height up to which a logo takes the full height */
const FULL_HEIGHT_RATIO = 2;

/**
 * The height of a logo, as a percentage of the space it has. Logos wider than
 * `FULL_HEIGHT_RATIO` get lower as they get wider, so that they all cover the same area.
 */
export function logoHeight({ width, height }: LogoReference): number {
  return Math.min(1, Math.sqrt((FULL_HEIGHT_RATIO * height) / width)) * 100;
}
