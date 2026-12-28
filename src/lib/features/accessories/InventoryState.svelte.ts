import type { NormalizedError, SafeResult } from '#lib/shared/domain/index.ts';
import { logged } from '#lib/shared/services/index.ts';

/**
 * A list of inventories and the one on screen: what tracks and scenery load in the same way.
 *
 * A change loads them again once it is saved, and returns its result for the component to show.
 */
export abstract class InventoryState<Summary extends { id: string }, Inventory> {
  #inventories = $state.raw<Summary[] | null>(null);
  #activeId = $state<string | null>(null);
  #inventory = $state.raw<Inventory | null>(null);
  #error = $state.raw<NormalizedError | null>(null);
  #listRequest = 0;
  #inventoryRequest = 0;

  /** Null until the first successful load */
  get inventories(): Summary[] | null {
    return this.#inventories;
  }

  get activeId(): string | null {
    return this.#activeId;
  }

  /** The selected inventory; null while it loads */
  get inventory(): Inventory | null {
    return this.#inventory;
  }

  get error(): NormalizedError | null {
    return this.#error;
  }

  protected abstract readInventories(): Promise<SafeResult<Summary[]>>;
  protected abstract readInventory(id: string): Promise<SafeResult<Inventory>>;
  /** Forgets what belongs to the inventory that was on screen */
  protected abstract resetView(): void;

  /** Reads the list and the given inventory, or the first one when that is gone */
  async load(id: string | null = this.#activeId): Promise<void> {
    const request = ++this.#listRequest;
    const activeBefore = this.#activeId;
    this.#error = null;
    const result = await logged('[Inventories] Failed to load', this.readInventories());
    if (request !== this.#listRequest) return;
    if (!result.ok) {
      this.#error = result.error;
      return;
    }

    this.#inventories = result.data;
    // Whoever chose another one in the meantime wants to stay there
    const wanted = this.#activeId === activeBefore ? id : this.#activeId;
    const isThere = result.data.some((other) => other.id === wanted);
    await this.select(isThere ? wanted : (result.data[0]?.id ?? null));
  }

  async select(id: string | null): Promise<void> {
    const request = ++this.#inventoryRequest;
    if (id !== this.#activeId) {
      this.#inventory = null;
      this.resetView();
    }
    this.#activeId = id;
    this.#error = null;
    if (id === null) return;

    const result = await logged('[Inventories] Failed to load one', this.readInventory(id));
    // This or another one was asked for again in the meantime
    if (request !== this.#inventoryRequest) return;
    if (result.ok) this.#inventory = result.data;
    else this.#error = result.error;
  }

  protected async thenLoad<T>(change: Promise<SafeResult<T>>): Promise<SafeResult<T>> {
    const result = await logged('[Inventories] Failed to save a change', change);
    if (result.ok) await this.load();
    return result;
  }

  /** Opens the inventory that the change creates */
  protected async thenOpen(change: Promise<SafeResult<string>>): Promise<SafeResult<string>> {
    const result = await logged('[Inventories] Failed to save a change', change);
    if (result.ok) await this.load(result.data);
    return result;
  }
}
