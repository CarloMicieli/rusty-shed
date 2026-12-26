import { beforeEach, describe, expect, it, vi } from 'vitest';

const safeInvokeMock = vi.hoisted(() => vi.fn());
vi.mock('#lib/services/index.ts', () => ({
  safeInvoke: safeInvokeMock,
  getErrorMessage: (error: { message: string }) => error.message
}));

import { createDepotState } from '#lib/features/depot/DepotState.svelte.ts';
import type { DepotRollingStockView } from '#lib/bindings.ts';
import { makeVehicle } from './lib/features/depot/fixtures';

async function loadedState(...rollingStocks: DepotRollingStockView[]) {
  safeInvokeMock.mockResolvedValue({ ok: true, data: { rollingStocks } });
  const state = createDepotState();
  await state.load();
  return state;
}

const titles = (state: ReturnType<typeof createDepotState>) =>
  state.groups.map((group) => [group.id, ...group.vehicles.map((vehicle) => vehicle.title)]);

describe('DepotState', () => {
  beforeEach(() => {
    vi.clearAllMocks();
  });

  it('does not call the depot empty before it has loaded', async () => {
    const state = createDepotState();
    expect(state.hasLoaded).toBe(false);

    const loaded = await loadedState();
    expect(safeInvokeMock).toHaveBeenCalledWith('get_depot', { lang: 'en' });
    expect(loaded.hasLoaded).toBe(true);
    expect(loaded.isEmpty).toBe(true);
  });

  it('groups the vehicles by kind, leaving out the kinds with none', async () => {
    const state = await loadedState(
      makeVehicle('1', { category: 'FREIGHT_CAR', seriesCode: 'Eaos', roadNumber: null }),
      makeVehicle('2', { category: 'RAILCAR', seriesCode: 'ALn 668', roadNumber: null }),
      makeVehicle('3', { category: 'ELECTRIC_MULTIPLE_UNIT', seriesCode: 'ALe 803' })
    );

    expect(titles(state)).toEqual([
      ['railcarsAndMultipleUnits', 'ALe 803 001', 'ALn 668'],
      ['freightCars', 'Eaos']
    ]);
    expect(state.resultCount).toBe(3);
  });

  it('counts what each kind would show for the search', async () => {
    const state = await loadedState(
      makeVehicle('1', { railwayCompanyName: 'FS' }),
      makeVehicle('2', { railwayCompanyName: 'SBB' }),
      makeVehicle('3', { category: 'FREIGHT_CAR', railwayCompanyName: 'SBB' })
    );

    state.setQuery('fs');
    expect(state.resultCount).toBe(1);
    expect(state.groupOptions).toEqual([
      { id: 'locomotives', count: 1, selected: false },
      { id: 'freightCars', count: 0, selected: false }
    ]);
  });

  it('shows only the selected kinds until the filters are cleared', async () => {
    const state = await loadedState(
      makeVehicle('1'),
      makeVehicle('2', { category: 'FREIGHT_CAR' }),
      makeVehicle('3', { category: 'PASSENGER_CAR' })
    );

    state.toggleGroup('freightCars');
    state.toggleGroup('locomotives');
    expect(state.groups.map((group) => group.id)).toEqual(['locomotives', 'freightCars']);

    state.toggleGroup('locomotives');
    expect(state.groups.map((group) => group.id)).toEqual(['freightCars']);

    state.setQuery('nothing');
    expect(state.resultCount).toBe(0);
    state.clearFilters();
    expect(state.query).toBe('');
    expect(state.resultCount).toBe(3);
  });

  it('ignores a selected kind that left the depot', async () => {
    const state = await loadedState(makeVehicle('1'), makeVehicle('2', { category: 'RAILCAR' }));
    state.toggleGroup('railcarsAndMultipleUnits');

    safeInvokeMock.mockResolvedValue({ ok: true, data: { rollingStocks: [makeVehicle('1')] } });
    await state.load();
    expect(state.resultCount).toBe(1);
  });

  it('sorts by a column and reverses it the second time', async () => {
    const state = await loadedState(
      makeVehicle('1', { dccAddress: 12 }),
      makeVehicle('2', { seriesCode: 'E.626', dccAddress: 3 })
    );
    const addresses = () => state.groups[0].vehicles.map((vehicle) => vehicle.dccAddress);

    state.toggleSort('dccAddress');
    expect(addresses()).toEqual([3, 12]);
    state.toggleSort('dccAddress');
    expect(addresses()).toEqual([12, 3]);
    state.toggleSort('title');
    expect(state.sort).toEqual({ key: 'title', descending: false });
  });

  it('records backend failures and recovers on retry', async () => {
    safeInvokeMock.mockResolvedValue({ ok: false, error: { message: 'Depot unavailable' } });
    const state = createDepotState();
    await state.load();
    expect(state.error).toBe('Depot unavailable');
    expect(state.isLoading).toBe(false);

    safeInvokeMock.mockResolvedValue({ ok: true, data: { rollingStocks: [] } });
    await state.load();
    expect(state.error).toBeNull();
  });

  it('converts thrown JavaScript failures to an error message', async () => {
    safeInvokeMock.mockRejectedValue(new Error('IPC crashed'));
    const state = createDepotState();
    await state.load();
    expect(state.error).toBe('IPC crashed');
    expect(state.isLoading).toBe(false);
  });
});
