import type { GlobalSearchResultView } from '#lib/bindings.ts';
import type { NormalizedError } from '#lib/shared/domain/index.ts';
import { logged } from '#lib/shared/services/index.ts';
import { globalSearch } from './services/SearchService';

/** The shortest text that the backend searches */
const MIN_LENGTH = 2;

export const isSearchable = (query: string): boolean => query.trim().length >= MIN_LENGTH;

/** One search in the collection and the wishlists, for the search page or the search bar */
export class SearchState {
  #results = $state.raw<GlobalSearchResultView[]>([]);
  #error = $state.raw<NormalizedError | null>(null);
  #isLoading = $state(false);
  #total = $state(0);
  #moreError = $state.raw<NormalizedError | null>(null);
  #isLoadingMore = $state(false);
  #query = '';
  #request = 0;

  /** The best ones, until `loadMore` adds others */
  get results(): GlobalSearchResultView[] {
    return this.#results;
  }

  /** How many there are, also those not loaded */
  get total(): number {
    return this.#total;
  }

  get hasMore(): boolean {
    return this.#results.length < this.#total;
  }

  get isLoadingMore(): boolean {
    return this.#isLoadingMore;
  }

  /** Why the last `loadMore` failed. The results from before are still there. */
  get moreError(): NormalizedError | null {
    return this.#moreError;
  }

  get error(): NormalizedError | null {
    return this.#error;
  }

  get isLoading(): boolean {
    return this.#isLoading;
  }

  /** Replaces the last search. A text that is too short finds nothing. */
  async search(query: string): Promise<void> {
    this.reset();
    if (!isSearchable(query)) return;

    this.#query = query.trim();
    const request = this.#request;
    this.#isLoading = true;
    const result = await logged('[Search] Failed to search', globalSearch(this.#query));
    if (request !== this.#request) return;

    this.#isLoading = false;
    if (result.ok) {
      this.#results = result.data.results;
      this.#total = result.data.total;
    } else this.#error = result.error;
  }

  /** Adds the next results to those of the last search */
  async loadMore(): Promise<void> {
    if (!this.hasMore || this.#isLoadingMore) return;

    const request = this.#request;
    this.#isLoadingMore = true;
    this.#moreError = null;
    const result = await logged(
      '[Search] Failed to load more results',
      globalSearch(this.#query, this.#results.length)
    );
    if (request !== this.#request) return;

    this.#isLoadingMore = false;
    if (result.ok) {
      // One comes again if the user added a better one in the meantime
      const loaded = this.#results.map(({ itemId }) => itemId);
      const added = result.data.results.filter(({ itemId }) => !loaded.includes(itemId));
      this.#results = [...this.#results, ...added];
      // Without any, asking again would not help
      this.#total = added.length > 0 ? result.data.total : this.#results.length;
    } else this.#moreError = result.error;
  }

  /** Also ignores the answer to a search that has not ended */
  reset(): void {
    this.#request += 1;
    this.#results = [];
    this.#total = 0;
    this.#error = null;
    this.#moreError = null;
    this.#isLoading = false;
    this.#isLoadingMore = false;
  }
}
