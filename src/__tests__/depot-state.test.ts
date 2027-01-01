import { beforeEach, describe, expect, it, vi } from 'vitest';

const invoke = vi.hoisted(() => vi.fn());
vi.mock('@tauri-apps/api/core', () => ({ invoke }));

import { createDepotState } from '#lib/features/depot/DepotState.svelte.ts';
import type { DepotRollingStockView } from '#lib/bindings.ts';
import { makeVehicle } from './lib/features/depot/fixtures';

async function loadedState(...rollingStocks: DepotRollingStockView[]) {
  invoke.mockResolvedValue({ rollingStocks });
  const state = createDepotState();
  await state.load();
  return state;
}

const titles = (state: ReturnType<typeof createDepotState>) =>
  state.groups.map((group) => [group.id, ...group.vehicles.map((vehicle) => vehicle.title)]);

describe('DepotState', () => {
  beforeEach(() => {
    invoke.mockReset();
    vi.spyOn(console, 'error').mockImplementation(() => {});
  });

  it('does not call the depot empty before it has loaded', async () => {
    const state = createDepotState();
    expect(state.hasLoaded).toBe(false);

    const loaded = await loadedState();
    expect(invoke.mock.calls[0].slice(0, 2)).toEqual(['get_depot', { lang: 'en' }]);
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

    state.query = 'fs';
    expect(state.resultCount).toBe(1);
    expect(state.categories.group.options).toMatchObject([
      { value: 'locomotives', count: 1, selected: false },
      { value: 'freightCars', count: 0, selected: false }
    ]);
  });

  it('shows only the selected kinds until the filters are cleared', async () => {
    const state = await loadedState(
      makeVehicle('1'),
      makeVehicle('2', { category: 'FREIGHT_CAR' }),
      makeVehicle('3', { category: 'PASSENGER_CAR' })
    );

    state.categories.toggle('freightCars');
    state.categories.toggle('locomotives');
    expect(state.groups.map((group) => group.id)).toEqual(['locomotives', 'freightCars']);

    state.categories.toggle('locomotives');
    expect(state.groups.map((group) => group.id)).toEqual(['freightCars']);

    state.query = 'nothing';
    expect(state.resultCount).toBe(0);
    state.clearFilters();
    expect(state.query).toBe('');
    expect(state.resultCount).toBe(3);
  });

  it('ignores a selected kind that left the depot', async () => {
    const state = await loadedState(makeVehicle('1'), makeVehicle('2', { category: 'RAILCAR' }));
    state.categories.toggle('railcarsAndMultipleUnits');

    invoke.mockResolvedValue({ rollingStocks: [makeVehicle('1')] });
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

  it('keeps the vehicles when loading again fails, until it works', async () => {
    const state = await loadedState(makeVehicle('1'));

    invoke.mockRejectedValue(new Error('Depot unavailable'));
    await state.load();
    expect(state.error).toMatchObject({ message: 'Depot unavailable' });
    expect(state.isLoading).toBe(false);
    expect(state.vehicles).toHaveLength(1);

    invoke.mockResolvedValue({ rollingStocks: [] });
    await state.load();
    expect(state.error).toBeNull();
    expect(state.isEmpty).toBe(true);
  });

  it('ignores the answer of a load that is out of date', async () => {
    let answerFirst = (_value: unknown) => {};
    invoke.mockImplementationOnce(() => new Promise((resolve) => (answerFirst = resolve)));
    const state = createDepotState();
    const first = state.load();

    let answerSecond = (_value: unknown) => {};
    invoke.mockImplementationOnce(() => new Promise((resolve) => (answerSecond = resolve)));
    const second = state.load();

    answerFirst({ rollingStocks: [makeVehicle('1'), makeVehicle('2')] });
    await first;
    expect(state.hasLoaded).toBe(false);
    expect(state.isLoading).toBe(true);

    answerSecond({ rollingStocks: [makeVehicle('3')] });
    await second;
    expect(state.vehicles.map((vehicle) => vehicle.id)).toEqual([makeVehicle('3').id]);
    expect(state.isLoading).toBe(false);
  });
});
