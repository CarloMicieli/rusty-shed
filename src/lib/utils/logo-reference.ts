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
