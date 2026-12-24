import { expect } from '@wdio/globals';
import { existsSync, mkdtempSync, rmSync } from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { remote } from 'webdriverio';
import { appBinary, startTauriDriver } from './driver.js';
import { invoke, startApp } from './support.js';

/** Opens an application through a driver */
function openSession(port) {
  return remote({
    hostname: '127.0.0.1',
    port,
    connectionRetryTimeout: 90_000,
    connectionRetryCount: 0,
    capabilities: {
      browserName: 'wry',
      'wdio:enforceWebDriverClassic': true,
      'tauri:options': { application: appBinary }
    }
  });
}

describe('Development instances', () => {
  const drivers = [];
  const sessions = [];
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
      // Kept as soon as it starts, so that it is stopped even if the application does not open
      drivers.push(await startTauriDriver(port, { RUSTY_SHED_DATA_DIR: dataDir }, port + 1));
      sessions.push(await openSession(port));
      await startApp(sessions.at(-1));
    }
  });

  after(async () => {
    for (const session of sessions) await session.deleteSession().catch(() => {});
    for (const driver of drivers) driver.kill();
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
    const [first, second] = sessions;
    const names = async (session) =>
      (await invoke('get_sellers', {}, session)).map((seller) => seller.name);

    await invoke('create_seller', { payload: { name: 'Only here', sellerType: 'SHOP' } }, first);

    expect(await names(first)).toContain('Only here');
    expect(await names(second)).not.toContain('Only here');
  });
});
