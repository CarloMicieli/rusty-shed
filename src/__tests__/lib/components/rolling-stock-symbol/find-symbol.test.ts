import { describe, expect, it } from 'vitest';
import {
  findSymbol,
  type SymbolVehicle
} from '#lib/components/rolling-stock-symbol/find-symbol.ts';

const vehicle: SymbolVehicle = {
  id: 'trn:prototype:fs-aln442',
  railwayCompanyId: 'trn:railway-company:fs',
  familyCode: 'ALn 442/448',
  category: 'RAILCAR',
  rollingStockType: 'POWER_CAR'
};
const livery = 'trn:livery:fs-tee';

const find = (names: string[], liveryId: string | null = null, of = vehicle) =>
  findSymbol((name) => names.includes(name), of, liveryId);

describe('findSymbol', () => {
  it('takes the most specific symbol there is', () => {
    const names = [
      'prototypes/fs-aln442--tee',
      'prototypes/fs-aln442',
      'families/fs-aln-442-448.power-car--tee',
      'families/fs-aln-442-448.power-car',
      'generic/railcar.power-car',
      'generic/power-car',
      'generic/railcar'
    ];
    for (let first = 0; first < names.length; first++) {
      expect(find(names.slice(first).reverse(), livery)).toBe(names[first]);
    }
    expect(find([], livery)).toBe('generic/generic-vehicle');
  });

  it('leaves the symbols of a livery to the vehicles that wear it', () => {
    const names = ['prototypes/fs-aln442--tee', 'prototypes/fs-aln442'];
    expect(find(names)).toBe('prototypes/fs-aln442');
    expect(find(names, 'trn:livery:fs-ten')).toBe('prototypes/fs-aln442');
    expect(find(names, 'trn:livery:db-tee')).toBe('prototypes/fs-aln442');
  });

  it('does not take the symbol of a similar prototype', () => {
    expect(find(['prototypes/fs-aln442-448', 'prototypes/fs-aln44'])).toBe(
      'generic/generic-vehicle'
    );
  });

  it('manages with a vehicle that is hardly known', () => {
    expect(find(['generic/railcar'], null, { category: 'RAILCAR' })).toBe('generic/railcar');
    expect(find([], livery, {})).toBe('generic/generic-vehicle');
  });
});
