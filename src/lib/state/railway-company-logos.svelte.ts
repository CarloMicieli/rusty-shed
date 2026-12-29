import type { RailwayCompanyLogo } from '#lib/bindings.ts';
import { getRailwayCompanyLogos } from '#lib/services/railway-company-logos.ts';
import { logged } from '#lib/shared/services/index.ts';
import { firstEpochNumber } from '#lib/utils/epochs.ts';
import { toLogoReference, type LogoReference } from '#lib/utils/logo-reference.ts';

/** The logos that come with the app. They never change while it runs. */
class RailwayCompanyLogos {
  #logos = $state.raw<RailwayCompanyLogo[]>([]);
  readonly #references = $derived(
    this.#logos.map((logo) => ({ ...logo, reference: toLogoReference(logo.symbol) }))
  );

  /** The markup of all the symbols, which the page has once */
  readonly symbols = $derived(this.#logos.map(({ symbol }) => symbol).join(''));

  /** When it fails, railway companies are shown by their name only */
  async load(): Promise<void> {
    const logos = await logged(
      '[RailwayCompanyLogos] Failed to load the logos',
      getRailwayCompanyLogos()
    );
    if (logos.ok) this.#logos = logos.data;
  }

  /** The logo of the company in an epoch, or its fallback when that epoch has none */
  find(
    companyId: string | null | undefined,
    epoch: string | null | undefined
  ): LogoReference | null {
    const logos = this.#references.filter((logo) => logo.railwayCompanyId === companyId);
    const wanted = epoch ? firstEpochNumber(epoch) : null;
    const ofEpoch = logos.find(
      ({ firstEpoch, lastEpoch }) =>
        wanted && firstEpoch && lastEpoch && firstEpoch <= wanted && wanted <= lastEpoch
    );
    return (ofEpoch ?? logos.find(({ firstEpoch }) => !firstEpoch))?.reference ?? null;
  }
}

export const railwayCompanyLogos = new RailwayCompanyLogos();
