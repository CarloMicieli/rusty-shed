import { render } from '@testing-library/svelte';
import { beforeEach, describe, expect, it, vi } from 'vitest';

const events = vi.hoisted(() => ({
  handlers: new Map<string, () => void>(),
  stop: vi.fn(),
  listen: vi.fn()
}));
vi.mock('@tauri-apps/api/event', () => ({ listen: events.listen }));
vi.mock('#lib/tauri-logger.ts', () => ({ log: { warn: vi.fn(), error: vi.fn() } }));

import MaintenancePage from '../../../routes/maintenance/+page.svelte';
import { GlobalDrawers } from '#lib/state/global-drawers.svelte.ts';
import { log } from '#lib/tauri-logger.ts';

const settle = () => vi.advanceTimersByTimeAsync(0);

describe('GlobalDrawers', () => {
  let drawers: GlobalDrawers;

  beforeEach(() => {
    vi.clearAllMocks();
    events.handlers.clear();
    events.listen.mockImplementation(async (event: string, handler: () => void) => {
      events.handlers.set(event, handler);
      return events.stop;
    });
    drawers = new GlobalDrawers();
  });

  it('opens and closes each drawer without touching the others', () => {
    drawers.addPurchase();
    drawers.addWishlistItem();
    drawers.logMaintenance('owned-1');
    expect(drawers.vehicleId).toBe('owned-1');

    drawers.closeMaintenance();
    expect(drawers.isMaintenanceOpen).toBe(false);
    expect(drawers.isPurchaseOpen).toBe(true);
    expect(drawers.isWishlistItemOpen).toBe(true);

    drawers.closeAll();
    expect(drawers.isPurchaseOpen).toBe(false);
    expect(drawers.isWishlistItemOpen).toBe(false);
  });

  it('opens what the native menu asks for, for no vehicle in particular', async () => {
    drawers.logMaintenance('owned-1');
    drawers.closeMaintenance();
    drawers.followMenu();
    await settle();

    events.handlers.get('open-purchase-drawer')?.();
    expect(drawers.isPurchaseOpen).toBe(true);

    events.handlers.get('open-maintenance-drawer')?.();
    expect(drawers.isMaintenanceOpen).toBe(true);
    expect(drawers.vehicleId).toBeNull();
  });

  it.each([true, false])('stops listening, also before it started: %s', async (early) => {
    const stop = drawers.followMenu();
    if (!early) await settle();
    stop();
    await settle();
    expect(events.stop).toHaveBeenCalledTimes(2);
  });

  it('goes on without the menu when it cannot listen to it', async () => {
    events.listen.mockRejectedValue(new Error('no Tauri'));
    drawers.followMenu()();
    await settle();
    expect(log.warn).toHaveBeenCalledOnce();
  });

  it('refuses a page outside the layout, instead of failing at the click', () => {
    expect(() => render(MaintenancePage)).toThrow();
  });
});
