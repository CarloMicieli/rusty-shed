import { createContext } from 'svelte';
import type { LiveryView, LocalizedText, PrototypeArgs, PrototypeView } from '#lib/bindings.ts';
import { getErrorMessage, type SafeResult } from '#lib/shared/domain/index.ts';
import { logged } from '#lib/shared/services/index.ts';
import * as service from './services/PrototypesService';

/**
 * The real vehicles and the liveries of every railway company, which all the pickers and the
 * management page share.
 */
export class PrototypeLibrary {
  #prototypes = $state.raw<PrototypeView[] | null>(null);
  #liveries = $state.raw<LiveryView[] | null>(null);
  #error = $state<string | null>(null);
  readonly #onChanged: () => void;
  #latestLoad: Promise<void> = Promise.resolve();
  #request = 0;

  /** `onChanged` is called after a change is saved: other features show these names too */
  constructor(onChanged: () => void = () => {}) {
    this.#onChanged = onChanged;
  }

  /** Null until they are loaded for the first time */
  get prototypes(): PrototypeView[] | null {
    return this.#prototypes;
  }

  get liveries(): LiveryView[] | null {
    return this.#liveries;
  }

  get error(): string | null {
    return this.#error;
  }

  /** Failures are kept in `error`, not thrown */
  load(): Promise<void> {
    this.#latestLoad = this.#load(++this.#request);
    return this.#latestLoad;
  }

  async #load(request: number): Promise<void> {
    const result = await logged('[Prototypes] Failed to load', service.getPrototypesAndLiveries());
    // Whoever waits for this load reads `error` next: it has to be the one of the newest load
    if (request !== this.#request) return this.#latestLoad;
    if (!result.ok) {
      this.#error = getErrorMessage(result.error);
      return;
    }
    this.#prototypes = result.data.prototypes;
    this.#liveries = result.data.liveries;
    this.#error = null;
  }

  findPrototype(id: string | null | undefined): PrototypeView | null {
    return this.#prototypes?.find((prototype) => prototype.id === id) ?? null;
  }

  findLivery(id: string | null | undefined): LiveryView | null {
    return this.#liveries?.find((livery) => livery.id === id) ?? null;
  }

  // The changes below load everything again once they are saved

  /** Changes a prototype, or adds one when there is no id */
  savePrototype(id: string | null, args: PrototypeArgs): Promise<SafeResult<PrototypeView>> {
    return this.#thenLoad(service.savePrototype(id, args));
  }

  deletePrototype(id: string): Promise<SafeResult<null>> {
    return this.#thenLoad(service.deletePrototype(id));
  }

  createLivery(companyId: string, names: LocalizedText): Promise<SafeResult<LiveryView>> {
    return this.#thenLoad(service.createLivery(companyId, names));
  }

  renameLivery(id: string, names: LocalizedText): Promise<SafeResult<LiveryView>> {
    return this.#thenLoad(service.renameLivery(id, names));
  }

  deleteLivery(id: string): Promise<SafeResult<null>> {
    return this.#thenLoad(service.deleteLivery(id));
  }

  async #thenLoad<T>(change: Promise<SafeResult<T>>): Promise<SafeResult<T>> {
    const result = await logged('[Prototypes] Failed to save a change', change);
    if (result.ok) {
      this.#onChanged();
      await this.load();
    }
    return result;
  }
}

export const [getPrototypeLibrary, setPrototypeLibrary] = createContext<PrototypeLibrary>();
