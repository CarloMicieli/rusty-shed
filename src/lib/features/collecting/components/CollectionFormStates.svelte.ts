import type {
  CatalogueModelView_Serialize,
  LookupCatalogueModelArgs,
  Manufacturer,
  SellerView,
  StoredModelView_Serialize
} from '#lib/bindings.ts';
import {
  findStoredModel,
  getNewModelOptions,
  getSellers,
  lookUpModel
} from '../services/CollectionService';

/** What can be chosen in the form of a new model */
export class NewModelFormOptions {
  #manufacturers = $state.raw<Manufacturer[]>([]);
  #sellers = $state.raw<SellerView[]>([]);
  #hasFailed = $state(false);
  #request = 0;

  get manufacturers(): Manufacturer[] {
    return this.#manufacturers;
  }

  get sellers(): SellerView[] {
    return this.#sellers;
  }

  get hasFailed(): boolean {
    return this.#hasFailed;
  }

  async load(): Promise<void> {
    const request = ++this.#request;
    this.#hasFailed = false;
    const result = await getNewModelOptions();
    if (request !== this.#request) return;
    this.#hasFailed = !result.ok;
    if (!result.ok) {
      console.error('[Collection] Failed to load the form:', result.error);
      return;
    }
    this.#manufacturers = result.data.manufacturers;
    this.#sellers = result.data.sellers;
  }

  /** Offers a manufacturer that was just created */
  addManufacturer(manufacturer: Manufacturer): void {
    this.#manufacturers = [...this.#manufacturers, manufacturer];
  }

  /** Offers a seller that was just created */
  addSeller(seller: SellerView): void {
    this.#sellers = [...this.#sellers, seller];
  }
}

/** Who a model can be bought from, or sold to */
export class SellerOptions {
  #sellers = $state.raw<SellerView[]>([]);
  #hasFailed = $state(false);
  #request = 0;

  get sellers(): SellerView[] {
    return this.#sellers;
  }

  get hasFailed(): boolean {
    return this.#hasFailed;
  }

  async load(): Promise<void> {
    const request = ++this.#request;
    this.#hasFailed = false;
    const result = await getSellers();
    if (request !== this.#request) return;
    this.#hasFailed = !result.ok;
    if (result.ok) this.#sellers = result.data;
    else console.error('[Collection] Failed to load the sellers:', result.error);
  }
}

/** Looks for a model among those that are stored. Only the last search has an answer. */
export class StoredModelFinder {
  #request = 0;

  async find(args: LookupCatalogueModelArgs): Promise<StoredModelView_Serialize | null> {
    const request = ++this.#request;
    const result = await findStoredModel(args.manufacturerId, args.productCode);
    if (request !== this.#request) return null;
    if (result.ok) return result.data;
    // The form works without it: a model that is stored is found again when it is saved
    console.error('[Collection] Failed to look for a stored model:', result.error);
    return null;
  }

  cancel(): void {
    this.#request++;
  }
}

type LookupOutcome = { status: 'loading' | 'success' } | { status: 'error'; error: unknown };

/**
 * Looks for the model of a form in the online catalogue. The outcome belongs to the model it was
 * asked for: it no longer shows, or applies, once the manufacturer or the product code change.
 */
export class CatalogueLookupState {
  readonly #source: () => { manufacturerId: string | null; productCode: string };
  #lookup = $state.raw<{ key: string; outcome: LookupOutcome } | null>(null);
  #isStopped = false;

  readonly #args: LookupCatalogueModelArgs | null = $derived.by(() => {
    const { manufacturerId, productCode } = this.#source();
    const code = productCode.trim();
    return manufacturerId && code ? { manufacturerId, productCode: code } : null;
  });
  readonly #key = $derived(
    this.#args ? `${this.#args.manufacturerId}/${this.#args.productCode}` : ''
  );
  readonly outcome: LookupOutcome | null = $derived(
    this.#lookup?.key === this.#key ? this.#lookup.outcome : null
  );
  readonly canLookUp: boolean = $derived(this.#args !== null);
  readonly isLoading: boolean = $derived(this.outcome?.status === 'loading');

  constructor(source: () => { manufacturerId: string | null; productCode: string }) {
    this.#source = source;
  }

  /** `onFound` applies the model, or returns false when the user keeps their own details */
  async lookUp(onFound: (model: CatalogueModelView_Serialize) => boolean): Promise<void> {
    if (!this.#args || this.isLoading) return;

    const key = this.#key;
    const request = { key, outcome: { status: 'loading' } as const };
    this.#lookup = request;
    const result = await lookUpModel(this.#args);
    if (this.#isStopped || this.#lookup !== request || this.#key !== key) return;

    if (!result.ok) {
      this.#lookup = { key, outcome: { status: 'error', error: result.error } };
    } else {
      this.#lookup = onFound(result.data) ? { key, outcome: { status: 'success' } } : null;
    }
  }

  /** Ignores an answer that arrives after the form is gone */
  stop(): void {
    this.#isStopped = true;
  }
}
