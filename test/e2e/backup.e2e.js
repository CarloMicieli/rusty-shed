import { expect } from '@wdio/globals';
import { mkdtempSync, rmSync } from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { openInstance } from './driver.js';
import { addLocomotive, invoke, startApp } from './support.js';

describe('Backup', () => {
  let folder;
  let empty;

  before(async () => {
    folder = mkdtempSync(path.join(os.tmpdir(), 'rusty-shed-backup-'));
    await startApp();
    await addLocomotive({
      productCode: 'E2E-BACKUP',
      description: 'Saved locomotive',
      roadNumber: 'E2E 201'
    });
    await invoke('create_seller', { payload: { name: 'E2E Saved Shop', sellerType: 'SHOP' } });
    await invoke('create_wishlist', { input: { name: 'E2E Saved List' } });
    await invoke('set_budget_config', {
      args: { mode: 'YEARLY', baseAmount: 100_000, currency: 'EUR' }
    });
    await invoke('add_extra_budget', {
      args: { year: 2026, month: 12, amount: 5_000, currency: 'EUR', reason: 'E2E Christmas' }
    });
  });

  after(async () => {
    await empty?.close();
    rmSync(folder, { recursive: true, force: true, maxRetries: 5 });
  });

  it('brings the records to an empty application', async () => {
    // WebDriver cannot use the file dialogs, so the archive goes through the commands
    const { archivePath } = await invoke('execute_export', {
      destinationPath: path.join(folder, 'archive.zip')
    });

    empty = await openInstance(path.join(folder, 'data'), 4454);
    const { session } = empty;
    await startApp(session);
    expect((await invoke('get_collection', { lang: 'en' }, session)).items).toHaveLength(0);

    const { sessionId } = await invoke(
      'analyze_import_package',
      { args: { filePath: archivePath } },
      session
    );
    const preview = await invoke('get_import_preview', { args: { sessionId } }, session);
    expect(preview.errors).toEqual([]);
    expect(preview.canImport).toBe(true);
    const result = await invoke('execute_import', { args: { sessionId, mode: 'merge' } }, session);
    expect(result.issues).toEqual([]);

    const names = async (command) => (await invoke(command, {}, session)).map(({ name }) => name);
    expect(await names('get_sellers')).toContain('E2E Saved Shop');
    expect(await names('get_wishlists')).toContain('E2E Saved List');
    const extraBudgets = await invoke('get_extra_budgets', { args: { year: 2026 } }, session);
    expect(extraBudgets.map(({ reason }) => reason)).toEqual(['E2E Christmas']);
  });

  it('shows the imported model in the collection', async () => {
    const { session } = empty;
    await session.execute(() => window.location.assign('/collection'));
    await session.$('main input[type="search"]').setValue('E2E-BACKUP');
    await expect(session.$('//main//tr//a[contains(., "Saved locomotive")]')).toBeDisplayed();
  });

  it('replaces the data, and keeps a copy of it', async () => {
    const { session } = empty;
    const call = (command, args) => invoke(command, args, session);
    const lists = async () => (await call('get_wishlists', {})).map(({ name }) => name);
    const archivePath = path.join(folder, 'archive.zip');
    await call('create_wishlist', { input: { name: 'E2E Only Here' } });

    const read = async (filePath) => {
      const { sessionId } = await call('analyze_import_package', { args: { filePath } });
      const preview = await call('get_import_preview', { args: { sessionId } });
      expect(preview.currentRecords.wishlists).toBeGreaterThan(0);
      return sessionId;
    };
    const replace = async (filePath) => {
      const sessionId = await read(filePath);
      return call('execute_import', { args: { sessionId, mode: 'replace' } });
    };

    const { issues, safetyCopy } = await replace(archivePath);
    expect(issues).toEqual([]);
    expect(await lists()).not.toContain('E2E Only Here');
    expect(await lists()).toContain('E2E Saved List');
    expect((await call('get_collection', { lang: 'en' })).items).not.toHaveLength(0);

    await replace(safetyCopy);
    expect(await lists()).toContain('E2E Only Here');
  });
});
