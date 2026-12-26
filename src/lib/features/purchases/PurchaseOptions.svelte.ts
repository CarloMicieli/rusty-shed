import { commands } from '#lib/bindings.ts';
import type { Manufacturer, Seller } from '#lib/bindings.ts';
import type { SelectOption } from '#lib/components/SearchableSelect.svelte';
import {
  decoderLabel,
  interfaceLabel
} from '#lib/features/dcc-management/utils/digital-vehicles.ts';
import type { PublicationsState } from '#lib/features/publications/index.ts';
import { publicationTitle } from '#lib/features/publications/utils/publications.ts';
import {
  createSceneryInventory,
  getSceneryInventories,
  getSceneryProducts,
  sceneryTitle
} from '#lib/features/scenery-inventory/index.ts';
import type { SparePartsService } from '#lib/features/spare-parts/index.ts';
import { spareProductTitle } from '#lib/features/spare-parts/utils/spare-parts.ts';
import {
  createTrackInventory,
  getTrackInventories,
  getTrackProducts,
  trackTitle
} from '#lib/features/track-inventory/index.ts';
import type { PurchaseKind } from '#lib/schemas/purchase-form.ts';
import { getErrorMessage, type SafeResult } from '#lib/shared/domain/index.ts';

type ProductKind = Exclude<PurchaseKind, 'RAILWAY_MODEL'>;
type StockKind = 'TRACK' | 'SCENERY';

interface Services {
  publications: PublicationsState;
  spareParts: SparePartsService;
}

const toOption = ({ id, name }: { id: string; name: string }): SelectOption => ({
  value: id,
  label: name
});

/** The other calls of this class reject, so a returned failure does the same */
async function orThrow<T>(call: Promise<SafeResult<T>>): Promise<T> {
  const result = await call;
  if (!result.ok) throw new Error(getErrorMessage(result.error));
  return result.data;
}

/** What can be chosen in a purchase */
export class PurchaseOptions {
  manufacturers = $state.raw<Pick<Manufacturer, 'id' | 'name'>[]>([]);
  sellers = $state.raw<Pick<Seller, 'id' | 'name'>[]>([]);
  #inventories = $state.raw<Record<StockKind, SelectOption[]>>({ TRACK: [], SCENERY: [] });
  #products = $state.raw<Record<Exclude<ProductKind, 'PUBLICATION'>, SelectOption[]>>({
    DECODER: [],
    TRACK: [],
    SCENERY: [],
    SPARE_PART: []
  });
  readonly #services: Services;

  /** A publication is bought only once */
  readonly #publications = $derived.by(() =>
    (this.#services.publications.publications ?? [])
      .filter(({ purchase }) => !purchase)
      .map(({ publication }) => ({
        value: publication.id,
        label: publicationTitle(publication)
      }))
  );

  constructor(services: Services) {
    this.#services = services;
  }

  async load(): Promise<void> {
    const [manufacturers, sellers, decoders, tracks, scenery, spareParts] = await Promise.all([
      commands.getManufacturers(),
      commands.getSellers(),
      commands.getDecoders(),
      this.#loadProducts('TRACK'),
      this.#loadProducts('SCENERY'),
      this.#loadProducts('SPARE_PART'),
      this.loadInventories('TRACK'),
      this.loadInventories('SCENERY'),
      this.#services.publications.load()
    ]);
    // The state keeps its failure instead of throwing it
    if (this.#services.publications.error) throw new Error(this.#services.publications.error);
    this.manufacturers = manufacturers;
    this.sellers = sellers;
    const nameOf = (id: string) => manufacturers.find((other) => other.id === id)?.name ?? id;
    this.#products = {
      DECODER: decoders.map((decoder) => ({
        value: decoder.id,
        label: [
          decoderLabel(nameOf(decoder.manufacturerId), decoder.productCode, decoder.decoderType),
          interfaceLabel(decoder.decoderInterface)
        ]
          .filter(Boolean)
          .join(' · ')
      })),
      TRACK: tracks,
      SCENERY: scenery,
      SPARE_PART: spareParts
    };
  }

  products(kind: ProductKind): SelectOption[] {
    return kind === 'PUBLICATION' ? this.#publications : this.#products[kind];
  }

  inventories(kind: StockKind): SelectOption[] {
    return this.#inventories[kind];
  }

  /** The inventory to start with: there is nothing to choose when there is only one */
  onlyInventory(kind: PurchaseKind): string {
    if (kind !== 'TRACK' && kind !== 'SCENERY') return '';
    const inventories = this.#inventories[kind];
    return inventories.length === 1 ? inventories[0].value : '';
  }

  async reloadProducts(kind: 'TRACK' | 'SCENERY' | 'SPARE_PART'): Promise<void> {
    const products = await this.#loadProducts(kind);
    this.#products = { ...this.#products, [kind]: products };
  }

  async loadInventories(kind: StockKind): Promise<void> {
    const inventories: { id: string; name: string }[] = await (kind === 'TRACK'
      ? orThrow(getTrackInventories())
      : orThrow(getSceneryInventories()));
    this.#inventories = { ...this.#inventories, [kind]: inventories.map(toOption) };
  }

  /** Returns the id of the new inventory */
  async createInventory(kind: StockKind, name: string, description: string): Promise<string> {
    const args = { name, description: description || null };
    const id = await orThrow(
      kind === 'TRACK' ? createTrackInventory(args) : createSceneryInventory(args)
    );
    await this.loadInventories(kind);
    return id;
  }

  async #loadProducts(kind: 'TRACK' | 'SCENERY' | 'SPARE_PART'): Promise<SelectOption[]> {
    switch (kind) {
      case 'TRACK':
        return (await orThrow(getTrackProducts())).map((product) => ({
          value: product.track_id,
          label: trackTitle(product)
        }));
      case 'SCENERY':
        return (await orThrow(getSceneryProducts())).map((product) => ({
          value: product.id,
          label: sceneryTitle(product)
        }));
      case 'SPARE_PART':
        return (await this.#services.spareParts.fetchProducts()).map((product) => ({
          value: product.id,
          label: spareProductTitle(product)
        }));
    }
  }
}
