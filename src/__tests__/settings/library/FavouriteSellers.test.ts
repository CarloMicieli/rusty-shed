import { fireEvent, render, screen, waitFor, within } from '@testing-library/svelte';
import { beforeEach, describe, expect, it, vi } from 'vitest';

const { mockCommands, mockToaster } = vi.hoisted(() => ({
  mockCommands: {
    getManufacturers: vi.fn(),
    getSellers: vi.fn(),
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

describe('Favourite sellers in the settings', () => {
  beforeEach(() => {
    vi.clearAllMocks();
    mockCommands.getManufacturers.mockResolvedValue([]);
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

  it('has no favourites among the manufacturers', async () => {
    mockCommands.getSellers.mockResolvedValue([]);
    mockCommands.getManufacturers.mockResolvedValue([
      { id: 'm', name: 'ACME', usageCount: 0, isSystemSeeded: false }
    ]);
    render(LibraryHarness, { tab: 'manufacturers' });

    expect(await screen.findAllByRole('button', { name: 'Edit ACME' })).not.toHaveLength(0);
    expect(screen.queryByRole('button', { name: /favourites/ })).not.toBeInTheDocument();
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
      targetId: null,
      onTargetChange: vi.fn(),
      onOpenChange: vi.fn(),
      onConfirm: vi.fn()
    });

    const favourites = screen.getByRole('group', { name: 'Favourite sellers' });
    expect(within(favourites).getAllByRole('option')).toHaveLength(1);
    const names = screen.getAllByRole('option').map(({ textContent }) => textContent);
    expect(names.slice(1)).toEqual(['Zeta', 'Alpha']);
  });
});
