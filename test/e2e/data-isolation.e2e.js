import { expect } from '@wdio/globals';
import { existsSync, mkdtempSync, rmSync } from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { openInstance } from './driver.js';
import { invoke, startApp } from './support.js';

describe('Development instances', () => {
  const instances = [];
  let folder;
  let firstDir;
  let secondDir;

  before(async () => {
    folder = mkdtempSync(path.join(os.tmpdir(), 'rusty-shed-isolation-'));
    firstDir = path.join(folder, 'agent-1');
    secondDir = path.join(folder, 'agent-2');
    // Both stay open, as two agents would have them
    for (const [dataDir, port] of [
      [firstDir, 4450],
      [secondDir, 4452]
    ]) {
      // Kept as soon as it opens, so that it is closed even if the application does not start
      instances.push(await openInstance(dataDir, port));
      await startApp(instances.at(-1).session);
    }
  });

  after(async () => {
    for (const { close } of instances) await close();
    rmSync(folder, { recursive: true, force: true, maxRetries: 5 });
  });

  it('keep their databases in their own folders', () => {
    for (const dataDir of [firstDir, secondDir]) {
      for (const file of ['database.sqlite', 'database.sqlite-wal', 'database.sqlite-shm']) {
        expect(existsSync(path.join(dataDir, file))).toBe(true);
      }
    }
  });

  it('do not see the changes of each other', async () => {
    const [first, second] = instances.map(({ session }) => session);
    const names = async (session) =>
      (await invoke('get_sellers', {}, session)).map((seller) => seller.name);

    await invoke('create_seller', { payload: { name: 'Only here', sellerType: 'SHOP' } }, first);

    expect(await names(first)).toContain('Only here');
    expect(await names(second)).not.toContain('Only here');
  });
});
