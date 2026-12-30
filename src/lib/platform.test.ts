import { afterEach, describe, expect, it, vi } from 'vitest';
import { isMobilePlatform, isShortcut } from './platform';

describe('isMobilePlatform', () => {
  afterEach(() => vi.unstubAllGlobals());

  it.each([
    ['Mozilla/5.0 (Linux; Android 15; Pixel 9) AppleWebKit/537.36', true],
    ['Mozilla/5.0 (iPhone; CPU iPhone OS 18_0 like Mac OS X)', true],
    ['Mozilla/5.0 (X11; Linux x86_64) AppleWebKit/605.1.15', false],
    ['Mozilla/5.0 (Windows NT 10.0; Win64; x64)', false]
  ])('%s → %s', (userAgent, expected) => {
    vi.stubGlobal('navigator', { userAgent });
    expect(isMobilePlatform()).toBe(expected);
  });
});

describe('isShortcut', () => {
  const linux = 'Mozilla/5.0 (X11; Linux x86_64) AppleWebKit/605.1.15';
  const mac = 'Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7) AppleWebKit/605.1.15';

  afterEach(() => vi.unstubAllGlobals());

  it.each<[string, KeyboardEventInit, boolean]>([
    [linux, { key: 'n', ctrlKey: true }, true],
    [linux, { key: 'N', ctrlKey: true }, true],
    [linux, { key: 'n' }, false],
    [linux, { key: 'l', ctrlKey: true }, false],
    [linux, { key: 'n', metaKey: true }, false],
    [linux, { key: 'n', ctrlKey: true, altKey: true }, false],
    [linux, { key: 'N', ctrlKey: true, shiftKey: true }, false],
    [mac, { key: 'n', metaKey: true }, true],
    [mac, { key: 'n', ctrlKey: true }, false]
  ])('%s, %o → %s', (userAgent, init, expected) => {
    vi.stubGlobal('navigator', { userAgent });
    expect(isShortcut(new KeyboardEvent('keydown', init), 'n')).toBe(expected);
  });
});
