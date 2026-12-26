import { beforeEach, describe, expect, it, vi } from 'vitest';

const log = vi.hoisted(() => ({ error: vi.fn() }));
vi.mock('#lib/tauri-logger.ts', () => ({ log }));

import { logged } from '#lib/shared/services/logged.ts';

describe('logged', () => {
  beforeEach(() => {
    vi.clearAllMocks();
  });

  it('logs a failure with the id of the error, and returns it', async () => {
    const result = {
      ok: false,
      error: { kind: 'database', message: 'Locked', errorId: 'e1', retryable: true }
    } as const;
    expect(await logged('[Depot] Failed to load', Promise.resolve(result))).toBe(result);
    expect(log.error).toHaveBeenCalledExactlyOnceWith('[Depot] Failed to load: Locked (e1)');
  });

  it('logs nothing when the request works', async () => {
    await logged('[Depot] Failed to load', Promise.resolve({ ok: true, data: 1 }));
    expect(log.error).not.toHaveBeenCalled();
  });
});
