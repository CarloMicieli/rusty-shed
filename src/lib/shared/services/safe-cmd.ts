import type { SafeResult } from '../domain/errors';
import { normalizeError } from './TauriAdapter';

/** Runs a command of the bindings, which reject when they fail, and returns its failure instead */
export async function safeCmd<T>(run: () => Promise<T>): Promise<SafeResult<T>> {
  try {
    return { ok: true, data: await run() };
  } catch (error) {
    return { ok: false, error: normalizeError(error) };
  }
}
