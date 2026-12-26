import { beforeEach, describe, expect, it, vi } from 'vitest';

const safeInvoke = vi.hoisted(() => vi.fn());
const getLocale = vi.hoisted(() => vi.fn());
vi.mock('#lib/services/index.ts', () => ({ safeInvoke }));
vi.mock('#lib/paraglide/runtime.js', () => ({ getLocale }));

import { getDepot } from '#lib/features/depot/services/DepotService.ts';
import { makeVehicle } from './fixtures';

describe('getDepot', () => {
  beforeEach(() => {
    vi.clearAllMocks();
    getLocale.mockReturnValue('it');
  });

  it('asks for the depot in the language of the app', async () => {
    const result = { ok: true, data: { rollingStocks: [makeVehicle('1')] } };
    safeInvoke.mockResolvedValue(result);

    expect(await getDepot()).toEqual(result);
    expect(safeInvoke).toHaveBeenCalledWith('get_depot', { lang: 'it' });
  });

  it('returns the failure of the command', async () => {
    const result = { ok: false, error: { kind: 'database', message: 'Depot unavailable' } };
    safeInvoke.mockResolvedValue(result);

    expect(await getDepot()).toEqual(result);
  });
});
