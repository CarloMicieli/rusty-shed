import type { LiveryView, PrototypeView } from '#lib/bindings.ts';

const noText = { en: null, it: null, de: null, fr: null };

export function makePrototype(overrides: Partial<PrototypeView> = {}): PrototypeView {
  return {
    id: 'trn:prototype:sbb-re44-ii',
    railwayCompanyId: 'trn:railway-company:sbb-cff-ffs',
    railwayCompanyName: 'SBB',
    category: 'LOCOMOTIVE',
    seriesCode: 'Re 4/4 II',
    variantCode: null,
    familyCode: null,
    seriesLabel: null,
    friendlyName: null,
    rollingStockType: null,
    serviceLevel: null,
    elementsCount: null,
    isPermanentlyCoupled: null,
    isMotorized: true,
    defaultIsDummy: false,
    isCustom: false,
    texts: { seriesLabel: noText, friendlyName: noText, notes: noText },
    usageCount: 0,
    ...overrides
  } as PrototypeView;
}

export function makeLivery(overrides: Partial<LiveryView> = {}): LiveryView {
  return {
    id: 'trn:livery:fs-castano-isabella',
    railwayCompanyId: 'trn:railway-company:fs',
    railwayCompanyName: 'FS',
    name: 'Brown / isabella',
    isCustom: false,
    names: { ...noText, en: 'Brown / isabella', it: 'Castano / isabella' },
    usageCount: 0,
    ...overrides
  } as LiveryView;
}

/** The E.646 of the FS, with a sub-series, a nickname, a type */
export const e646 = makePrototype({
  id: 'trn:prototype:fs-e646-1',
  railwayCompanyId: 'trn:railway-company:fs',
  railwayCompanyName: 'FS',
  seriesCode: 'E.646',
  seriesLabel: 'First series',
  rollingStockType: 'ELECTRIC_LOCOMOTIVE'
});

export const e656 = makePrototype({
  id: 'trn:prototype:fs-e656',
  railwayCompanyId: 'trn:railway-company:fs',
  railwayCompanyName: 'FS',
  seriesCode: 'E.656',
  friendlyName: 'Caimano',
  rollingStockType: 'ELECTRIC_LOCOMOTIVE'
});

export const coach = makePrototype({
  id: 'trn:prototype:db-bm235',
  railwayCompanyId: 'trn:railway-company:db',
  railwayCompanyName: 'DB',
  category: 'PASSENGER_CAR',
  seriesCode: 'Bm 235',
  rollingStockType: 'COMPARTMENT_COACH',
  serviceLevel: 'SECOND',
  isMotorized: false
});
