import type { LibraryEntityRow } from '#lib/services/entityLibrary.ts';
import type { LibraryTab } from './library-types';

/** The manufacturers and sellers of the settings page, with the tab and the search in use */
export class LibraryState {
  libraryActiveTab = $state<LibraryTab>('manufacturers');
  librarySearchQuery = $state('');
  libraryLoading = $state(false);
  libraryError = $state<string | null>(null);
  libraryManufacturers = $state<LibraryEntityRow[]>([]);
  librarySellers = $state<LibraryEntityRow[]>([]);
  libraryBuyers = $state<LibraryEntityRow[]>([]);

  setLibraryTab(tab: LibraryTab): void {
    this.libraryActiveTab = tab;
  }

  setLibrarySearchQuery(query: string): void {
    this.librarySearchQuery = query;
  }

  setLibraryRows(payload: {
    manufacturers: LibraryEntityRow[];
    sellers: LibraryEntityRow[];
    buyers: LibraryEntityRow[];
  }): void {
    this.libraryManufacturers = payload.manufacturers;
    this.librarySellers = payload.sellers;
    this.libraryBuyers = payload.buyers;
  }

  upsertLibraryManufacturer(row: LibraryEntityRow): void {
    this.libraryManufacturers = [
      row,
      ...this.libraryManufacturers.filter((entry) => entry.id !== row.id)
    ];
  }

  upsertCanonicalParty(row: LibraryEntityRow): void {
    this.librarySellers = [row, ...this.librarySellers.filter((entry) => entry.id !== row.id)];
    this.libraryBuyers = [row, ...this.libraryBuyers.filter((entry) => entry.id !== row.id)];
  }

  removeLibraryManufacturer(id: string): void {
    this.libraryManufacturers = this.libraryManufacturers.filter((entry) => entry.id !== id);
  }

  removeCanonicalParty(id: string): void {
    this.librarySellers = this.librarySellers.filter((entry) => entry.id !== id);
    this.libraryBuyers = this.libraryBuyers.filter((entry) => entry.id !== id);
  }

  mergeLibraryManufacturer(sourceId: string): void {
    this.libraryManufacturers = this.libraryManufacturers.filter((entry) => entry.id !== sourceId);
  }

  mergeCanonicalParty(sourceId: string): void {
    this.librarySellers = this.librarySellers.filter((entry) => entry.id !== sourceId);
    this.libraryBuyers = this.libraryBuyers.filter((entry) => entry.id !== sourceId);
  }
}

/** One instance, so that the tab and the search are kept when the user comes back to the page */
export const libraryState = new LibraryState();
