import { spawn } from 'node:child_process';
import { existsSync } from 'node:fs';
import net from 'node:net';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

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
export async function startTauriDriver(port, env, nativePort) {
  const args = ['--port', String(port)];
  if (nativePort) args.push('--native-port', String(nativePort));
  if (nativeDriverPath && existsSync(nativeDriverPath)) {
    args.push('--native-driver', nativeDriverPath);
  }

  const driver = spawn('tauri-driver', args, {
    stdio: 'inherit',
    env: { ...process.env, ...env }
  });
  await waitForDriverReady(driver, '127.0.0.1', port, 60_000);
  return driver;
}
