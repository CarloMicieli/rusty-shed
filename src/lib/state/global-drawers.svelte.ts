import { createContext } from 'svelte';
import { listenToMenu } from '#lib/services/app-shell.ts';
import { log } from '#lib/tauri-logger.ts';

/**
 * The drawers that open from more than one page. The root layout has them. They don't close each
 * other: the native menu can open one above another that is being filled in.
 */
export class GlobalDrawers {
  #isPurchaseOpen = $state(false);
  #isWishlistItemOpen = $state(false);
  #isMaintenanceOpen = $state(false);
  #vehicleId = $state<string | null>(null);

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
