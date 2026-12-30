import { createContext } from 'svelte';
import { isShortcut } from '#lib/platform.ts';

/** What the global drawers save */
export type Saved = 'purchase' | 'service';

/**
 * The drawers that open from more than one page. The root layout has them. They don't close each
 * other: a shortcut can open one above another that is being filled in.
 */
export class GlobalDrawers {
  #isPurchaseOpen = $state(false);
  #isWishlistItemOpen = $state(false);
  #isMaintenanceOpen = $state(false);
  #vehicleId = $state<string | null>(null);
  #reloads: { saved: Saved; reload: () => void }[] = [];

  get isPurchaseOpen(): boolean {
    return this.#isPurchaseOpen;
  }

  get isWishlistItemOpen(): boolean {
    return this.#isWishlistItemOpen;
  }

  get isMaintenanceOpen(): boolean {
    return this.#isMaintenanceOpen;
  }

  /** The vehicle that the maintenance drawer starts with, if any */
  get vehicleId(): string | null {
    return this.#vehicleId;
  }

  addPurchase(): void {
    this.#isPurchaseOpen = true;
  }

  addWishlistItem(): void {
    this.#isWishlistItemOpen = true;
  }

  /** A field, so that components can pass it on as a callback */
  logMaintenance = (ownedRollingStockId?: string): void => {
    this.#vehicleId = ownedRollingStockId ?? null;
    this.#isMaintenanceOpen = true;
  };

  closePurchase(): void {
    this.#isPurchaseOpen = false;
  }

  closeWishlistItem(): void {
    this.#isWishlistItemOpen = false;
  }

  closeMaintenance(): void {
    this.#isMaintenanceOpen = false;
  }

  closeAll(): void {
    this.closePurchase();
    this.closeWishlistItem();
    this.closeMaintenance();
  }

  /**
   * Calls `reload` when a drawer has saved something, until the returned function is called. The
   * page behind the drawer loads again what it shows.
   */
  onSaved(saved: Saved, reload: () => void): () => void {
    const registered = { saved, reload };
    this.#reloads.push(registered);
    return () => {
      this.#reloads = this.#reloads.filter((other) => other !== registered);
    };
  }

  /** For the layout, which has the drawers */
  announceSaved(saved: Saved): void {
    for (const registered of this.#reloads) if (registered.saved === saved) registered.reload();
  }

  /** Opens the drawer of a shortcut. Only the focused window gets the keys. */
  handleShortcut(event: KeyboardEvent): void {
    if (event.defaultPrevented || event.repeat) return;
    const open = shortcuts.find(({ key }) => isShortcut(event, key))?.open;
    if (!open) return;
    // The webview may have a use of its own for the keys
    event.preventDefault();
    open(this);
  }
}

const shortcuts: { key: string; open: (drawers: GlobalDrawers) => void }[] = [
  { key: 'n', open: (drawers) => drawers.addPurchase() },
  { key: 'l', open: (drawers) => drawers.logMaintenance() }
];

export const [getGlobalDrawers, setGlobalDrawers] = createContext<GlobalDrawers>();
