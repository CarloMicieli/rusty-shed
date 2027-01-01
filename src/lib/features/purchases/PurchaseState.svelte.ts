import type { RecordPurchaseArgs } from '#lib/bindings.ts';
import type { SelectOption } from '#lib/types/select-option.ts';
import { decoderLabel, interfaceLabel } from '#lib/features/dcc-management/index.ts';
import { publicationTitle, type PublicationsState } from '#lib/features/publications/index.ts';
import type { PurchaseKind } from '#lib/schemas/purchase-form.ts';
import type { SafeResult } from '#lib/shared/domain/index.ts';
import { logged } from '#lib/shared/services/index.ts';
import * as service from './services/PurchaseService';
import type { CreatedKind, PurchaseChoices, StockKind } from './services/PurchaseService';

type ProductKind = Exclude<PurchaseKind, 'RAILWAY_MODEL'>;

/** A manufacturer or a seller */
interface Party {
  id: string;
  name: string;
  isFavourite?: boolean;
}

/** What can be chosen in a purchase, and the recording of it */
export class PurchaseState {
  #manufacturers = $state.raw<Party[]>([]);
  #sellers = $state.raw<Party[]>([]);
  #decoders = $state.raw<PurchaseChoices['decoders']>([]);
  #inventories = $state.raw<Record<StockKind, SelectOption[]>>({ TRACK: [], SCENERY: [] });
  #products = $state.raw<Record<CreatedKind, SelectOption[]>>({
    TRACK: [],
    SCENERY: [],
    SPARE_PART: []
  });
  readonly #library: PublicationsState;

  /** A publication is bought only once */
  readonly #publicationOptions = $derived.by(() =>
    (this.#library.publications ?? [])
      .filter(({ purchase }) => !purchase)
      .map(({ publication }) => ({ value: publication.id, label: publicationTitle(publication) }))
  );

  readonly #decoderOptions = $derived(
    this.#decoders.map(({ id, manufacturerId, productCode, decoderType, decoderInterface }) => {
      const manufacturer =
        this.#manufacturers.find((other) => other.id === manufacturerId)?.name ?? manufacturerId;
      return {
        value: id,
        label: [
          decoderLabel(manufacturer, productCode, decoderType),
          interfaceLabel(decoderInterface)
        ]
          .filter(Boolean)
          .join(' · ')
      };
    })
  );

  /** Whoever creates it also loads the publications, which are not its own */
  constructor(publications: PublicationsState) {
    this.#library = publications;
  }

  get manufacturers(): Party[] {
    return this.#manufacturers;
  }

  get sellers(): Party[] {
    return this.#sellers;
  }

  products(kind: ProductKind): SelectOption[] {
    if (kind === 'PUBLICATION') return this.#publicationOptions;
    return kind === 'DECODER' ? this.#decoderOptions : this.#products[kind];
  }

  inventories(kind: StockKind): SelectOption[] {
    return this.#inventories[kind];
  }

  /** The inventory to start with: blank to choose one, null when none exists yet */
  firstInventory(kind: PurchaseKind): string | null {
    if (kind !== 'TRACK' && kind !== 'SCENERY') return '';
    const inventories = this.#inventories[kind];
    return inventories.length > 1 ? '' : (inventories[0]?.value ?? null);
  }

  /** Returns the first failure: a purchase can't be entered when a list is missing */
  async load(): Promise<SafeResult<unknown>> {
    const results = await Promise.all([
      this.#loadChoices(),
      this.loadProducts('TRACK'),
      this.loadProducts('SCENERY'),
      this.loadProducts('SPARE_PART'),
      this.#loadInventories('TRACK'),
      this.#loadInventories('SCENERY')
    ]);
    return results.find((result) => !result.ok) ?? results[0];
  }

  async #loadChoices(): Promise<SafeResult<unknown>> {
    const result = await logged(
      '[Purchases] Failed to load the choices',
      service.getPurchaseChoices()
    );
    if (result.ok) {
      this.#manufacturers = result.data.manufacturers;
      this.#sellers = result.data.sellers;
      this.#decoders = result.data.decoders;
    }
    return result;
  }

  async loadDecoders(): Promise<SafeResult<unknown>> {
    const result = await logged('[Purchases] Failed to load the decoders', service.getDecoders());
    if (result.ok) this.#decoders = result.data;
    return result;
  }

  async loadProducts(kind: CreatedKind): Promise<SafeResult<unknown>> {
    const result = await logged(
      '[Purchases] Failed to load the products',
      service.getProducts(kind)
    );
    if (result.ok) this.#products = { ...this.#products, [kind]: result.data };
    return result;
  }

  async #loadInventories(kind: StockKind): Promise<SafeResult<unknown>> {
    const result = await logged(
      '[Purchases] Failed to load the inventories',
      service.getInventories(kind)
    );
    if (result.ok) this.#inventories = { ...this.#inventories, [kind]: result.data };
    return result;
  }

  /** Returns the id of the new inventory, which can be chosen from then on */
  async createInventory(
    kind: StockKind,
    name: string,
    description: string
  ): Promise<SafeResult<string>> {
    const result = await logged(
      '[Purchases] Failed to create the inventory',
      service.createInventory(kind, name, description)
    );
    if (result.ok) {
      const inventories = [...this.#inventories[kind], { value: result.data, label: name }];
      this.#inventories = { ...this.#inventories, [kind]: inventories };
    }
    return result;
  }

  /** Makes a manufacturer that was just created available */
  addManufacturer({ id, name }: Party): void {
    this.#manufacturers = [...this.#manufacturers, { id, name }];
  }

  /** Makes a seller that was just created available */
  addSeller({ id, name }: Party): void {
    this.#sellers = [...this.#sellers, { id, name }];
  }

  record(args: RecordPurchaseArgs): Promise<SafeResult<unknown>> {
    return logged('[Purchases] Failed to save', service.recordPurchase(args));
  }
}
