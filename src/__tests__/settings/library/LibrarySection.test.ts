import { fireEvent, render, screen, waitFor } from '@testing-library/svelte';
import { beforeEach, describe, expect, it, vi } from 'vitest';

const {
  mockGetManufacturers,
  mockGetSellers,
  mockUpdateManufacturer,
  mockUpdateSeller,
  mockToasterSuccess,
  mockToasterSignal
} = vi.hoisted(() => ({
  mockGetManufacturers: vi.fn(),
  mockGetSellers: vi.fn(),
  mockUpdateManufacturer: vi.fn(),
  mockUpdateSeller: vi.fn(),
  mockToasterSuccess: vi.fn(),
  mockToasterSignal: vi.fn()
}));

vi.mock('#lib/paraglide/messages.js', async (importOriginal) => {
  const actual = (await importOriginal()) as Record<string, unknown>;
  return Object.fromEntries(
    Object.entries(actual).map(([k, v]) => [
      k,
      typeof v === 'function'
        ? (params?: { name?: string }) => (params?.name ? `${k}:${params.name}` : k)
        : v
    ])
  );
});

vi.mock('#lib/toaster.ts', () => ({
  toaster: {
    success: mockToasterSuccess,
    signal: mockToasterSignal
  }
}));

vi.mock('#lib/bindings.ts', () => ({
  commands: {
    getManufacturers: () => mockGetManufacturers(),
    getRailwayCompanies: () => Promise.resolve([]),
    getSellers: () => mockGetSellers(),
    updateManufacturer: (...args: unknown[]) => mockUpdateManufacturer(...args),
    updateSeller: (...args: unknown[]) => mockUpdateSeller(...args)
  }
}));

vi.mock('#lib/features/quick-add/QuickAddEntityForm.svelte', async () => {
  const module = await import('../../stubs/QuickAddEntityFormStub.svelte');
  return { default: module.default };
});

import { LibraryState } from '#lib/features/settings/LibraryState.svelte.ts';
import LibraryHarness from './LibraryHarness.svelte';

const manufacturerRow = {
  id: 'trn:manufacturer:acme',
  name: 'ACME',
  countryCode: 'IT',
  websiteUrl: 'https://www.acme.example/',
  usageCount: 0,
  isSystemSeeded: false
};

const sellerRow = {
  id: 'trn:seller:model-shop',
  name: 'Model Shop',
  sellerType: 'MARKETPLACE',
  email: 'shop@example.com',
  phone: '12345',
  websiteUrl: 'https://www.model-shop.example',
  address: {
    street_address: 'Hauptstrasse 1',
    extended_address: 'Hof 2',
    city: 'Berlin',
    region: 'BE',
    postal_code: '10115',
    country: 'DE'
  },
  usageCount: 0,
  isSystemSeeded: false
};

