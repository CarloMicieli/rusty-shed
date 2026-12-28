import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';

const goto = vi.hoisted(() => vi.fn());
vi.mock('$app/navigation', () => ({ goto }));

import { canGoBack, goBack } from '#lib/go-back.ts';

describe('going back', () => {
  /** A window with so many pages in its history */
  function mockHistory(entries: number) {
    vi.spyOn(history, 'length', 'get').mockReturnValue(entries);
    return vi.spyOn(history, 'back').mockImplementation(() => undefined);
  }

  beforeEach(() => {
    vi.clearAllMocks();
  });

  afterEach(() => {
    vi.restoreAllMocks();
  });

  it('returns to the page before this one', async () => {
    const back = mockHistory(2);
    await goBack('/collection');

    expect(canGoBack()).toBe(true);
    expect(back).toHaveBeenCalledOnce();
    expect(goto).not.toHaveBeenCalled();
  });

  it('opens the fallback in place of the first page', async () => {
    const back = mockHistory(1);
    await goBack('/collection');

    expect(canGoBack()).toBe(false);
    expect(back).not.toHaveBeenCalled();
    expect(goto).toHaveBeenCalledExactlyOnceWith('/collection', { replace: true });
  });
});
