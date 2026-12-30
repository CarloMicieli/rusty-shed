import { render } from '@testing-library/svelte';
import { beforeEach, describe, expect, it, vi } from 'vitest';

import MaintenancePage from '../../../routes/maintenance/+page.svelte';
import { GlobalDrawers } from '#lib/state/global-drawers.svelte.ts';

function press(drawers: GlobalDrawers, key: string, init: KeyboardEventInit = {}) {
  const event = new KeyboardEvent('keydown', { key, ctrlKey: true, cancelable: true, ...init });
  drawers.handleShortcut(event);
  return event;
}

describe('GlobalDrawers', () => {
  let drawers: GlobalDrawers;

  beforeEach(() => {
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

  it('opens the drawer of a shortcut, for no vehicle in particular', () => {
    drawers.logMaintenance('owned-1');
    drawers.closeMaintenance();

    expect(press(drawers, 'n').defaultPrevented).toBe(true);
    expect(drawers.isPurchaseOpen).toBe(true);
    expect(drawers.isMaintenanceOpen).toBe(false);

    press(drawers, 'l');
    expect(drawers.isMaintenanceOpen).toBe(true);
    expect(drawers.vehicleId).toBeNull();
  });

  it('leaves the other keys alone', () => {
    expect(press(drawers, 'n', { ctrlKey: false }).defaultPrevented).toBe(false);
    expect(press(drawers, 'k').defaultPrevented).toBe(false);
    press(drawers, 'n', { repeat: true });
    expect(drawers.isPurchaseOpen).toBe(false);
    expect(drawers.isMaintenanceOpen).toBe(false);
  });

  it('tells what was saved to whoever asked for it, until they stop', () => {
    const [first, second, service] = [vi.fn(), vi.fn(), vi.fn()];
    const stop = drawers.onSaved('purchase', first);
    drawers.onSaved('purchase', second);
    drawers.onSaved('service', service);

    drawers.announceSaved('purchase');
    stop();
    drawers.announceSaved('purchase');
    expect(first).toHaveBeenCalledOnce();
    expect(second).toHaveBeenCalledTimes(2);
    expect(service).not.toHaveBeenCalled();
  });

  it('refuses a page outside the layout, instead of failing at the click', () => {
    expect(() => render(MaintenancePage)).toThrow();
  });
});
