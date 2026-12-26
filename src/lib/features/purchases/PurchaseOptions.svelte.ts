import { commands } from '#lib/bindings.ts';
import type { Language, Manufacturer, Seller } from '#lib/bindings.ts';
import type { SelectOption } from '#lib/components/SearchableSelect.svelte';
import {
  decoderLabel,
  interfaceLabel
} from '#lib/features/dcc-management/utils/digital-vehicles.ts';
import type { PublicationsState } from '#lib/features/publications/index.ts';
import { publicationTitle } from '#lib/features/publications/utils/publications.ts';
import type { SceneryInventoryService } from '#lib/features/scenery-inventory/index.ts';
import { sceneryTitle } from '#lib/features/scenery-inventory/utils/scenery-items.ts';
import type { SparePartsService } from '#lib/features/spare-parts/index.ts';
import { spareProductTitle } from '#lib/features/spare-parts/utils/spare-parts.ts';
import type { TrackInventoryService } from '#lib/features/track-inventory/index.ts';
import { trackTitle } from '#lib/features/track-inventory/utils/track-items.ts';
import type { PurchaseKind } from '#lib/schemas/purchase-form.ts';

type ProductKind = Exclude<PurchaseKind, 'RAILWAY_MODEL'>;
type StockKind = 'TRACK' | 'SCENERY';

interface Services {
  publications: PublicationsState;
  tracks: TrackInventoryService;
  scenery: SceneryInventoryService;
  spareParts: SparePartsService;
}

const toOption = ({ id, name }: { id: string; name: string }): SelectOption => ({
  value: id,
  label: name
});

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
  readonly #lang: Language;

  /** A publication is bought only once */
  readonly #publications = $derived.by(() =>
    (this.#services.publications.publications ?? [])
      .filter(({ purchase }) => !purchase)
      .map(({ publication }) => ({
        value: publication.id,
        label: publicationTitle(publication)
      }))
  );

  constructor(services: Services, lang: Language) {
    this.#services = services;
    this.#lang = lang;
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
    const { tracks, scenery } = this.#services;
    const service = kind === 'TRACK' ? tracks : scenery;
    const inventories = (await service.fetchInventories()).map(toOption);
    this.#inventories = { ...this.#inventories, [kind]: inventories };
  }

  /** Returns the id of the new inventory */
  async createInventory(kind: StockKind, name: string, description: string): Promise<string> {
    const { tracks, scenery } = this.#services;
    const service = kind === 'TRACK' ? tracks : scenery;
    const id = await service.createInventory({ name, description: description || null });
    await this.loadInventories(kind);
    return id;
  }

  async #loadProducts(kind: 'TRACK' | 'SCENERY' | 'SPARE_PART'): Promise<SelectOption[]> {
    const { tracks, scenery, spareParts } = this.#services;
    switch (kind) {
      case 'TRACK':
        return (await tracks.fetchProducts(this.#lang)).map((product) => ({
          value: product.track_id,
          label: trackTitle(product)
        }));
      case 'SCENERY':
        return (await scenery.fetchProducts(this.#lang)).map((product) => ({
          value: product.id,
          label: sceneryTitle(product)
        }));
      case 'SPARE_PART':
        return (await spareParts.fetchProducts()).map((product) => ({
          value: product.id,
          label: spareProductTitle(product)
        }));
    }
  }
}
