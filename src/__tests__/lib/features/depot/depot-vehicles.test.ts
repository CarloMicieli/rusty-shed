import { describe, expect, it } from 'vitest';
import {
  matchesQuery,
  sortVehicles,
  toDepotVehicle
} from '#lib/features/depot/utils/depot-vehicles.ts';
import { makeVehicle } from './fixtures';

describe('toDepotVehicle', () => {
  it('does not repeat a series that the road number already shows', () => {
    const vehicle = toDepotVehicle(makeVehicle('1', { roadNumber: 'E.444.005' }));
    expect(vehicle.title).toBe('E.444.005');
    expect(vehicle.description).toBe('Electric locomotive');
  });

  it('falls back to the model description, without showing it twice', () => {
    const vehicle = toDepotVehicle(makeVehicle('1', { seriesCode: null, roadNumber: null }));
    expect(vehicle.title).toBe('Electric locomotive');
    expect(vehicle.description).toBeNull();
  });

  it('only says how ready for DCC a vehicle is when it has no address', () => {
    expect(toDepotVehicle(makeVehicle('1')).control).toBe('DCC Ready');
    expect(toDepotVehicle(makeVehicle('1', { dccAddress: 44 })).control).toBeNull();
  });
});

describe('matchesQuery', () => {
  const vehicle = toDepotVehicle(makeVehicle('1', { dccAddress: 44, livery: null }));

  it.each(['', '  ', 'e.444 001', 'electric', 'fs', 'acme 601', '44'])('finds "%s"', (query) => {
    expect(matchesQuery(vehicle, query)).toBe(true);
  });

  it.each(['sbb', 'null', 'dcc ready'])('does not find "%s"', (query) => {
    expect(matchesQuery(vehicle, query)).toBe(false);
  });
});

describe('sortVehicles', () => {
  it('reads numbers as numbers', () => {
    const vehicles = ['10', '9'].map((roadNumber) =>
      toDepotVehicle(makeVehicle(roadNumber, { roadNumber }))
    );
    const sorted = sortVehicles(vehicles, { key: 'title', descending: false });
    expect(sorted.map((vehicle) => vehicle.title)).toEqual(['E.444 9', 'E.444 10']);
  });

  it('keeps vehicles without a value last in either direction', () => {
    const vehicles = [null, 3, 12].map((dccAddress) =>
      toDepotVehicle(makeVehicle(String(dccAddress), { dccAddress }))
    );
    const addresses = (descending: boolean) =>
      sortVehicles(vehicles, { key: 'dccAddress', descending }).map((v) => v.dccAddress);
    expect(addresses(false)).toEqual([3, 12, null]);
    expect(addresses(true)).toEqual([12, 3, null]);
  });
});
