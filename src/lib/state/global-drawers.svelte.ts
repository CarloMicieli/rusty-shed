import { createContext } from 'svelte';
import { listenToMenu } from '#lib/services/app-shell.ts';
import { log } from '#lib/tauri-logger.ts';

/** What the global drawers save */
export type Saved = 'purchase' | 'service';

/**
 * The drawers that open from more than one page. The root layout has them. They don't close each
 * other: the native menu can open one above another that is being filled in.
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

  /** Opens what the native menu asks for. Returns the function that stops listening. */
  followMenu(): () => void {
    let stopped = false;
    let stop: (() => void) | undefined;

    void listenToMenu({
      onAddPurchase: () => this.addPurchase(),
      onLogMaintenance: () => this.logMaintenance()
    }).then((result) => {
      if (!result.ok) log.warn(`The native menu opens no drawer: ${result.error.message}`);
      else if (stopped) result.data();
      else stop = result.data;
    });

    return () => {
      stopped = true;
      stop?.();
    };
  }
}

export const [getGlobalDrawers, setGlobalDrawers] = createContext<GlobalDrawers>();
