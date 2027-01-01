import type { RollingStockCategory } from '#lib/bindings.ts';

/** The parts of a symbol whose colour depends on the livery */
export type SymbolPart =
  | 'roof'
  /** The strip with the windows */
  | 'panel'
  /** Below the windows, or all of it */
  | 'body'
  /** Thin lines */
  | 'stripe'
  /** The lowest part of the body, or its second colour */
  | 'band'
  | 'door';

/** The parts that are left out keep the usual colour of the drawing */
export type SymbolColours = Partial<Record<SymbolPart, string>>;

// Approximate, and mostly taken from the symbols themselves
const SLATE = '#54585d';
const ASH = '#8a8d90';
const SILVER = '#d9dcde';
const PEARL = '#cdd0d2';
const MIST = '#d5d6d0';
const DARK_GREY = '#44484d';
const BLACK = '#26282b';
const WHITE = '#f4f4f0';
const CREAM = '#ebe3bb';
const SAND = '#f0e8c0';
const BEIGE = '#dcdac0';
const BROWN = '#5c3310';
const ISABELLA = '#94713a';
const GREEN = '#14602f';
const XMPR_GREEN = '#00695c';
const BLUE = '#1c4f8f';
const ORIENTAL_BLUE = '#0f4c92';
const NIGHT_BLUE = '#1a2458';
const LIGHT_BLUE = '#4a8fc4';
const RED = '#cf1f24';
const DARK_RED = '#8a1518';
const LIVER_RED = '#86301c';
const WAGON_RED = '#7b3423';
const BORDEAUX = '#6d1a26';
const ORANGE = '#ee7613';
const VIOLET = '#76207a';
const YELLOW = '#e9b91c';

const plain = (colour: string, stripe = colour): SymbolColours => ({
  panel: colour,
  body: colour,
  stripe,
  band: colour,
  door: colour
});

/** The first colour around the windows and at the bottom, the second one between them */
const twoTone = (windows: string, body: string, stripe = body): SymbolColours => ({
  panel: windows,
  body,
  stripe,
  band: windows,
  door: body
});

/** The first colour around the windows, the second one on everything below */
const split = (windows: string, below: string, stripe = below): SymbolColours => ({
  panel: windows,
  body: below,
  stripe,
  band: below,
  door: below
});

const EUROFIMA = plain(ORANGE, WHITE);
const TEN = plain(NIGHT_BLUE, WHITE);

/**
 * The liveries that colours are enough to tell. The others, such as the ones with patterns or
 * advertisements and the ones of the user, leave the symbols in their usual colours.
 */
