import { spawn } from 'node:child_process';
import http from 'node:http';
import net from 'node:net';
import { existsSync, mkdtempSync, rmSync } from 'node:fs';
import os from 'node:os';
import { fileURLToPath } from 'node:url';
import path from 'node:path';

const repoRoot = path.dirname(fileURLToPath(import.meta.url));
const binaryName = process.platform === 'win32' ? 'rusty-shed.exe' : 'rusty-shed';
const defaultAppBinary = path.resolve(repoRoot, 'src-tauri', 'target', 'debug', binaryName);
const appBinary = process.env.TAURI_APP_BINARY_PATH
  ? path.resolve(process.env.TAURI_APP_BINARY_PATH)
  : defaultAppBinary;
const tauriDriverPort = Number(process.env.TAURI_DRIVER_PORT ?? 4444);
const nativeDriverPath =
  process.platform === 'linux'
    ? (process.env.TAURI_NATIVE_DRIVER_PATH ?? '/usr/bin/WebKitWebDriver')
    : undefined;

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

function waitForDriverReady(driverProcess, host, port, timeoutMs) {
  return new Promise((resolve, reject) => {
    const startedAt = Date.now();
    let settled = false;

    const cleanup = () => {
      driverProcess.off('error', onDriverError);
      driverProcess.off('exit', onDriverExit);
    };

    const finish = (error) => {
      if (settled) {
        return;
      }

      settled = true;
      cleanup();
      reject(error);
    };

    const onDriverError = (error) => {
      finish(error);
    };

    const onDriverExit = (code, signal) => {
      finish(
        new Error(
          `tauri-driver exited before it became ready (code=${code}, signal=${signal ?? 'none'})`
        )
      );
    };

    driverProcess.once('error', onDriverError);
    driverProcess.once('exit', onDriverExit);

    const tryConnect = () => {
      if (settled) {
        return;
      }

      const socket = net.createConnection({ host, port });

      socket.once('connect', () => {
        socket.end();
        settled = true;
        cleanup();
        resolve();
      });

      socket.once('error', (error) => {
        socket.destroy();

        if (Date.now() - startedAt >= timeoutMs) {
          finish(error);
          return;
        }

        setTimeout(tryConnect, 500);
      });
    };

    tryConnect();
  });
}

function tauriDriverArgs() {
  const args = ['--port', String(tauriDriverPort)];

  if (nativeDriverPath && existsSync(nativeDriverPath)) {
    args.push('--native-driver', nativeDriverPath);
  }

  return args;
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
    tauriDriverProcess = spawn('tauri-driver', tauriDriverArgs(), {
      stdio: 'inherit',
      env: {
        ...process.env,
        RUSTY_SHED_EXCHANGE_RATE_URL: `http://127.0.0.1:${exchangeRates.address().port}`,
        XDG_DATA_HOME: path.join(dataFolder, 'data'),
        XDG_CONFIG_HOME: path.join(dataFolder, 'config'),
        XDG_CACHE_HOME: path.join(dataFolder, 'cache')
      }
    });

    await waitForDriverReady(tauriDriverProcess, '127.0.0.1', tauriDriverPort, 60_000);
  },
  onComplete: () => {
    tauriDriverProcess?.kill();
    exchangeRates?.close();
    if (dataFolder) rmSync(dataFolder, { recursive: true, force: true, maxRetries: 5 });
  }
};
