import { beforeEach, describe, expect, it, vi } from 'vitest';

const { mockCommands } = vi.hoisted(() => ({
  mockCommands: {
    getManufacturers: vi.fn(),
    getRailwayCompanies: vi.fn(),
    getSellers: vi.fn()
  }
}));

import { commandErrors } from '../../../mocks/command-errors';

vi.mock('#lib/bindings.ts', () => ({
  commands: mockCommands
}));

import {
  getManufacturers,
  getRailwayCompanies,
  getSellers
} from '#lib/features/settings/services/LibraryService.ts';

describe('LibraryService', () => {
  beforeEach(() => {
    vi.clearAllMocks();
  });

  it('maps manufacturer metadata into library rows', async () => {
    mockCommands.getManufacturers.mockResolvedValue([
      {
        id: 'trn:manufacturer:acme',
        name: 'ACME',
        registeredCompanyName: null,
        countryCode: 'IT',
        status: 'ACTIVE',
        websiteUrl: 'https://www.acme.example/',
        isSystemSeeded: true,
        isFavourite: true,
        usageCount: 3
      }
    ]);

    const result = await getManufacturers();

    expect(result).toEqual({
      ok: true,
      data: [
        {
          id: 'trn:manufacturer:acme',
          name: 'ACME',
          countryCode: 'IT',
          websiteUrl: 'https://www.acme.example/',
          isSystemSeeded: true,
          isFavourite: true,
          usageCount: 3
        }
      ]
    });
  });

  it('maps seller views using address country and metadata', async () => {
    const payload = [
      {
        id: 'trn:seller:model-shop',
        name: 'Model Shop',
        sellerType: 'SHOP',
        email: 'shop@example.com',
        phone: '12345',
        websiteUrl: 'https://www.model-shop.example',
        address: {
          street_address: 'street',
          extended_address: null,
          city: 'Berlin',
          region: null,
          postal_code: '10115',
          country: 'DE'
        },
        isSystemSeeded: false,
        usageCount: 1
      }
    ];

    mockCommands.getSellers.mockResolvedValue(payload);

    const sellers = await getSellers();

    expect(sellers.ok && sellers.data[0]).toEqual({
      id: 'trn:seller:model-shop',
      name: 'Model Shop',
      countryCode: 'DE',
      websiteUrl: 'https://www.model-shop.example',
      isSystemSeeded: false,
      usageCount: 1,
      seller: {
        id: 'trn:seller:model-shop',
        name: 'Model Shop',
        sellerType: 'SHOP',
        email: 'shop@example.com',
        phone: '12345',
        websiteUrl: 'https://www.model-shop.example',
        streetAddress: 'street',
        extendedAddress: null,
        city: 'Berlin',
        stateRegion: null,
        postalCode: '10115',
        countryCode: 'DE',
        createdAt: null,
        updatedAt: null
      }
    });
  });

  it('sorts the names whatever their case and accents', async () => {
    const rows = ['AGM', 'Accurail', 'Zeta', 'ace', 'Öst'].map((name) => ({ id: name, name }));
    mockCommands.getManufacturers.mockResolvedValue(rows);
    mockCommands.getRailwayCompanies.mockResolvedValue(rows);
    mockCommands.getSellers.mockResolvedValue(rows);

    for (const load of [getManufacturers, getRailwayCompanies, getSellers]) {
      const result = await load();
      expect(result.ok && result.data.map(({ name }) => name)).toEqual([
        'Accurail',
        'ace',
        'AGM',
        'Öst',
        'Zeta'
      ]);
    }
  });

  it.each(commandErrors)('returns the failure %o', async (error, kind, message) => {
    mockCommands.getSellers.mockRejectedValue(error);
    mockCommands.getManufacturers.mockRejectedValue(error);

    const failure = { ok: false, error: { kind, message, errorId: expect.any(String) } };
    expect(await getSellers()).toMatchObject(failure);
    expect(await getManufacturers()).toMatchObject(failure);
  });

  it('returns errors that do not come from the backend too', async () => {
    mockCommands.getManufacturers.mockRejectedValueOnce(new Error('network fail'));
    mockCommands.getSellers.mockRejectedValueOnce('boom');

    expect(await getManufacturers()).toMatchObject({
      ok: false,
      error: { kind: 'unknown', message: 'network fail' }
    });
    expect(await getSellers()).toMatchObject({
      ok: false,
      error: { kind: 'unknown', message: 'boom' }
    });
  });
});
