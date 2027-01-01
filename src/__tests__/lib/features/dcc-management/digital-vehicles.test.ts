import { describe, expect, it } from 'vitest';
import {
  findAddressOwner,
  groupVehicles,
  matchesQuery,
  toDigitalVehicles
} from '#lib/features/dcc-management/utils/digital-vehicles.ts';
import { makeDigital, makeInstallable } from './fixtures';

describe('toDigitalVehicles', () => {
  it('lists a vehicle on the roster once, with its decoder and its socket', () => {
    const vehicles = toDigitalVehicles(
      [makeDigital('1', { dcc_address: 44 })],
      [makeInstallable('1', { has_decoder: true, dcc_interface: 'MTC_21' })]
    );
    expect(vehicles).toHaveLength(1);
    expect(vehicles[0]).toMatchObject({
      group: 'addressed',
      title: 'E.444 1',
      address: 44,
      equipment: 'ESU 58410 · Sound',
      dccInterface: 'MTC_21'
    });
  });

  it.each([
    ['DCC_FITTED', 'unaddressed'],
    ['DCC_SOUND', 'unaddressed'],
    ['DCC_READY', 'ready'],
    ['NO_DCC', null],
    [null, null]
  ] as const)('puts a %s vehicle without a decoder in group %s', (control, group) => {
    expect(toDigitalVehicles([], [makeInstallable('1', { control })])[0].group).toBe(group);
  });

  it('describes a decoder that is not on record as the model was sold', () => {
    const [vehicle] = toDigitalVehicles(
      [makeDigital('001', { decoder: null })],
      [makeInstallable('001', { has_decoder: true, control: 'DCC_SOUND' })]
    );
    expect(vehicle).toMatchObject({ group: 'addressed', address: 3, decoderId: null });
    expect(vehicle.usesStock).toBe(false);
    expect(vehicle.equipment).toMatch(/^DCC Sound/i);
  });

  it('falls back to the description for a vehicle without series and number', () => {
    const [vehicle] = toDigitalVehicles(
      [makeDigital('1', { series_code: null, road_number: null })],
      []
    );
    expect(vehicle).toMatchObject({ title: 'Express locomotive', description: null });
  });
});

describe('groupVehicles', () => {
  it('sorts by address, then by title, and leaves out empty groups', () => {
    const vehicles = toDigitalVehicles(
      [makeDigital('a', { dcc_address: 100 }), makeDigital('b', { dcc_address: 9 })],
      [makeInstallable('10'), makeInstallable('9'), makeInstallable('x', { control: null })]
    );
    const groups = groupVehicles(vehicles, { key: 'address', descending: false });
    expect(groups.map((group) => group.id)).toEqual(['addressed', 'ready']);
    expect(groups[0].vehicles.map((vehicle) => vehicle.address)).toEqual([9, 100]);
    expect(groups[1].vehicles.map((vehicle) => vehicle.title)).toEqual(['E.656 9', 'E.656 10']);
  });

  it('sorts by another column in either direction, with the missing values last', () => {
    const vehicles = toDigitalVehicles(
      [],
      [
        makeInstallable('1', { railway_company_name: 'DB' }),
        makeInstallable('2', { railway_company_name: null }),
        makeInstallable('3', { railway_company_name: 'SNCF' })
      ]
    );
    const companies = (descending: boolean) =>
      groupVehicles(vehicles, { key: 'company', descending })[0].vehicles.map(
        (vehicle) => vehicle.company
      );
    expect(companies(false)).toEqual(['DB', 'SNCF', null]);
    expect(companies(true)).toEqual(['SNCF', 'DB', null]);
  });
});

describe('matchesQuery', () => {
  const [vehicle] = toDigitalVehicles([makeDigital('005', { dcc_address: 44 })], []);

  it.each(['', '  ', '44', 'e.444', '005', 'EXPRESS', 'fs', 'esu 584', 'sound'])(
    'finds "%s"',
    (query) => expect(matchesQuery(vehicle, query)).toBe(true)
  );

  it('does not find anything else', () => expect(matchesQuery(vehicle, 'lenz')).toBe(false));
});

describe('findAddressOwner', () => {
  const vehicles = toDigitalVehicles([makeDigital('1', { dcc_address: 44 })], []);

  it('finds the other vehicle with the address, but not the vehicle itself', () => {
    expect(findAddressOwner(vehicles, 44, null)).toBe(vehicles[0]);
    expect(findAddressOwner(vehicles, 44, vehicles[0].id)).toBeNull();
    expect(findAddressOwner(vehicles, 45, null)).toBeNull();
    expect(findAddressOwner(vehicles, null, null)).toBeNull();
  });
});
