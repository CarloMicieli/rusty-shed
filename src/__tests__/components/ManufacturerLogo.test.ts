import { beforeEach, describe, expect, it, vi } from 'vitest';
import { render, screen } from '@testing-library/svelte';
import ManufacturerLogo from '#lib/components/ManufacturerLogo.svelte';
import LogoSprite from '#lib/components/LogoSprite.svelte';
import RailwayModelCardHeader from '#lib/features/catalog/components/RailwayModelCardHeader.svelte';
import RailwayModelPreviewCard from '#lib/features/catalog/components/RailwayModelPreviewCard.svelte';
import ProductMaker from '#lib/features/accessories/components/ProductMaker.svelte';
import type { RailwayModelCardData } from '#lib/features/catalog/index.ts';
import { manufacturerLogos } from '#lib/state/manufacturer-logos.svelte.ts';
import type { RailwayModel } from '#lib/types/railway-model.ts';

const commands = vi.hoisted(() => ({
  getManufacturerLogos: vi.fn(),
  getRailwayModelImage: vi.fn().mockResolvedValue(null)
}));
vi.mock('#lib/bindings.ts', () => ({ commands }));
vi.mock('#lib/tauri-logger.ts', () => ({
  log: { debug: vi.fn(), info: vi.fn(), warn: vi.fn(), error: vi.fn() }
}));

const ACME = 'trn:manufacturer:acme';
const symbol = '<symbol id="logo-acme" viewBox="0 18 280 136"><path d="M0 0h1"/></symbol>';

const logo = () => screen.queryByTestId('manufacturer-logo');

beforeEach(async () => {
  commands.getManufacturerLogos.mockResolvedValue([{ manufacturerId: ACME, symbol }]);
  await manufacturerLogos.load();
});

describe('ManufacturerLogo', () => {
  it('refers to the symbol, in its proportions', () => {
    render(ManufacturerLogo, { manufacturerId: ACME, label: 'ACME' });

    expect(logo()?.querySelector('svg')).toHaveAttribute('viewBox', '0 0 280 136');
    expect(logo()?.querySelector('svg')?.style.height).toMatch(/^98\.\d+%$/);
    expect(logo()?.querySelector('use')).toHaveAttribute('href', '#logo-acme');
    expect(screen.getByRole('img', { name: 'ACME' })).toBe(logo());
  });

  it.each(['trn:manufacturer:other', null, undefined])('shows nothing for %s', (manufacturerId) => {
    render(ManufacturerLogo, { manufacturerId, label: 'Other' });
    expect(logo()).not.toBeInTheDocument();
  });

  it('keeps what it has when the logos can not be loaded', async () => {
    commands.getManufacturerLogos.mockRejectedValue(new Error('no database'));
    await expect(manufacturerLogos.load()).resolves.toBeUndefined();
    expect(manufacturerLogos.find(ACME)).not.toBeNull();
  });
});

it('puts the symbols into the page once', () => {
  const { container } = render(LogoSprite);
  expect(container.querySelectorAll('#logo-acme')).toHaveLength(1);
});

describe('where a model is shown', () => {
  it.each([
    [ACME, true],
    ['trn:manufacturer:other', false]
  ])('replaces the name on the card of the collection for %s: %s', (manufacturerId, hasLogo) => {
    const model: RailwayModelCardData = {
      id: 'model',
      manufacturerId,
      manufacturer: 'ACME',
      productCode: '60100',
      scale: 'H0',
      powerMethod: null,
      era: null,
      purchaseDate: null,
      photoUrl: null,
      unitCount: null,
      digitalFeatures: []
    };
    render(RailwayModelPreviewCard, { model });

    expect(logo() !== null).toBe(hasLogo);
    expect(screen.queryByText('ACME') === null).toBe(hasLogo);
    // Only a name needs a separator before the product code
    expect(screen.queryByText('·') === null).toBe(hasLogo);
    expect(screen.getByText('60100')).toBeInTheDocument();
  });

  it.each([
    [ACME, 'A description', 'A description'],
    [ACME, '', '60100'],
    ['trn:manufacturer:other', 'A description', 'A description'],
    ['trn:manufacturer:other', '', 'ACME 60100']
  ])(
    'names the manufacturer once on the page of the model, for %s with the description "%s"',
    (manufacturerId, description, title) => {
      const model = {
        id: 'model',
        manufacturer_id: manufacturerId,
        manufacturer: 'ACME',
        product_code: '60100',
        description,
        descriptionLang: 'en',
        rolling_stock: []
      } as unknown as RailwayModel;
      const { container } = render(RailwayModelCardHeader, { model });

      const hasLogo = manufacturerId === ACME;
      expect(logo() !== null).toBe(hasLogo);
      expect(screen.getByRole('heading')).toHaveTextContent(new RegExp(`^${title}$`));
      expect(container.textContent.split('ACME')).toHaveLength(hasLogo ? 1 : 2);
    }
  );
});

describe('ProductMaker', () => {
  it('shows the logo in place of the name, which is still read out', () => {
    render(ProductMaker, { manufacturerId: ACME, manufacturerName: 'ACME', productCode: '60124' });
    expect(screen.getByRole('img', { name: 'ACME' })).toBe(logo());
    expect(screen.queryByText('ACME')).not.toBeInTheDocument();
    expect(screen.getByText('60124')).toBeInTheDocument();
  });

  it('keeps the name of a manufacturer without a logo', () => {
    const manufacturerId = 'trn:manufacturer:other';
    render(ProductMaker, { manufacturerId, manufacturerName: 'Other', productCode: '1' });
    expect(logo()).not.toBeInTheDocument();
    expect(screen.getByText('Other')).toBeInTheDocument();
  });
});
