import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { themeState } from '#lib/state/theme.svelte.ts';

describe('themeState', () => {
  let systemIsDark: boolean;
  let listeners: Set<() => void>;

  function changeSystemTheme(dark: boolean) {
    systemIsDark = dark;
    for (const listener of listeners) listener();
  }

  beforeEach(() => {
    systemIsDark = true;
    listeners = new Set();
    vi.stubGlobal('matchMedia', () => ({
      get matches() {
        return systemIsDark;
      },
      addEventListener: (_: string, listener: () => void) => listeners.add(listener),
      removeEventListener: (_: string, listener: () => void) => listeners.delete(listener)
    }));
  });

  afterEach(() => {
    // Stops following the system of this test
    themeState.apply('steampunk-dark');
    vi.unstubAllGlobals();
  });

  it.each([
    ['steampunk-light', 'light'],
    ['steampunk-dark', 'dark']
  ] as const)('shows %s', (theme, resolved) => {
    themeState.apply(theme);

    expect(themeState.current).toBe(theme);
    expect(themeState.resolved).toBe(resolved);
    expect(document.body.dataset.theme).toBe(theme);
    expect(document.documentElement.style.colorScheme).toBe(resolved);
  });

  it('follows the system, also when it changes', () => {
    themeState.apply('system');
    expect(themeState.current).toBe('system');
    expect(themeState.resolved).toBe('dark');

    changeSystemTheme(false);
    expect(themeState.resolved).toBe('light');
    expect(document.body.dataset.theme).toBe('steampunk-light');
  });

  it('listens to the system once, and no longer when a theme is chosen', () => {
    themeState.apply('system');
    themeState.apply('system');
    expect(listeners.size).toBe(1);

    themeState.apply('steampunk-dark');
    expect(listeners.size).toBe(0);
  });
});
