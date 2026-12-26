import { spawn } from 'node:child_process';
import { existsSync } from 'node:fs';
import net from 'node:net';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
import { remote } from 'webdriverio';

const repoRoot = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '../..');
const binaryName = process.platform === 'win32' ? 'rusty-shed.exe' : 'rusty-shed';
const defaultAppBinary = path.resolve(repoRoot, 'src-tauri', 'target', 'debug', binaryName);
export const appBinary = process.env.TAURI_APP_BINARY_PATH
  ? path.resolve(process.env.TAURI_APP_BINARY_PATH)
  : defaultAppBinary;
const nativeDriverPath =
  process.platform === 'linux'
    ? (process.env.TAURI_NATIVE_DRIVER_PATH ?? '/usr/bin/WebKitWebDriver')
    : undefined;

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

/**
 * Starts a tauri-driver. The applications it opens get its environment, with `env` on top. A second
 * driver also needs its own port for the native driver.
 */
export async function startTauriDriver(port, env, nativePort = 4445) {
  const args = ['--port', String(port), '--native-port', String(nativePort)];
  if (nativeDriverPath && existsSync(nativeDriverPath)) {
    args.push('--native-driver', nativeDriverPath);
  }

  const driver = spawn('tauri-driver', args, {
    stdio: 'inherit',
    env: { ...process.env, ...env }
  });
  await waitForDriverReady(driver, '127.0.0.1', port, 60_000);
  // tauri-driver accepts connections before the native driver that it passes the requests to
  await waitForDriverReady(driver, '127.0.0.1', nativePort, 60_000);
  return driver;
}

/**
 * Opens an application of its own, apart from the one the tests share, with its data in a folder.
 * It takes two ports: the given one and the next.
 */
export async function openInstance(dataDir, port) {
  const open = async () => {
    const driver = await startTauriDriver(port, { RUSTY_SHED_DATA_DIR: dataDir }, port + 1);
    try {
      const session = await remote({
        hostname: '127.0.0.1',
        port,
        connectionRetryTimeout: 90_000,
        connectionRetryCount: 0,
        // As in wdio.conf.js: the default of 5 seconds leaves no time to repeat a lost click
        waitforTimeout: 60_000,
        capabilities: {
          browserName: 'wry',
          'wdio:enforceWebDriverClassic': true,
          'tauri:options': { application: appBinary }
        }
      });
      const close = async () => {
        await session.deleteSession().catch(() => {});
        await stopDriver(driver);
      };
      return { session, close };
    } catch (error) {
      await stopDriver(driver);
      throw error;
    }
  };
  // On CI the connection to the driver has dropped while the application was starting
  return open().catch((error) => {
    console.warn(`The application did not open, trying again: ${error.message}`);
    return open();
  });
}

/** Waits for the driver to end, so that its ports are free again */
function stopDriver(driver) {
  if (driver.exitCode !== null || driver.signalCode !== null) return Promise.resolve();
  return new Promise((resolve) => {
    driver.once('exit', resolve);
    driver.kill();
  });
}
