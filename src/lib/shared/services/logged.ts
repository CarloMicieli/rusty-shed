import { log } from '#lib/tauri-logger.ts';
import type { NormalizedError, SafeResult } from '../domain/errors';

function describe({ message, fields, errorId }: NormalizedError): string {
  const broken = Object.entries(fields ?? {}).map(([field, rule]) => `${field}: ${rule}`);
  const details = broken.length > 0 ? ` [${broken.join(', ')}]` : '';
  return `${message}${details}${errorId ? ` (${errorId})` : ''}`;
}

/** Logs why a request failed, such as "[Depot] Failed to load", and returns its result as it is */
export async function logged<T>(
  what: string,
  request: Promise<SafeResult<T>>
): Promise<SafeResult<T>> {
  const result = await request;
  if (!result.ok) log.error(`${what}: ${describe(result.error)}`);
  return result;
}
