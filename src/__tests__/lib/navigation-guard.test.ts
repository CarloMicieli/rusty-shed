import type { BeforeNavigate } from '$app/navigation';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';

const goto = vi.hoisted(() => vi.fn());
vi.mock('$app/navigation', () => ({ goto }));

const appWindow = vi.hoisted(() => ({ close: vi.fn(), onCloseRequested: vi.fn() }));
vi.mock('@tauri-apps/api/window', () => ({ getCurrentWindow: () => appWindow }));

import { guardNavigation, holdNavigation, holdWindowClose } from '#lib/navigation-guard.ts';

const url = new URL('http://localhost/wishlists');

function navigation(overrides: Partial<Record<keyof BeforeNavigate | 'delta', unknown>> = {}) {
  const cancel = vi.fn();
  return {
    cancel,
    navigation: {
      type: 'link',
      to: { url },
      willUnload: false,
      cancel,
      ...overrides
    } as unknown as BeforeNavigate
  };
}

describe('navigation guard', () => {
  let removeGuards: (() => void)[] = [];

  function addGuard(hasChanges: boolean) {
    const ask = vi.fn<(leave: () => void) => void>();
    removeGuards.push(guardNavigation({ hasChanges: () => hasChanges, ask }));
    return ask;
  }

  beforeEach(() => vi.clearAllMocks());

  afterEach(() => {
    removeGuards.forEach((remove) => remove());
    removeGuards = [];
    vi.restoreAllMocks();
  });

  it('lets a navigation through when nothing has changes', () => {
    const ask = addGuard(false);
    const { navigation: link, cancel } = navigation();

    expect(holdNavigation(link)).toBe(false);
    expect(cancel).not.toHaveBeenCalled();
    expect(ask).not.toHaveBeenCalled();
  });

  it('stops a navigation that would lose changes, and repeats it when asked to', () => {
    const ask = addGuard(true);
    const { navigation: link, cancel } = navigation();

    expect(holdNavigation(link)).toBe(true);
    expect(cancel).toHaveBeenCalledOnce();
    expect(goto).not.toHaveBeenCalled();

    ask.mock.calls[0][0]();
    expect(goto).toHaveBeenCalledExactlyOnceWith(url);
  });

  it('repeats a move in the history as such', () => {
    const go = vi.spyOn(history, 'go').mockImplementation(() => {});
    const ask = addGuard(true);

    holdNavigation(navigation({ type: 'popstate', delta: -1 }).navigation);
    ask.mock.calls[0][0]();

    expect(go).toHaveBeenCalledExactlyOnceWith(-1);
    expect(goto).not.toHaveBeenCalled();
  });

  it('asks only the guard on top that has changes', () => {
    const below = addGuard(true);
    const middle = addGuard(true);
    const top = addGuard(false);

    holdNavigation(navigation().navigation);

    expect(middle).toHaveBeenCalledOnce();
    expect(below).not.toHaveBeenCalled();
    expect(top).not.toHaveBeenCalled();
  });

  it('forgets a guard that was removed', () => {
    addGuard(true);
    removeGuards.forEach((remove) => remove());

    expect(holdNavigation(navigation().navigation)).toBe(false);
  });

  it('does not hold a page that is being unloaded', () => {
    const ask = addGuard(true);
    const { navigation: unload, cancel } = navigation({ type: 'leave', willUnload: true });

    expect(holdNavigation(unload)).toBe(false);
    expect(cancel).not.toHaveBeenCalled();
    expect(ask).not.toHaveBeenCalled();
  });

  describe('when the window is asked to close', () => {
    /** Asks to close the window, and tells whether it was kept open */
    async function requestClose(): Promise<boolean> {
      await holdWindowClose();
      const preventDefault = vi.fn();
      appWindow.onCloseRequested.mock.lastCall![0]({ preventDefault });
      return preventDefault.mock.calls.length > 0;
    }

    it('lets it close when nothing has changes', async () => {
      const ask = addGuard(false);

      expect(await requestClose()).toBe(false);
      expect(ask).not.toHaveBeenCalled();
    });

    it('keeps it open to ask about changes, and closes it when asked to', async () => {
      const ask = addGuard(true);

      expect(await requestClose()).toBe(true);
      expect(appWindow.close).not.toHaveBeenCalled();

      ask.mock.calls[0][0]();
      expect(appWindow.close).toHaveBeenCalledOnce();
    });
  });
});
