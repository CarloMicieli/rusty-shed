import type { ManufacturerLogo } from '#lib/bindings.ts';
import { getManufacturerLogos } from '#lib/services/manufacturer-logos.ts';
import { logged } from '#lib/shared/services/index.ts';

export interface LogoReference {
  /** The id of the symbol in the page */
  symbolId: string;
  width: number;
  height: number;
}

function toReference({ manufacturerId, symbol }: ManufacturerLogo): LogoReference | null {
  const [, box] = /viewBox="([^"]+)"/.exec(symbol) ?? [];
  const [, , width, height] = box?.split(' ').map(Number) ?? [];
  if (!width || !height) return null;
  return { symbolId: `logo-${manufacturerId.split(':').at(-1)}`, width, height };
}

/** The logos that come with the app. They never change while it runs. */
class ManufacturerLogos {
  #logos = $state.raw<ManufacturerLogo[]>([]);
  readonly #references = $derived(
    new Map(this.#logos.map((logo) => [logo.manufacturerId, toReference(logo)]))
  );

  /** The markup of all the symbols, which the page has once */
  readonly symbols = $derived(this.#logos.map(({ symbol }) => symbol).join(''));

  /** When it fails, manufacturers are shown by their name only */
  async load(): Promise<void> {
    const logos = await logged(
      '[ManufacturerLogos] Failed to load the logos',
      getManufacturerLogos()
    );
    if (logos.ok) this.#logos = logos.data;
  }

  find(manufacturerId: string | null | undefined): LogoReference | null {
    return (manufacturerId && this.#references.get(manufacturerId)) || null;
  }
}

export const manufacturerLogos = new ManufacturerLogos();
