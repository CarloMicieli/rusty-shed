import { beforeEach, describe, expect, it, vi } from 'vitest';

const invoke = vi.hoisted(() => vi.fn());
const getLocale = vi.hoisted(() => vi.fn());
vi.mock('@tauri-apps/api/core', () => ({ invoke }));
vi.mock('#lib/paraglide/runtime.js', () => ({ getLocale }));

import { getDepot } from '#lib/features/depot/services/DepotService.ts';
import { makeVehicle } from './fixtures';

describe('getDepot', () => {
  beforeEach(() => {
    invoke.mockReset();
    vi.spyOn(console, 'error').mockImplementation(() => {});
    getLocale.mockReturnValue('it');
  });

  it('asks for the depot in the language of the app', async () => {
    const data = { rollingStocks: [makeVehicle('1')] };
    invoke.mockResolvedValue(data);

    expect(await getDepot()).toEqual({ ok: true, data });
    expect(invoke.mock.calls.map((call) => call.slice(0, 2))).toEqual([
      ['get_depot', { lang: 'it' }]
    ]);
  });

  it('returns the failure of the command', async () => {
    invoke.mockRejectedValue(new Error('Depot unavailable'));

    expect(await getDepot()).toMatchObject({
      ok: false,
      error: { message: 'Depot unavailable' }
    });
  });
});
