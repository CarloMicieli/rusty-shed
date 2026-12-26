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
  #request = 0;

  get results(): GlobalSearchResultView[] {
    return this.#results;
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

    const request = this.#request;
    this.#isLoading = true;
    const result = await logged('[Search] Failed to search', globalSearch(query.trim()));
    if (request !== this.#request) return;

    this.#isLoading = false;
    if (result.ok) this.#results = result.data;
    else this.#error = result.error;
  }

  /** Also ignores the answer to a search that has not ended */
  reset(): void {
    this.#request += 1;
    this.#results = [];
    this.#error = null;
    this.#isLoading = false;
  }
}
