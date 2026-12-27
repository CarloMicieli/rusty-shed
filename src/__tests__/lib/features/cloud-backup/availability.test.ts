import { afterEach, describe, expect, it, vi } from 'vitest';

const isMobilePlatform = vi.hoisted(() => vi.fn());
vi.mock('#lib/platform.ts', () => ({ isMobilePlatform }));

import { isCloudBackupAvailable } from '#lib/features/cloud-backup/utils/availability.ts';

describe('isCloudBackupAvailable', () => {
  afterEach(() => vi.unstubAllEnvs());

  it.each([
    { dev: true, mobile: false, available: true },
    { dev: true, mobile: true, available: false },
    { dev: false, mobile: false, available: false },
    { dev: false, mobile: true, available: false }
  ])('with dev $dev and mobile $mobile is $available', ({ dev, mobile, available }) => {
    vi.stubEnv('DEV', dev);
    isMobilePlatform.mockReturnValue(mobile);
    expect(isCloudBackupAvailable()).toBe(available);
  });
});
