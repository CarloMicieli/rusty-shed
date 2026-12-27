import { page } from '$app/state';
import { render } from '@testing-library/svelte';
import type { Component } from 'svelte';
import { beforeEach, describe, expect, it, vi } from 'vitest';

/** No command ever answers: only which ones are asked matters here */
const commands = vi.hoisted(() => {
  const asked: string[] = [];
  const proxy = new Proxy({} as Record<string, () => Promise<never>>, {
    get: (_, name) => () => {
      asked.push(String(name));
      return new Promise<never>(() => {});
    },
    has: () => true
  });
  return { asked, proxy };
});
vi.mock('#lib/bindings.ts', async (importOriginal) => ({
  ...(await importOriginal<object>()),
  commands: commands.proxy
}));
// The other tabs of the settings, which need more of the layout
vi.mock('#lib/features/settings/components/library/LibrarySection.svelte', () => ({
  default: function SectionStub() {}
}));
vi.mock('#lib/features/backup/export/components/ExportArchiveSection.svelte', () => ({
  default: function SectionStub() {}
}));
vi.mock('#lib/features/cloud-backup/components/CloudBackupSection.svelte', () => ({
  default: function SectionStub() {}
}));
vi.mock('#lib/features/prototypes/PrototypeLibrary.svelte.ts', async (importOriginal) =>
  (await import('../mocks/prototype-library')).withPrototypeLibrary(importOriginal)
);
vi.mock('#lib/state/global-drawers.svelte.ts', async (importOriginal) =>
  (await import('../mocks/global-drawers')).withGlobalDrawers(importOriginal)
);
vi.mock('#lib/features/dashboard/DashboardState.svelte.ts', async (importOriginal) => {
  const original =
    await importOriginal<typeof import('#lib/features/dashboard/DashboardState.svelte.ts')>();
  const dashboard = new original.DashboardState();
  return { ...original, getDashboardContext: () => dashboard };
});
vi.mock('#lib/features/depot/DepotState.svelte.ts', async (importOriginal) => {
  const original =
    await importOriginal<typeof import('#lib/features/depot/DepotState.svelte.ts')>();
  const depot = original.createDepotState();
  return { ...original, getDepotContext: () => depot };
});
vi.mock('#lib/features/collecting/CollectionState.svelte.ts', async (importOriginal) =>
  (await import('../mocks/collection-context')).withCollectionContext(importOriginal)
);

import { getGlobalDrawers, type Saved } from '#lib/state/global-drawers.svelte.ts';
import CollectionItemPage from '../../routes/collection/[itemId]/+page.svelte';
import DepotPage from '../../routes/depot/+page.svelte';
import DigitalPage from '../../routes/dcc-management/+page.svelte';
import FinancePage from '../../routes/finance/+page.svelte';
import MaintenanceCardPage from '../../routes/maintenance/[id]/+page.svelte';
import MaintenancePage from '../../routes/maintenance/+page.svelte';
import SceneryPage from '../../routes/accessories/scenery/+page.svelte';
import SettingsPage from '../../routes/settings/+page.svelte';
import SparePartsPage from '../../routes/spare-parts/+page.svelte';
import TracksPage from '../../routes/accessories/tracks/+page.svelte';

const PURCHASE = ['purchase'] as const;
const SERVICE = ['service'] as const;

/** What each page shows, and which of the drawers that open above it may change that */
const PAGES: [string, Component, string, readonly Saved[]][] = [
  ['tracks', TracksPage, 'getRailwayTrackInventories', PURCHASE],
  ['scenery', SceneryPage, 'getSceneryKitInventories', PURCHASE],
  ['digital', DigitalPage, 'getDecoderPurchases', PURCHASE],
  ['depot', DepotPage, 'getDepot', PURCHASE],
  ['finance', FinancePage, 'getBudgetBootstrap', PURCHASE],
  // A service uses spare parts
  ['settings', SettingsPage, 'getPurchaseCurrencyStatus', PURCHASE],
  ['spare parts', SparePartsPage, 'getSpareProducts', ['purchase', 'service']],
  ['maintenance', MaintenancePage, 'getMaintenanceCards', SERVICE],
  ['maintenance card', MaintenanceCardPage, 'getMaintenanceCard', SERVICE],
  ['collection item', CollectionItemPage, 'getCollectionItemMaintenance', SERVICE]
];

describe('a page behind a drawer that saves', () => {
  const timesAsked = (command: string) => commands.asked.filter((name) => name === command).length;

  beforeEach(() => {
    commands.asked.length = 0;
    page.params = { id: 'card-1', itemId: 'item-1' };
  });

  it.each(PAGES)('%s: loads once when it opens, and again after what changes it', (...row) => {
    const [, Page, command, changedBy] = row;
    const drawers = getGlobalDrawers();
    const { unmount } = render(Page);
    expect(commands.asked).toContain(command);
    expect(timesAsked(command)).toBe(1);

    let expected = 1;
    for (const saved of ['purchase', 'service'] as const) {
      drawers.announceSaved(saved);
      if (changedBy.includes(saved)) expected++;
      expect(timesAsked(command), saved).toBe(expected);
    }

    unmount();
    for (const saved of changedBy) drawers.announceSaved(saved);
    expect(timesAsked(command)).toBe(expected);
  });
});
