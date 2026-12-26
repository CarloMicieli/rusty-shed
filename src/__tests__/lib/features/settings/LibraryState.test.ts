import { describe, expect, it } from 'vitest';
import { LibraryState } from '#lib/features/settings/LibraryState.svelte.ts';

describe('LibraryState', () => {
  it('updates library tab/query and replaces library rows', () => {
    const state = new LibraryState();
    state.setLibraryTab('sellers');
    state.setLibrarySearchQuery('Roco');
    state.setLibraryRows({
      manufacturers: [
        { id: 'mfr-1', name: 'Roco', countryCode: null, usageCount: 1, isSystemSeeded: false }
      ],
      sellers: [
        {
          id: 'seller-1',
          name: 'Model Shop',
          countryCode: null,
          usageCount: 1,
          isSystemSeeded: false
        }
      ],
      buyers: []
    });

    expect(state.libraryActiveTab).toBe('sellers');
    expect(state.librarySearchQuery).toBe('Roco');
    expect(state.libraryManufacturers).toHaveLength(1);
    expect(state.librarySellers[0].id).toBe('seller-1');
  });

  it('upserts and removes library entities without mutating unrelated rows', () => {
    const state = new LibraryState();
    state.setLibraryRows({
      manufacturers: [
        { id: 'mfr-1', name: 'Roco', countryCode: null, usageCount: 1, isSystemSeeded: false }
      ],
      sellers: [
        { id: 'party-1', name: 'Old Name', countryCode: null, usageCount: 1, isSystemSeeded: false }
      ],
      buyers: [
        { id: 'party-1', name: 'Old Name', countryCode: null, usageCount: 1, isSystemSeeded: false }
      ]
    });

    state.upsertLibraryManufacturer({
      id: 'mfr-1',
      name: 'Roco Updated',
      countryCode: null,
      usageCount: 1,
      isSystemSeeded: false
    });
    state.upsertCanonicalParty({
      id: 'party-1',
      name: 'New Name',
      countryCode: null,
      usageCount: 1,
      isSystemSeeded: false
    });
    state.removeLibraryManufacturer('missing');

    expect(state.libraryManufacturers[0].name).toBe('Roco Updated');
    expect(state.librarySellers[0].name).toBe('New Name');
    expect(state.libraryBuyers[0].name).toBe('New Name');

    state.mergeLibraryManufacturer('mfr-1');
    state.mergeCanonicalParty('party-1');
    expect(state.libraryManufacturers).toHaveLength(0);
    expect(state.librarySellers).toHaveLength(0);
    expect(state.libraryBuyers).toHaveLength(0);
  });
});
