import http from 'node:http';
import { mkdtempSync, rmSync } from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { appBinary, startTauriDriver } from './test/e2e/driver.js';

const tauriDriverPort = Number(process.env.TAURI_DRIVER_PORT ?? 4444);

let tauriDriverProcess;
let dataFolder;
let exchangeRates;

/**
 * Stands in for the service of the exchange rates, so that the tests need no network: everything is
 * worth half, except for the pounds, which have no rate.
 */
async function startExchangeRates() {
  const server = http.createServer(({ url }, response) => {
    const { pathname, searchParams } = new URL(url, 'http://127.0.0.1');
    const [, base, quote] = /^\/v2\/rate\/(\w+)\/(\w+)$/.exec(pathname) ?? [];
    const found = base !== undefined && base !== 'GBP';
    const answer = found
      ? { date: searchParams.get('date'), base, quote, rate: 0.5 }
      : { status: 404, message: 'not found' };
    response.writeHead(found ? 200 : 404, { 'Content-Type': 'application/json' });
    response.end(JSON.stringify(answer));
  });
  await new Promise((resolve) => server.listen(0, '127.0.0.1', resolve));
  return server;
}

export const config = {
  runner: 'local',
  // One group, so that the files share a session: on CI the app takes half a minute to start
  specs: [['./test/e2e/**/*.e2e.js']],
  // These write to the database, and only Linux lets the data folder be replaced
  exclude:
    process.platform === 'linux'
      ? []
      : ['./test/e2e/purchase.e2e.js', './test/e2e/spare-parts.e2e.js'],
  maxInstances: 1,
  hostname: '127.0.0.1',
  port: tauriDriverPort,
  path: '/',
  logLevel: 'info',
  automationProtocol: 'webdriver',
  waitforTimeout: 60_000,
  connectionRetryTimeout: 120_000,
  connectionRetryCount: 2,
  framework: 'mocha',
  reporters: ['spec'],
  mochaOpts: {
    ui: 'bdd',
    timeout: 120_000
  },
  capabilities: [
    {
      browserName: 'wry',
      'wdio:enforceWebDriverClassic': true,
      'tauri:options': {
        application: appBinary
      }
    }
  ],
  onPrepare: async () => {
    // The tests start from an empty collection and never touch the one of whoever runs them
    dataFolder = mkdtempSync(path.join(os.tmpdir(), 'rusty-shed-e2e-'));
    exchangeRates = await startExchangeRates();
    tauriDriverProcess = await startTauriDriver(tauriDriverPort, {
      RUSTY_SHED_EXCHANGE_RATE_URL: `http://127.0.0.1:${exchangeRates.address().port}`,
      // Whoever runs the tests may have set it for their own instance
      RUSTY_SHED_DATA_DIR: '',
      XDG_DATA_HOME: path.join(dataFolder, 'data'),
      XDG_CONFIG_HOME: path.join(dataFolder, 'config'),
      XDG_CACHE_HOME: path.join(dataFolder, 'cache')
    });
  },
  onComplete: () => {
    tauriDriverProcess?.kill();
    exchangeRates?.close();
    if (dataFolder) rmSync(dataFolder, { recursive: true, force: true, maxRetries: 5 });
  }
};
