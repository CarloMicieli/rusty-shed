import { createContext } from 'svelte';
import { commands } from '#lib/bindings.ts';
import type {
  MagazineSeriesView,
  Ownership,
  PublicationArgs,
  PublicationPurchase,
  PublicationView
} from '#lib/bindings.ts';
import { regionalManager } from '#lib/features/settings/RegionalManager.svelte.ts';
import { getErrorMessage, normalizeError } from '#lib/services/index.ts';
import { clearCachedImage } from '#lib/state/image-cache.ts';
import { uploadImage } from '#lib/utils/model-image.ts';
import {
  filterPublications,
  groupBySeries,
  sortPublications,
  type PublicationSort,
  type StatusFilter,
  type TypeFilter
} from './utils/publications';

/** A cover that was chosen, but not stored yet */
export interface CoverFile {
  fileName: string;
  fileData: number[];
}

/**
 * The books and magazine issues, with the filters of their page.
 *
 * The root layout keeps it, so the filters are still there after visiting other pages.
 */
export class PublicationsState {
  /** Null until they are loaded for the first time */
  publications = $state.raw<PublicationView[] | null>(null);
  series = $state.raw<MagazineSeriesView[]>([]);
  error = $state<string | null>(null);

  query = $state('');
  type = $state<TypeFilter>('ALL');
  status = $state<StatusFilter>('ALL');
  sort = $state<PublicationSort>('TITLE');
  bySeries = $state(false);

  readonly visible = $derived(
    sortPublications(
      filterPublications(this.publications ?? [], {
        query: this.query,
        type: this.type,
        status: this.status
      }),
      this.sort,
      regionalManager.locale
    )
  );
  readonly groups = $derived(groupBySeries(this.visible, this.series, regionalManager.locale));

  #lastLoad = 0;

  /** Failures are kept in `error`, not thrown */
  async load(): Promise<void> {
    const id = ++this.#lastLoad;
    try {
      const [publications, series] = await Promise.all([
        commands.getPublications(),
        commands.getMagazineSeries()
      ]);
      if (id !== this.#lastLoad) return;
      this.publications = publications;
      this.series = series;
      this.error = null;
    } catch (err) {
      console.error('[Publications] Failed to load:', err);
      if (id === this.#lastLoad) this.error = getErrorMessage(normalizeError(err));
    }
  }

  clearFilters(): void {
    this.query = '';
    this.type = 'ALL';
    this.status = 'ALL';
  }

  // The changes below reject when they fail, and otherwise load everything again

  /** @returns Whether everything was saved: the publication is kept when only its cover fails */
  async create(
    publication: PublicationArgs,
    ownership: Ownership | null,
    cover: CoverFile | null
  ): Promise<{ id: string; isComplete: boolean }> {
    const id = await commands.createPublication({ publication, ownership });
    const isComplete = cover === null || (await this.#uploadCover(id, cover));
    await this.load();
    return { id, isComplete };
  }

  async #uploadCover(id: string, { fileName, fileData }: CoverFile): Promise<boolean> {
    try {
      await uploadImage({ kind: 'publication', id }, fileName, fileData);
      return true;
    } catch (err) {
      console.error('[Publications] Failed to save the cover:', err);
      return false;
    }
  }

  async update(id: string, publication: PublicationArgs): Promise<void> {
    await commands.updatePublication(id, publication);
    await this.load();
  }

  async setOwnership(id: string, ownership: Ownership | null): Promise<void> {
    await commands.setPublicationOwnership({ id, ownership });
    await this.load();
  }

  /** Corrects the purchase of an owned publication, or removes it */
  async setPurchase(id: string, purchase: PublicationPurchase | null): Promise<void> {
    await commands.setPublicationPurchase({ id, purchase });
    await this.load();
  }

  async delete(id: string): Promise<void> {
    await commands.deletePublication(id);
    // A publication added later may get the same id
    clearCachedImage(id);
    await this.load();
  }

  async renameSeries(id: string, newName: string): Promise<void> {
    await commands.renameMagazineSeries({ id, newName });
    await this.load();
  }
}

export const [getPublicationsContext, setPublicationsContext] = createContext<PublicationsState>();
