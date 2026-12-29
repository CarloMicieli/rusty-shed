import { beforeEach, describe, expect, it, vi } from 'vitest';
import { render, screen } from '@testing-library/svelte';
import LogoSprite from '#lib/components/LogoSprite.svelte';
import RailwayCompanyLogo from '#lib/components/RailwayCompanyLogo.svelte';
import RailwayModelPreviewCard from '#lib/features/catalog/components/RailwayModelPreviewCard.svelte';
import RollingStockMultiUnit from '#lib/features/catalog/components/RollingStockMultiUnit.svelte';
import RollingStockSingleUnit from '#lib/features/catalog/components/RollingStockSingleUnit.svelte';
import type { RailwayModelCardData } from '#lib/features/catalog/index.ts';
import type { UnitFields } from '#lib/features/catalog/utils/unit-fields.ts';
import { railwayCompanyLogos } from '#lib/state/railway-company-logos.svelte.ts';
import type { RollingStock } from '#lib/types/railway-model.ts';

const commands = vi.hoisted(() => ({
  getRailwayCompanyLogos: vi.fn(),
  getRailwayModelImage: vi.fn().mockResolvedValue(null)
}));
vi.mock('#lib/bindings.ts', () => ({ commands }));
vi.mock('#lib/tauri-logger.ts', () => ({
  log: { debug: vi.fn(), info: vi.fn(), warn: vi.fn(), error: vi.fn() }
}));

const FIRST = 'trn:railway-company:first';
const SECOND = 'trn:railway-company:second';

function logoOf(
  railwayCompanyId: string,
  name: string,
  firstEpoch: number | null = null,
  lastEpoch = firstEpoch
) {
  const symbol = `<symbol id="${name}" viewBox="0 0 2 1"><path d="M0 0h1"/></symbol>`;
  return { railwayCompanyId, firstEpoch, lastEpoch, symbol };
}

const shown = () => screen.queryByTestId('railway-company-logo');
const symbolShown = () => shown()?.querySelector('use')?.getAttribute('href');

beforeEach(async () => {
  commands.getRailwayCompanyLogos.mockResolvedValue([
    logoOf(FIRST, 'fallback'),
    logoOf(FIRST, 'four-five', 4, 5),
    logoOf(FIRST, 'six', 6),
    logoOf(SECOND, 'only')
  ]);
  await railwayCompanyLogos.load();
});

describe('RailwayCompanyLogo', () => {
  it.each([
    ['III', 'fallback'],
    ['III/IV', 'fallback'],
    ['IV', 'four-five'],
    ['IVb', 'four-five'],
    ['IV/V', 'four-five'],
    ['V', 'four-five'],
    ['V/VI', 'four-five'],
    ['VI', 'six'],
    ['Vm', 'fallback'],
    ['unknown', 'fallback'],
    [null, 'fallback']
  ])('has the logo of the epoch %s', (epoch, expected) => {
    render(RailwayCompanyLogo, { companyId: FIRST, epoch, label: 'First' });
    expect(symbolShown()).toBe(`#${expected}`);
  });

  it('has the only logo in every epoch', () => {
    render(RailwayCompanyLogo, { companyId: SECOND, epoch: 'VI', label: 'Second' });
    expect(symbolShown()).toBe('#only');
  });

  it.each(['trn:railway-company:other', null, undefined])('shows nothing for %s', (companyId) => {
    render(RailwayCompanyLogo, { companyId, epoch: 'IV', label: 'Other' });
    expect(shown()).not.toBeInTheDocument();
  });

  it('is decorative, unless it has a label', async () => {
    const { rerender } = render(RailwayCompanyLogo, {
      companyId: FIRST,
      epoch: 'IV',
      label: null
    });
    expect(shown()).toHaveAttribute('aria-hidden', 'true');

    await rerender({ label: 'First' });
    expect(screen.getByRole('img', { name: 'First' })).not.toHaveAttribute('aria-hidden');
  });

  it('keeps what it has when the logos can not be loaded', async () => {
    commands.getRailwayCompanyLogos.mockRejectedValue(new Error('no database'));
    await expect(railwayCompanyLogos.load()).resolves.toBeUndefined();
    expect(railwayCompanyLogos.find(FIRST, 'IV')).not.toBeNull();
  });
});

it('puts the symbols into the page once', () => {
  const { container } = render(LogoSprite);
  expect(container.querySelectorAll('symbol')).toHaveLength(4);
});

describe('where a model is shown', () => {
  const card: RailwayModelCardData = {
    id: 'model',
    manufacturer: 'ACME',
    productCode: '60100',
    scale: 'H0',
    powerMethod: null,
    era: 'IV',
    purchaseDate: null,
    photoUrl: null,
    unitCount: null,
    digitalFeatures: []
  };

  it('has the name of the company on the card, which does not show it otherwise', () => {
    render(RailwayModelPreviewCard, {
      model: { ...card, railwayCompany: { id: FIRST, name: 'First' } }
    });
    expect(screen.getByRole('img', { name: 'First' })).toBeInTheDocument();
    expect(symbolShown()).toBe('#four-five');
  });

  it('is not on the card of a model with several companies', () => {
    render(RailwayModelPreviewCard, { model: { ...card, railwayCompany: null } });
    expect(shown()).not.toBeInTheDocument();
  });

  const unit = {
    id: 'unit',
    railway_company_id: FIRST,
    railway_company: 'First',
    country_code: 'IT'
  } as RollingStock;
  const fields = {
    roadNumber: { id: 'road_number', label: 'Road number', value: '1' },
    type: { id: 'type', label: 'Type', value: 'Locomotive' },
    series: null,
    livery: null,
    serviceLevel: null,
    main: [],
    recorded: []
  } as unknown as UnitFields;
  const actions = { editable: false, onOpenSpecs: vi.fn(), onDelete: vi.fn() };

  it('replaces the name of the company of a single unit', () => {
    render(RollingStockSingleUnit, { unit, fields, epoch: 'VI', ...actions });
    expect(symbolShown()).toBe('#six');
    expect(screen.getByRole('img', { name: 'First' })).toBeInTheDocument();
    expect(screen.queryByText('First')).not.toBeInTheDocument();
  });

  it('leaves the name of a company without a logo', () => {
    const other = { ...unit, railway_company_id: 'trn:railway-company:other' };
    render(RollingStockSingleUnit, { unit: other, fields, epoch: 'VI', ...actions });
    expect(shown()).not.toBeInTheDocument();
    expect(screen.getByText('First')).toBeInTheDocument();
  });

  it.each([
    [false, '#six'],
    [true, undefined]
  ])('is in the rows of a set when the company is shared: %s', (isCompanyShared, expected) => {
    render(RollingStockMultiUnit, {
      units: [{ unit, fields }],
      epoch: 'VI',
      isCompanyShared,
      ...actions
    });
    expect(symbolShown()).toBe(expected);
    expect(screen.queryByText('First')).not.toBeInTheDocument();
  });
});
