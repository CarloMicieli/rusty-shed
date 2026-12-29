import { beforeEach, describe, expect, it, vi } from 'vitest';
import { render, screen } from '@testing-library/svelte';
import ManufacturerLogo from '#lib/components/ManufacturerLogo.svelte';
import ManufacturerLogoSprite from '#lib/components/ManufacturerLogoSprite.svelte';
import RailwayModelCardHeader from '#lib/features/catalog/components/RailwayModelCardHeader.svelte';
import RailwayModelPreviewCard from '#lib/features/catalog/components/RailwayModelPreviewCard.svelte';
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
    render(ManufacturerLogo, { manufacturerId: ACME });

    expect(logo()?.querySelector('svg')).toHaveAttribute('viewBox', '0 0 280 136');
    expect(logo()?.querySelector('use')).toHaveAttribute('href', '#logo-acme');
    expect(logo()).toHaveAttribute('aria-hidden', 'true');
  });

  it.each(['trn:manufacturer:other', null, undefined])('shows nothing for %s', (manufacturerId) => {
    render(ManufacturerLogo, { manufacturerId });
    expect(logo()).not.toBeInTheDocument();
  });

  it('keeps what it has when the logos can not be loaded', async () => {
    commands.getManufacturerLogos.mockRejectedValue(new Error('no database'));
    await expect(manufacturerLogos.load()).resolves.toBeUndefined();
    expect(manufacturerLogos.find(ACME)).not.toBeNull();
  });
});

it('puts the symbols into the page once', () => {
  const { container } = render(ManufacturerLogoSprite);
  expect(container.querySelectorAll('#logo-acme')).toHaveLength(1);
});

describe('where a model is shown', () => {
  it('is on the card of the collection', () => {
    const model: RailwayModelCardData = {
      id: 'model',
      manufacturerId: ACME,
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

    expect(logo()).toBeInTheDocument();
    expect(screen.getByText('ACME')).toBeInTheDocument();
  });

  it.each(['A description', ''])(
    'is on the page of the model with the description "%s"',
    (text) => {
      const model = {
        id: 'model',
        manufacturer_id: ACME,
        manufacturer: 'ACME',
        product_code: '60100',
        description: text,
        descriptionLang: 'en',
        rolling_stock: []
      } as unknown as RailwayModel;
      render(RailwayModelCardHeader, { model });

      expect(logo()).toBeInTheDocument();
    }
  );
});
