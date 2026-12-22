import { afterEach, describe, expect, it, vi } from 'vitest';
import { isMobilePlatform } from './platform';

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
