import {
  commands,
  type LiveryView,
  type LocalizedText,
  type PrototypeArgs,
  type PrototypeView
} from '#lib/bindings.ts';
import { collectionState } from '#lib/features/collection/CollectionState.svelte.ts';
import { getLocale } from '#lib/paraglide/runtime.js';
import { getErrorMessage, normalizeError } from '#lib/services/index.ts';

/**
 * The real vehicles and the liveries of every railway company, which all the pickers and the
 * management page share.
 */
export class PrototypeLibrary {
  /** Null until they are loaded for the first time */
  prototypes = $state.raw<PrototypeView[] | null>(null);
  liveries = $state.raw<LiveryView[] | null>(null);
  error = $state<string | null>(null);

  #lastLoad = 0;

  /** Failures are kept in `error`, not thrown */
  async load(): Promise<void> {
    const id = ++this.#lastLoad;
    try {
      const lang = getLocale();
      const [prototypes, liveries] = await Promise.all([
        commands.getPrototypes(lang),
        commands.getLiveries(lang)
      ]);
      if (id !== this.#lastLoad) return;
      this.prototypes = prototypes;
      this.liveries = liveries;
      this.error = null;
    } catch (err) {
      console.error('[Prototypes] Failed to load:', err);
      if (id === this.#lastLoad) this.error = getErrorMessage(normalizeError(err));
    }
  }

  findPrototype(id: string | null | undefined): PrototypeView | null {
    return this.prototypes?.find((prototype) => prototype.id === id) ?? null;
  }

  findLivery(id: string | null | undefined): LiveryView | null {
    return this.liveries?.find((livery) => livery.id === id) ?? null;
  }

  // The changes below reject when they fail, and otherwise load everything again

  /** Changes a prototype, or adds one when there is no id */
  async savePrototype(id: string | null, args: PrototypeArgs): Promise<PrototypeView> {
    const lang = getLocale();
    const saved = await (id
      ? commands.updatePrototype(id, args, lang)
      : commands.createPrototype(args, lang));
    await this.#refresh();
    return saved;
  }

  async deletePrototype(id: string): Promise<void> {
    await commands.deletePrototype(id);
    await this.#refresh();
  }

  async createLivery(companyId: string, names: LocalizedText): Promise<LiveryView> {
    const created = await commands.createLivery(companyId, names, getLocale());
    await this.#refresh();
    return created;
  }

  async renameLivery(id: string, names: LocalizedText): Promise<LiveryView> {
    const renamed = await commands.updateLivery(id, names, getLocale());
    await this.#refresh();
    return renamed;
  }

  async deleteLivery(id: string): Promise<void> {
    await commands.deleteLivery(id);
    await this.#refresh();
  }

  async #refresh(): Promise<void> {
    // The collection shows the names of prototypes and liveries
    collectionState.invalidate();
    await this.load();
  }
}

export const prototypeLibrary = new PrototypeLibrary();