describe('LibrarySection', () => {
  beforeEach(() => {
    vi.clearAllMocks();

    mockGetManufacturers.mockResolvedValue([manufacturerRow]);
    mockGetSellers.mockResolvedValue([sellerRow]);
    mockUpdateManufacturer.mockResolvedValue({
      id: manufacturerRow.id,
      name: 'acme updated',
      registeredCompanyName: null,
      countryCode: 'IT',
      status: 'ACTIVE',
      websiteUrl: null,
      isSystemSeeded: false,
      usageCount: 0
    });
    mockUpdateSeller.mockResolvedValue({
      id: sellerRow.id,
      name: 'model shop updated',
      sellerType: 'SHOP',
      email: null,
      phone: null,
      websiteUrl: null,
      address: null
    });
  });

  it('loads library rows on mount and renders initial tab', async () => {
    render(LibraryHarness);

    await waitFor(() => {
      expect(screen.getAllByText('ACME').length).toBeGreaterThan(0);
    });

    expect(mockGetManufacturers).toHaveBeenCalledOnce();
    expect(mockGetSellers).toHaveBeenCalledOnce();
  });

  it('loads the list again once a manufacturer is added', async () => {
    render(LibraryHarness);

    await waitFor(() => {
      expect(screen.getAllByText('ACME').length).toBeGreaterThan(0);
    });

    mockGetManufacturers.mockResolvedValue([
      manufacturerRow,
      { ...manufacturerRow, id: 'trn:manufacturer:new-maker', name: 'New Maker' }
    ]);
    await fireEvent.click(screen.getByRole('button', { name: 'settings_library_add_new' }));
    await fireEvent.click(screen.getByRole('button', { name: 'quick-form-success' }));

    expect((await screen.findAllByText('New Maker')).length).toBeGreaterThan(0);
    expect(mockToasterSuccess).toHaveBeenCalled();
  });

  it('edits a manufacturer and calls updateManufacturer through onSubmit', async () => {
    render(LibraryHarness);

    await waitFor(() => {
      expect(screen.getAllByText('ACME').length).toBeGreaterThan(0);
    });

    await fireEvent.click(
      screen.getAllByRole('button', {
        name: 'settings_library_edit_row:ACME'
      })[0]
    );

    expect(screen.getByText('settings_library_update_action')).toBeInTheDocument();
    mockGetManufacturers.mockResolvedValue([{ ...manufacturerRow, name: 'acme updated' }]);

    await fireEvent.click(screen.getByRole('button', { name: 'quick-form-success' }));

    await waitFor(() => {
      expect(mockUpdateManufacturer).toHaveBeenCalledOnce();
    });
    expect(mockUpdateManufacturer).toHaveBeenCalledWith({
      id: manufacturerRow.id,
      name: 'ACME updated',
      websiteUrl: 'https://www.acme.example/',
      countryCode: 'IT'
    });

    expect((await screen.findAllByText('acme updated')).length).toBeGreaterThan(0);
  });

  it('applies seller edit updates in sellers tab', async () => {
    render(LibraryHarness, { tab: 'sellers' });

    await waitFor(() => {
      expect(screen.getAllByText('Model Shop').length).toBeGreaterThan(0);
    });

    await fireEvent.click(
      screen.getAllByRole('button', {
        name: 'settings_library_edit_row:Model Shop'
      })[0]
    );

    mockGetSellers.mockResolvedValue([{ ...sellerRow, name: 'model shop updated' }]);
    await fireEvent.click(screen.getByRole('button', { name: 'quick-form-success' }));

    await waitFor(() => {
      expect(mockUpdateSeller).toHaveBeenCalledOnce();
      expect(screen.getAllByText('model shop updated').length).toBeGreaterThan(0);
    });

    expect(screen.getAllByText('model shop updated').length).toBeGreaterThan(0);
  });

  it('keeps the stored seller values that the edit form does not show', async () => {
    render(LibraryHarness, { tab: 'sellers' });

    const [editButton] = await screen.findAllByRole('button', {
      name: 'settings_library_edit_row:Model Shop'
    });
    await fireEvent.click(editButton);
    await fireEvent.click(screen.getByRole('button', { name: 'quick-form-success' }));

    await waitFor(() => {
      expect(mockUpdateSeller).toHaveBeenCalledOnce();
    });
    expect(mockUpdateSeller).toHaveBeenCalledWith({
      id: sellerRow.id,
      name: 'Model Shop updated',
      sellerType: 'MARKETPLACE',
      email: 'shop@example.com',
      phone: '12345',
      websiteUrl: 'https://www.model-shop.example',
      streetAddress: 'Hauptstrasse 1',
      extendedAddress: 'Hof 2',
      city: 'Berlin',
      stateRegion: 'BE',
      postalCode: '10115',
      countryCode: 'DE',
      createdAt: null
    });
  });

  it('keeps the tab and the search for the next visit', async () => {
    const library = new LibraryState();
    const { unmount } = render(LibraryHarness, { library, tab: 'sellers' });
    await screen.findAllByText('Model Shop');
    await fireEvent.input(screen.getByRole('searchbox'), { target: { value: 'nothing' } });
    expect(screen.getByText('settings_library_empty_state')).toBeInTheDocument();
    unmount();

    render(LibraryHarness, { library, tab: 'sellers' });
    expect(screen.getByRole('searchbox')).toHaveValue('nothing');
  });

  it('shows the first page of the results, and an earlier page when the last one is gone', async () => {
    const makers = Array.from({ length: 11 }, (_, i) => ({
      ...manufacturerRow,
      id: `maker-${i}`,
      name: `Maker ${i}`
    }));
    mockGetManufacturers.mockResolvedValue(makers);
    const library = new LibraryState();
    render(LibraryHarness, { library });
    const next = { name: 'settings_library_pagination_next_aria' };
    await fireEvent.click(await screen.findByRole('button', next));
    expect(screen.getAllByText('Maker 10').length).toBeGreaterThan(0);

    mockGetManufacturers.mockResolvedValue(makers.slice(0, 10));
    await library.load();
    expect((await screen.findAllByText('Maker 0')).length).toBeGreaterThan(0);

    mockGetManufacturers.mockResolvedValue(makers);
    await library.load();
    await fireEvent.input(screen.getByRole('searchbox'), { target: { value: 'maker' } });
    expect(screen.getAllByText('Maker 0').length).toBeGreaterThan(0);
  });
});
