import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { cleanup, render } from '@testing-library/svelte';
import { Toaster } from 'svelte-sonner';
import type { SafeResult } from '#lib/shared/domain/index.ts';
import { toaster } from '#lib/toaster.ts';
import { announceChange } from '#lib/features/wishlists/change-messages.ts';

const messages = () =>
  [...document.querySelectorAll('[data-sonner-toast]')].map((toast) => [
    toast.getAttribute('data-type'),
    toast.querySelector('[data-title]')?.textContent?.trim()
  ]);

/** A change that ends when the returned function is called */
function startChange() {
  let end: (result: SafeResult<null>) => void = () => {};
  const announced = announceChange(
    () => new Promise<SafeResult<null>>((resolve) => (end = resolve))
  );
  return async (result: SafeResult<null>) => {
    end(result);
    await announced;
    await vi.advanceTimersByTimeAsync(50);
  };
}

describe('announceChange', () => {
  beforeEach(() => {
    vi.useFakeTimers();
    render(Toaster);
  });

  afterEach(async () => {
    toaster.dismiss();
    await vi.advanceTimersByTimeAsync(1000);
    cleanup();
    vi.useRealTimers();
  });

  it('replaces the message of the change with its outcome', async () => {
    const end = startChange();
    await vi.advanceTimersByTimeAsync(50);
    expect(messages()).toEqual([['loading', 'Saving...']]);

    await end({ ok: true, data: null });
    expect(messages()).toEqual([['success', 'Saved']]);

    await vi.advanceTimersByTimeAsync(3000);
    expect(messages()).toEqual([]);
  });

  it('replaces the message of the change with the reason it failed', async () => {
    const end = startChange();
    await end({ ok: false, error: { kind: 'database', message: 'Locked', retryable: true } });
    expect(messages()).toHaveLength(1);
    expect(messages()[0][0]).toBe('error');
  });

  it('says that a slow change is being saved until it ends', async () => {
    const end = startChange();
    await vi.advanceTimersByTimeAsync(20_000);
    expect(messages()).toEqual([['loading', 'Saving...']]);
    await end({ ok: true, data: null });
    expect(messages()).toEqual([['success', 'Saved']]);
  });
});
