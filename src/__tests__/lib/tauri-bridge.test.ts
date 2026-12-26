import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { waitForTauriBridge } from '#lib/tauri-bridge.ts';

describe('waitForTauriBridge', () => {
  beforeEach(() => vi.stubGlobal('__TAURI_INTERNALS__', undefined));
  afterEach(() => vi.unstubAllGlobals());

  it('goes on as soon as the bridge is there', async () => {
    const came = waitForTauriBridge(1000, 50);
    await vi.advanceTimersByTimeAsync(100);
    vi.stubGlobal('__TAURI_INTERNALS__', {});
    await vi.advanceTimersByTimeAsync(50);
    expect(await came).toBe(true);
  });

  it('gives up after a while', async () => {
    const came = waitForTauriBridge(1000, 50);
    await vi.advanceTimersByTimeAsync(1100);
    expect(await came).toBe(false);
  });
});
