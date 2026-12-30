import type { Snippet } from 'svelte';
import { MediaQuery } from 'svelte/reactivity';

interface PageBarContent {
  title: string;
  actions?: Snippet;
}

/** What the open page puts in the bar at the top of the small windows, which have no page header */
class PageBarState {
  #isWide = new MediaQuery('min-width: 1024px');
  #content = $state.raw<PageBarContent | null>(null);

  /** Whether the window has the sidebar and the full header of the page, as for `lg:` */
  get isWide(): boolean {
    return this.#isWide.current;
  }

  get content(): PageBarContent | null {
    return this.#content;
  }

  /** Shows the content until the returned function is called, or another page shows its own */
  show(content: PageBarContent): () => void {
    this.#content = content;
    return () => {
      if (this.#content === content) this.#content = null;
    };
  }
}

export const pageBar = new PageBarState();
