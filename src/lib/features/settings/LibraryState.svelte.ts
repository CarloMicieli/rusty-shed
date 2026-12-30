import { createContext } from 'svelte';
import type { QuickAddEntity, QuickAddValues } from '#lib/features/quick-add/index.ts';
import type { NormalizedError, SafeResult } from '#lib/shared/domain/index.ts';
import { logged } from '#lib/shared/services/index.ts';
import type { LibraryEntityRow, LibraryTab } from './library-types';
import * as service from './services/LibraryService';

/**
 * The manufacturers, railway companies and sellers of the settings page.
 *
 * The root layout keeps it, so the tab and the search are still there after visiting other pages.
 */
export class LibraryState {
  #manufacturers = $state.raw<LibraryEntityRow[] | null>(null);
  #railwayCompanies = $state.raw<LibraryEntityRow[] | null>(null);
  #sellers = $state.raw<LibraryEntityRow[] | null>(null);
  #error = $state.raw<NormalizedError | null>(null);
  #isLoading = $state(false);
  #request = 0;
  #latestLoad: Promise<void> = Promise.resolve();
  readonly #onChanged: () => void;

  tab = $state<LibraryTab>('manufacturers');
  query = $state('');

  readonly visible = $derived.by(() => {
    const query = this.query.trim().toLowerCase();
    return (
      this.rows?.filter((row) =>
        `${row.name} ${row.countryCode ?? ''}`.toLowerCase().includes(query)
      ) ?? null
    );
  });

  /** `onChanged` is called after a change is saved: other features show these names too */
  constructor(onChanged: () => void = () => {}) {
    this.#onChanged = onChanged;
  }

  /** Those of the open tab. Null until they are loaded for the first time. */
  get rows(): LibraryEntityRow[] | null {
    switch (this.tab) {
      case 'manufacturers':
        return this.#manufacturers;
      case 'railwayCompanies':
        return this.#railwayCompanies;
      case 'sellers':
        return this.#sellers;
    }
  }

  /** Why the last load failed, also when it did for one of the lists. What it lacks is kept. */
  get error(): NormalizedError | null {
    return this.#error;
  }

  get isLoading(): boolean {
    return this.#isLoading;
  }

  load(): Promise<void> {
    this.#latestLoad = this.#load(++this.#request);
    return this.#latestLoad;
  }

  async #load(request: number): Promise<void> {
    this.#isLoading = true;
    const [manufacturers, railwayCompanies, sellers] = await Promise.all([
      logged('[Library] Failed to load the manufacturers', service.getManufacturers()),
      logged('[Library] Failed to load the railway companies', service.getRailwayCompanies()),
      logged('[Library] Failed to load the sellers', service.getSellers())
    ]);
    // Callers read the state afterwards, so they wait for the newer load that replaced this one
    if (request !== this.#request) return this.#latestLoad;

    this.#isLoading = false;
    if (manufacturers.ok) this.#manufacturers = manufacturers.data;
    if (railwayCompanies.ok) this.#railwayCompanies = railwayCompanies.data;
    if (sellers.ok) this.#sellers = sellers.data;
    const failed = [manufacturers, railwayCompanies, sellers].find((result) => !result.ok);
    this.#error = failed && !failed.ok ? failed.error : null;
  }

  // The changes below are for the open tab, and load everything again once they are saved.

  /** The form that calls it logs a failure */
  async update(row: LibraryEntityRow, values: QuickAddValues): Promise<SafeResult<QuickAddEntity>> {
    const save = {
      manufacturers: service.updateManufacturer,
      railwayCompanies: service.updateRailwayCompany,
      sellers: service.updateSeller
    }[this.tab];
    return this.#thenLoad<QuickAddEntity>(save(row, values));
  }

  delete(id: string): Promise<SafeResult<null>> {
    const remove = {
      manufacturers: service.deleteManufacturer,
      railwayCompanies: service.deleteRailwayCompany,
      sellers: service.deleteSeller
    }[this.tab];
    return this.#thenLoad(logged('[Library] Failed to delete', remove(id)));
  }

  /** Adds to the favourites, or removes from them */
  setFavourite(id: string, isFavourite: boolean): Promise<SafeResult<null>> {
    const save = {
      manufacturers: service.setManufacturerFavourite,
      railwayCompanies: service.setRailwayCompanyFavourite,
      sellers: service.setSellerFavourite
    }[this.tab];
    return this.#thenLoad(logged('[Library] Failed to change a favourite', save(id, isFavourite)));
  }

  /** Moves everything from the source to the target, and deletes the source. Not for companies. */
  merge(sourceId: string, targetId: string): Promise<SafeResult<{ relinkedCount: number }>> {
    const merge = this.tab === 'manufacturers' ? service.mergeManufacturers : service.mergeSellers;
    return this.#thenLoad<{ relinkedCount: number }>(
      logged('[Library] Failed to merge', merge(sourceId, targetId))
    );
  }

  async #thenLoad<T>(change: Promise<SafeResult<T>>): Promise<SafeResult<T>> {
    const result = await change;
    if (result.ok) {
      this.#onChanged();
      await this.load();
    }
    return result;
  }
}

export const [getLibraryContext, setLibraryContext] = createContext<LibraryState>();
