import { createContext } from 'svelte';
import type {
  CreatePublicationArgs,
  MagazineSeriesView,
  Ownership,
  PublicationArgs,
  PublicationPurchase,
  PublicationView,
  SellerView
} from '#lib/bindings.ts';
import type { NormalizedError, SafeResult } from '#lib/shared/domain/index.ts';
import { logged } from '#lib/shared/services/index.ts';
import { FacetFilters } from '#lib/state/facet-filters.svelte.ts';
import { clearCachedImage } from '#lib/state/image-cache.ts';
import { regionalManager } from '#lib/state/regional.svelte.ts';
import { toggledSort, type Sort } from '#lib/utils/sorting.ts';
import * as service from './services/PublicationsService';
import {
  groupBySeries,
  PUBLICATION_FACETS,
  searchPublications,
  sortPublications,
  type PublicationColumn
} from './utils/publications';

/**
 * The books and magazine issues, with the filters of their page.
 *
 * The root layout keeps it, so the filters are still there after visiting other pages.
 */
export class PublicationsState {
  #library = $state.raw<service.Library | null>(null);
  #error = $state.raw<NormalizedError | null>(null);
  #isLoading = $state(false);
  #request = 0;
  #latestLoad: Promise<void> = Promise.resolve();

  query = $state('');
  readonly filters = new FacetFilters<PublicationView>(
    () => this.#library?.publications ?? [],
    PUBLICATION_FACETS
  );
  #sort = $state.raw<Sort<PublicationColumn>>({ key: 'title', descending: false });
  bySeries = $state(false);

  readonly visible = $derived(
    sortPublications(
      searchPublications(this.#library?.publications ?? [], this.query).filter((view) =>
        this.filters.matches(view)
      ),
      this.#sort
    )
  );
  readonly groups = $derived(groupBySeries(this.visible, this.series, regionalManager.locale));

  /** Null until they are loaded for the first time */
  get publications(): PublicationView[] | null {
    return this.#library?.publications ?? null;
  }

  get series(): MagazineSeriesView[] {
    return this.#library?.series ?? [];
  }

  get sort(): Sort<PublicationColumn> {
    return this.#sort;
  }

  /** Whether the search or a filter is in use */
  get hasActiveFilters(): boolean {
    return this.query.trim() !== '' || this.filters.isActive;
  }

  /** Why the last load failed. The publications of the load before are kept. */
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
    const result = await logged('[Publications] Failed to load', service.getLibrary());
    // Callers read the state afterwards, so they wait for the newer load that replaced this one
    if (request !== this.#request) return this.#latestLoad;

    this.#isLoading = false;
    this.#error = result.ok ? null : result.error;
    if (result.ok) this.#library = result.data;
  }

  /** Sorts by a column, or reverses the order when it is sorted by it already */
  toggleSort(column: PublicationColumn): void {
    this.#sort = toggledSort(this.#sort, column);
  }

  clearFilters(): void {
    this.query = '';
    this.filters.clear();
  }

  loadSellers(): Promise<SafeResult<SellerView[]>> {
    return logged('[Publications] Failed to load the sellers', service.getSellers());
  }

  // The changes below load everything again once they are saved

  /** `isComplete` is false when only the cover could not be saved: the publication is kept */
  async create(
    publication: CreatePublicationArgs,
    cover: service.CoverFile | null
  ): Promise<SafeResult<{ id: string; isComplete: boolean }>> {
    const created = await logged(
      '[Publications] Failed to create',
      service.createPublication(publication)
    );
    if (!created.ok) return created;

    const id = created.data;
    const uploaded =
      cover &&
      (await logged('[Publications] Failed to save the cover', service.uploadCover(id, cover)));
    await this.load();
    return { ok: true, data: { id, isComplete: uploaded?.ok ?? true } };
  }

  update(id: string, publication: PublicationArgs): Promise<SafeResult<unknown>> {
    return this.#thenLoad('update', service.updatePublication(id, publication));
  }

  setOwnership(id: string, ownership: Ownership | null): Promise<SafeResult<unknown>> {
    return this.#thenLoad('change the status', service.setOwnership(id, ownership));
  }

  /** Corrects the purchase of an owned publication, or removes it */
  setPurchase(id: string, purchase: PublicationPurchase | null): Promise<SafeResult<unknown>> {
    return this.#thenLoad('change the purchase', service.setPurchase(id, purchase));
  }

  async delete(id: string): Promise<SafeResult<unknown>> {
    const result = await this.#thenLoad('delete', service.deletePublication(id));
    // A publication added later may get the same id
    if (result.ok) clearCachedImage(id);
    return result;
  }

  renameSeries(id: string, newName: string): Promise<SafeResult<unknown>> {
    return this.#thenLoad('rename the magazine', service.renameSeries(id, newName));
  }

  async #thenLoad<T>(what: string, change: Promise<SafeResult<T>>): Promise<SafeResult<T>> {
    const result = await logged(`[Publications] Failed to ${what}`, change);
    if (result.ok) await this.load();
    return result;
  }
}

export const [getPublicationsContext, setPublicationsContext] = createContext<PublicationsState>();
