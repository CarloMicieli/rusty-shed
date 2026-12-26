import { log } from '#lib/tauri-logger.ts';
import type { SafeResult } from '../domain/errors';

/** Logs why a request failed, such as "[Depot] Failed to load", and returns its result as it is */
export async function logged<T>(
  what: string,
  request: Promise<SafeResult<T>>
): Promise<SafeResult<T>> {
  const result = await request;
  if (!result.ok) {
    const { message, errorId } = result.error;
    log.error(`${what}: ${message}${errorId ? ` (${errorId})` : ''}`);
  }
  return result;
}
