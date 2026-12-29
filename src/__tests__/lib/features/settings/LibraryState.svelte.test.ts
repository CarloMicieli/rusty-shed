import { beforeEach, describe, expect, it, vi } from 'vitest';

const commands = vi.hoisted(() => ({
  getManufacturers: vi.fn(),
  getRailwayCompanies: vi.fn(),
  getSellers: vi.fn(),
  setManufacturerFavourite: vi.fn(),
  setRailwayCompanyFavourite: vi.fn(),
  setSellerFavourite: vi.fn(),
  updateManufacturer: vi.fn(),
  updateSeller: vi.fn(),
  deleteManufacturer: vi.fn(),
  deleteSeller: vi.fn(),
  mergeManufacturers: vi.fn(),
  mergeSellers: vi.fn()
}));
vi.mock('#lib/bindings.ts', () => ({ commands }));

import { LibraryState } from '#lib/features/settings/LibraryState.svelte.ts';

const failure = { DatabaseError: { message: 'locked', error_id: 'e-1' } };
const entity = (id: string, name = id, usageCount = 0) => ({
  id,
  name,
  countryCode: null,
  websiteUrl: null,
  usageCount,
  isSystemSeeded: false
});
const names = (state: LibraryState) => state.rows?.map(({ name }) => name) ?? null;
const values = { name: 'New', websiteUrl: '', countryCode: '' };

describe('LibraryState', () => {
  beforeEach(() => {
    for (const command of Object.values(commands)) command.mockReset();
    commands.getManufacturers.mockResolvedValue([entity('acme', 'ACME'), entity('roco', 'Roco')]);
    commands.getRailwayCompanies.mockResolvedValue([entity('fs', 'FS')]);
    commands.getSellers.mockResolvedValue([entity('shop', 'Shop')]);
    vi.spyOn(console, 'error').mockImplementation(() => {});
  });

  it('has no rows until they are loaded', async () => {
    const state = new LibraryState();
    expect(state.rows).toBeNull();
    expect(state.visible).toBeNull();

    const loading = state.load();
    expect(state.isLoading).toBe(true);
    await loading;
    expect(state.isLoading).toBe(false);
    expect(names(state)).toEqual(['ACME', 'Roco']);

    state.tab = 'railwayCompanies';
    expect(names(state)).toEqual(['FS']);
    state.tab = 'sellers';
    expect(names(state)).toEqual(['Shop']);
  });

  it('tells when only the railway companies fail to load', async () => {
    commands.getRailwayCompanies.mockRejectedValue(failure);
    const state = new LibraryState();
    await state.load();
    expect(state.error).not.toBeNull();
    expect(names(state)).toEqual(['ACME', 'Roco']);
  });

  it.each([
    ['manufacturers', commands.setManufacturerFavourite],
    ['railwayCompanies', commands.setRailwayCompanyFavourite],
    ['sellers', commands.setSellerFavourite]
  ] as const)('changes a favourite of the tab %s', async (tab, command) => {
    command.mockResolvedValue(null);
    const state = new LibraryState();
    state.tab = tab;
    expect((await state.setFavourite('id', true)).ok).toBe(true);
    expect(command).toHaveBeenCalledExactlyOnceWith('id', true);
  });

  it('finds the rows of the open tab by name or country', async () => {
    commands.getManufacturers.mockResolvedValue([
      { ...entity('acme', 'ACME'), countryCode: 'IT' },
      entity('roco', 'Roco')
    ]);
    const state = new LibraryState();
    await state.load();
    for (const [query, found] of [
      [' roc ', ['Roco']],
      ['it', ['ACME']],
      ['shop', []]
    ] as const) {
      state.query = query;
      expect(state.visible?.map(({ name }) => name)).toEqual(found);
    }
    expect(state.rows).toHaveLength(2);
  });

  it('keeps the rows and tells why, until a load succeeds', async () => {
    const state = new LibraryState();
    await state.load();

    commands.getManufacturers.mockResolvedValue([entity('piko', 'Piko')]);
    commands.getSellers.mockRejectedValueOnce(failure);
    await state.load();
    expect(state.error?.kind).toBe('database');
    expect(names(state)).toEqual(['Piko']);
    state.tab = 'sellers';
    expect(names(state)).toEqual(['Shop']);

    const loading = state.load();
    expect(state.error).not.toBeNull();
    await loading;
    expect(state.error).toBeNull();
  });

  it('ignores an older answer that arrives last', async () => {
    const older = Promise.withResolvers<unknown[]>();
    commands.getManufacturers.mockReturnValueOnce(older.promise);
    const state = new LibraryState();
    const first = state.load();
    await state.load();
    older.resolve([entity('old')]);
    await first;
    expect(names(state)).toEqual(['ACME', 'Roco']);
    expect(state.isLoading).toBe(false);
  });

  describe.each([
    {
      tab: 'manufacturers',
      update: commands.updateManufacturer,
      remove: commands.deleteManufacturer,
      merge: commands.mergeManufacturers,
      list: commands.getManufacturers
    },
    {
      tab: 'sellers',
      update: commands.updateSeller,
      remove: commands.deleteSeller,
      merge: commands.mergeSellers,
      list: commands.getSellers
    }
  ] as const)('changes of the $tab', ({ tab, update, remove, merge, list }) => {
    const changes = [
      ['update', update, (state: LibraryState) => state.update(state.rows![0], values)],
      ['delete', remove, (state: LibraryState) => state.delete('a')],
      ['merge', merge, (state: LibraryState) => state.merge('a', 'b')]
    ] as const;

    it.each(changes)('%s loads the rows again and tells the others', async (_, command, change) => {
      const onChanged = vi.fn();
      const state = new LibraryState(onChanged);
      state.tab = tab;
      await state.load();
      command.mockResolvedValue({ relinkedCount: 3 });
      list.mockResolvedValue([entity('b', 'After', 2)]);

      expect((await change(state)).ok).toBe(true);
      expect(command).toHaveBeenCalledOnce();
      expect(onChanged).toHaveBeenCalledOnce();
      expect(state.rows).toMatchObject([{ name: 'After', usageCount: 2 }]);
    });

    it.each(changes)('%s returns the failure, and changes nothing', async (_, command, change) => {
      const onChanged = vi.fn();
      const state = new LibraryState(onChanged);
      state.tab = tab;
      await state.load();
      command.mockRejectedValue(failure);

      expect(await change(state)).toMatchObject({ ok: false, error: { kind: 'database' } });
      expect(state.error).toBeNull();
      expect(onChanged).not.toHaveBeenCalled();
      expect(list).toHaveBeenCalledOnce();
    });
  });
});