const LIVERIES: Partial<Record<string, SymbolColours>> = {
  'trn:livery:fs-arancio': plain(ORANGE),
  'trn:livery:fs-argento-marrone': twoTone(BROWN, SILVER),
  'trn:livery:fs-azzurro': plain(LIGHT_BLUE),
  'trn:livery:fs-azzurro-crema': twoTone(LIGHT_BLUE, CREAM),
  'trn:livery:fs-beige-rosso-fegato': split(BEIGE, LIVER_RED),
  'trn:livery:fs-bianco-rosso': split(WHITE, RED),
  'trn:livery:fs-bigrigio': split(MIST, SLATE),
  'trn:livery:fs-blu': plain(BLUE),
  'trn:livery:fs-blu-beige': twoTone(BLUE, BEIGE),
  'trn:livery:fs-blu-bianco': twoTone(BLUE, WHITE),
  'trn:livery:fs-blu-bianco-rosso': twoTone(BLUE, WHITE, RED),
  'trn:livery:fs-blu-fascia-bianca': plain(BLUE, WHITE),
  'trn:livery:fs-blu-filetti-gialli': plain(BLUE, YELLOW),
  'trn:livery:fs-blu-grigio': twoTone(ORIENTAL_BLUE, PEARL),
  'trn:livery:fs-blu-grigio-senza-modanature': twoTone(ORIENTAL_BLUE, PEARL),
  'trn:livery:fs-blu-logo-ten': TEN,
  'trn:livery:fs-blu-orientale-grigio-nebbia': twoTone(ORIENTAL_BLUE, MIST),
  'trn:livery:fs-castano': plain(BROWN),
  'trn:livery:fs-castano-isabella': split(ISABELLA, BROWN),
  'trn:livery:fs-castano-isabella-modanature': split(ISABELLA, BROWN, SILVER),
  'trn:livery:fs-castano-isabella-rosso': split(ISABELLA, BROWN, RED),
  'trn:livery:fs-ciwl': plain(NIGHT_BLUE, YELLOW),
  'trn:livery:fs-eurofima': EUROFIMA,
  'trn:livery:fs-giallo': plain(YELLOW),
  'trn:livery:fs-giallo-arancio': split(YELLOW, ORANGE),
  'trn:livery:fs-giallo-sabbia-rosso-bordeaux': split(SAND, BORDEAUX),
  'trn:livery:fs-grigio': plain(ASH),
  'trn:livery:fs-grigio-ardesia': plain(SLATE),
  'trn:livery:fs-grigio-ardesia-filetto-rosso': plain(SLATE, RED),
  'trn:livery:fs-grigio-ardesia-televisore': plain(SLATE),
  'trn:livery:fs-grigio-azzurro-pergamena': split(SAND, '#6b8299'),
  'trn:livery:fs-grigio-cenere': plain(ASH),
  'trn:livery:fs-grigio-perla-blu-orientale': twoTone(ORIENTAL_BLUE, PEARL),
  'trn:livery:fs-grigio-perla-blu-orientale-senza-tigre': twoTone(ORIENTAL_BLUE, PEARL),
  'trn:livery:fs-grigio-polvere-rosso': split(MIST, RED),
  'trn:livery:fs-grigio-scuro': plain(DARK_GREY),
  'trn:livery:fs-isabella': plain(ISABELLA),
  'trn:livery:fs-isabella-rosso-segnale-fasce-castano': split(ISABELLA, RED, BROWN),
  'trn:livery:fs-marrone': plain(BROWN),
  'trn:livery:fs-mdvc': { panel: BEIGE, body: BEIGE, stripe: ORANGE, band: VIOLET, door: ORANGE },
  'trn:livery:fs-mdvc-tetto-argento': {
    roof: SILVER,
    panel: BEIGE,
    body: BEIGE,
    stripe: ORANGE,
    band: VIOLET,
    door: ORANGE
  },
  'trn:livery:fs-nero': plain(BLACK),
  'trn:livery:fs-rosso-arancio': split(RED, ORANGE),
  'trn:livery:fs-rosso-fasce-oro': plain(RED, YELLOW),
  'trn:livery:fs-rosso-fegato': plain(LIVER_RED),
  'trn:livery:fs-rosso-fegato-grigio': twoTone(LIVER_RED, PEARL),
  'trn:livery:fs-rosso-fegato-grigio-beige': twoTone(LIVER_RED, BEIGE),
  'trn:livery:fs-rosso-grigio': twoTone(RED, PEARL),
  'trn:livery:fs-rosso-scuro': plain(DARK_RED),
  'trn:livery:fs-rosso-vagone': plain(WAGON_RED),
  'trn:livery:fs-tee': split('#ffffa0', '#800000'),
  'trn:livery:fs-ten': TEN,
  'trn:livery:fs-treno-azzurro': twoTone(NIGHT_BLUE, LIGHT_BLUE),
  'trn:livery:fs-verde': plain(GREEN),
  'trn:livery:fs-verde-giallo': twoTone(GREEN, YELLOW),
  'trn:livery:fs-verde-grigio': twoTone(GREEN, PEARL),
  'trn:livery:fs-verde-grigio-modanature': twoTone(GREEN, PEARL, SILVER),
  'trn:livery:fs-verde-isabella': twoTone(GREEN, ISABELLA),
  'trn:livery:fs-verde-magnolia': plain(GREEN),
  'trn:livery:fs-verde-magnolia-grigio-medio': twoTone(GREEN, '#a9adb0'),
  'trn:livery:fs-verde-magnolia-grigio-nebbia': twoTone(GREEN, MIST),
  'trn:livery:fs-verde-magnolia-grigio-nebbia-modanature': twoTone(GREEN, MIST, SILVER),
  'trn:livery:fs-verde-magnolia-grigio-perla': twoTone(GREEN, PEARL),
  'trn:livery:fs-verde-magnolia-isabella': twoTone(GREEN, ISABELLA),
  'trn:livery:fs-verde-vagone-isabella': twoTone('#3b5038', ISABELLA),
  'trn:livery:fs-xmpr': {
    roof: XMPR_GREEN,
    panel: XMPR_GREEN,
    body: '#e9ebeb',
    stripe: '#1f3f94',
    band: XMPR_GREEN,
    door: XMPR_GREEN
  },
  'trn:livery:fnm-verde-bianco': twoTone(GREEN, WHITE),
  'trn:livery:obb-arancio-sanguigno-grigio-ombra': split('#c8401f', '#55524a'),
  'trn:livery:obb-eurofima': EUROFIMA,
  'trn:livery:obb-eurofima-c1': EUROFIMA,
  'trn:livery:obb-ten': TEN,
  'trn:livery:sbb-cff-ffs-due-grigi': split(DARK_GREY, PEARL),
  'trn:livery:sbb-cff-ffs-eurofima': EUROFIMA
};

/** The locomotives in brown and isabella have brown at the top and at the bottom, not in between */
const LOCOMOTIVES: typeof LIVERIES = {
  'trn:livery:fs-castano-isabella': isabellaLocomotive(BROWN),
  'trn:livery:fs-castano-isabella-modanature': isabellaLocomotive(SILVER),
  'trn:livery:fs-castano-isabella-rosso': isabellaLocomotive(RED)
};

function isabellaLocomotive(stripe: string): SymbolColours {
  return {
    roof: BROWN,
    panel: ISABELLA,
    body: ISABELLA,
    stripe,
    band: BROWN,
    door: ISABELLA
  };
}

export function liveryColours(
  liveryId: string | null,
  category?: RollingStockCategory
): SymbolColours | null {
  if (!liveryId) return null;
  return (category === 'LOCOMOTIVE' && LOCOMOTIVES[liveryId]) || (LIVERIES[liveryId] ?? null);
}
