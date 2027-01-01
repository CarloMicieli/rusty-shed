import { cleanup, render } from '@testing-library/svelte';
import { afterEach, describe, expect, it } from 'vitest';
import RollingStockSymbol from '#lib/components/rolling-stock-symbol/RollingStockSymbol.svelte';
import type { SymbolVehicle } from '#lib/components/rolling-stock-symbol/find-symbol.ts';

const fs = { railwayCompanyId: 'trn:railway-company:fs' };
const e656: SymbolVehicle = {
  ...fs,
  familyCode: 'E.656',
  category: 'LOCOMOTIVE',
  rollingStockType: 'ELECTRIC_LOCOMOTIVE'
};

function draw(props: Parameters<typeof render<typeof RollingStockSymbol>>[1]) {
  const { container } = render(RollingStockSymbol, props);
  return container.querySelector('svg')!;
}

describe('RollingStockSymbol', () => {
  afterEach(cleanup);

  it('draws the vehicle in its usual colours without a livery', () => {
    const svg = draw({ vehicle: e656 });
    expect(svg).toHaveAttribute('data-symbol', 'families/fs-e-656.electric-locomotive');
    expect(svg.querySelector('.drawing path')).not.toBeNull();
    expect(svg).not.toHaveAttribute('style');
  });

  it('puts the colours of the livery on the parts that the drawing has', () => {
    const style = draw({ vehicle: e656, liveryId: 'trn:livery:fs-castano-isabella' }).getAttribute(
      'style'
    );
    expect(style).toContain('--symbol-band: #5c3310');
    expect(style).not.toContain('--symbol-door');
  });

  it('keeps the usual colours in a livery it does not know', () => {
    expect(draw({ vehicle: e656, liveryId: 'trn:livery:fs-mine' })).not.toHaveAttribute('style');
  });

  it('leaves the colours alone in a symbol made for the livery', () => {
    const coach: SymbolVehicle = {
      ...fs,
      familyCode: 'Gran Comfort',
      category: 'PASSENGER_CAR',
      rollingStockType: 'OPEN_COACH'
    };
    const svg = draw({ vehicle: coach, liveryId: 'trn:livery:fs-tee' });
    expect(svg).toHaveAttribute('data-symbol', 'families/fs-gran-comfort.open-coach--tee');
    expect(svg).not.toHaveAttribute('style');
  });

  it('is as long as the vehicle when cropped', () => {
    const [x, , width] = draw({ vehicle: e656, cropped: true })
      .getAttribute('viewBox')!
      .split(' ')
      .map(Number);
    expect(width).toBeLessThan(280);
    expect(x * 2 + width).toBe(280);
  });

  it('marks a vehicle without a model and one that faces right', () => {
    expect(draw({ vehicle: e656, planned: true, mirrored: true })).toHaveClass(
      'planned',
      '-scale-x-100'
    );
  });
});
