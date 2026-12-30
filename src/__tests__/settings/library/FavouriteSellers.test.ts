import { fireEvent, render, screen, waitFor, within } from '@testing-library/svelte';
import { beforeEach, describe, expect, it, vi } from 'vitest';

const { mockCommands, mockToaster } = vi.hoisted(() => ({
  mockCommands: {
    getManufacturers: vi.fn(),
    getRailwayCompanies: vi.fn(),
    getSellers: vi.fn(),
    setManufacturerFavourite: vi.fn(),
    setRailwayCompanyFavourite: vi.fn(),
    setSellerFavourite: vi.fn()
  },
  mockToaster: { success: vi.fn(), signal: vi.fn() }
}));

vi.mock('#lib/bindings.ts', () => ({ commands: mockCommands }));
vi.mock('#lib/toaster.ts', () => ({ toaster: mockToaster }));

import MergeEntityDialog from '#lib/features/settings/components/library/MergeEntityDialog.svelte';
import LibraryHarness from './LibraryHarness.svelte';

const seller = (isFavourite: boolean) => ({
  id: 'trn:seller:shop',
  name: 'Shop',
  sellerType: 'SHOP',
  email: null,
  phone: null,
  websiteUrl: null,
  address: null,
  isSystemSeeded: true,
  isFavourite,
  usageCount: 0
});

/** The table and the cards are both there: a style shows only one of them */
const heart = async (name: string) => (await screen.findAllByRole('button', { name }))[0];

describe('Favourites in the settings', () => {
  beforeEach(() => {
    vi.clearAllMocks();
    mockCommands.getManufacturers.mockResolvedValue([]);
    mockCommands.getRailwayCompanies.mockResolvedValue([]);
    mockCommands.getSellers.mockResolvedValue([]);
    mockCommands.setManufacturerFavourite.mockResolvedValue(null);
    mockCommands.setRailwayCompanyFavourite.mockResolvedValue(null);
    mockCommands.setSellerFavourite.mockResolvedValue(null);
  });

  it.each([
    [false, 'Add Shop to favourites', 'Remove Shop from favourites'],
    [true, 'Remove Shop from favourites', 'Add Shop to favourites']
  ])('changes a protected seller whose favourite is %s', async (isFavourite, before, after) => {
    mockCommands.getSellers
      .mockResolvedValueOnce([seller(isFavourite)])
      .mockResolvedValue([seller(!isFavourite)]);
    render(LibraryHarness, { tab: 'sellers' });

    await fireEvent.click(await heart(before));

    expect(mockCommands.setSellerFavourite).toHaveBeenCalledWith('trn:seller:shop', !isFavourite);
    expect(await heart(after)).toBeEnabled();
  });

  it('tells when the change fails', async () => {
    vi.spyOn(console, 'error').mockImplementation(() => {});
    mockCommands.getSellers.mockResolvedValue([seller(false)]);
    mockCommands.setSellerFavourite.mockRejectedValue(new Error('broken'));
    render(LibraryHarness, { tab: 'sellers' });

    await fireEvent.click(await heart('Add Shop to favourites'));

    await waitFor(() => expect(mockToaster.signal).toHaveBeenCalledOnce());
  });

  it('adds a protected manufacturer', async () => {
    const acme = { id: 'm', name: 'ACME', usageCount: 0, isSystemSeeded: true };
    mockCommands.getManufacturers
      .mockResolvedValueOnce([{ ...acme, isFavourite: false }])
      .mockResolvedValue([{ ...acme, isFavourite: true }]);
    render(LibraryHarness, { tab: 'manufacturers' });

    await fireEvent.click(await heart('Add ACME to favourites'));

    expect(mockCommands.setManufacturerFavourite).toHaveBeenCalledWith('m', true);
    expect(await heart('Remove ACME from favourites')).toBeEnabled();
  });

  it('protects a railway company that comes with the application', async () => {
    mockCommands.getRailwayCompanies.mockResolvedValue([
      { id: 'fs', name: 'FS', countryCode: 'IT', isFavourite: true, isCustom: false, usageCount: 2 }
    ]);
    render(LibraryHarness, { tab: 'railwayCompanies' });

    await fireEvent.click(await heart('Remove FS from favourites'));

    expect(mockCommands.setRailwayCompanyFavourite).toHaveBeenCalledWith('fs', false);
    for (const button of screen.getAllByRole('button', { name: /^(Edit|Delete) FS/ })) {
      expect(button).toBeDisabled();
    }
    expect(screen.queryByRole('button', { name: /^Merge FS/ })).toBeNull();
    expect(screen.getAllByText('Protected').length).toBeGreaterThan(0);
  });

  it('offers the favourites first to merge into', () => {
    const row = (id: string, isFavourite?: boolean) => ({
      id,
      name: id,
      countryCode: null,
      usageCount: 0,
      isSystemSeeded: false,
      isFavourite
    });
    render(MergeEntityDialog, {
      open: true,
      sourceName: 'Source',
      sourceId: 'Source',
      options: [row('Alpha', false), row('Source', true), row('Zeta', true)],
      headings: { favourites: 'Favourite makers', others: 'Other makers' },
      targetId: null,
      onTargetChange: vi.fn(),
      onOpenChange: vi.fn(),
      onConfirm: vi.fn()
    });

    const favourites = screen.getByRole('group', { name: 'Favourite makers' });
    expect(within(favourites).getAllByRole('option')).toHaveLength(1);
    const names = screen.getAllByRole('option').map(({ textContent }) => textContent);
    expect(names.slice(1)).toEqual(['Zeta', 'Alpha']);
  });
});
