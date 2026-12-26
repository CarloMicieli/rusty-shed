import { getContext, setContext } from 'svelte';
import type { GlobalSearchResultView, Language } from '#lib/bindings.ts';
import { getToastMessage } from '#lib/shared/domain/index.ts';
import { globalSearch } from './services/global-search';

const SEARCH_CTX = Symbol('search-service');

/**
 * Reactive state service for global search.
 *
 * Holds the current query, results, and loading state.
 * `search()` looks in the collection and the wishlists.
 */
export class SearchService {
  #results = $state<GlobalSearchResultView[]>([]);
  #isLoading = $state(false);
  #error = $state<string | null>(null);
  #lastQuery = $state('');

  /** The current list of search results. */
  get results(): GlobalSearchResultView[] {
    return this.#results;
  }

  /** True while a search request is in-flight. */
  get isLoading(): boolean {
    return this.#isLoading;
  }

  /** A non-null error message if the last search failed. */
  get error(): string | null {
    return this.#error;
  }

  /** The query that produced the current results. */
  get lastQuery(): string {
    return this.#lastQuery;
  }

  /**
   * Execute a global search.
   *
   * @param query - The user's search string (must be ≥ 2 characters)
   * @param lang  - Language for localised display names
   */
  async search(query: string, lang: Language): Promise<void> {
    const trimmed = query.trim();
    if (trimmed.length < 2) return;

    this.#isLoading = true;
    this.#error = null;
    this.#lastQuery = trimmed;

    const result = await globalSearch(trimmed, lang);
    this.#results = result.ok ? result.data : [];
    if (!result.ok) this.#error = getToastMessage(result.error);
    this.#isLoading = false;
  }

  /** Reset results and state. */
  reset(): void {
    this.#results = [];
    this.#error = null;
    this.#lastQuery = '';
  }
}

/** Provide a {@link SearchService} instance via Svelte context. */
export function setSearchContext(): SearchService {
  const service = new SearchService();
  setContext(SEARCH_CTX, service);
  return service;
}

/** Retrieve the {@link SearchService} from Svelte context. */
export function getSearchContext(): SearchService {
  return getContext<SearchService>(SEARCH_CTX);
}
