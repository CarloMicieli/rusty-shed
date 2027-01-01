import { cleanup, render, screen, waitFor, within } from '@testing-library/svelte';
import userEvent, { type UserEvent } from '@testing-library/user-event';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';

const commands = vi.hoisted(() => ({
  getPrototypes: vi.fn(),
  getLiveries: vi.fn(),
  getRailwayCompanies: vi.fn(),
  createPrototype: vi.fn(),
  updatePrototype: vi.fn(),
  deletePrototype: vi.fn(),
  updateLivery: vi.fn()
}));
const toaster = vi.hoisted(() => ({ error: vi.fn() }));

vi.mock('#lib/features/prototypes/PrototypeLibrary.svelte.ts', async (importOriginal) =>
  (await import('../mocks/prototype-library')).withPrototypeLibrary(importOriginal)
);
vi.mock('#lib/bindings.ts', () => ({ commands }));
vi.mock('#lib/toaster.ts', () => ({ toaster }));

import { PrototypeLibrary, setPrototypeLibrary } from '#lib/features/prototypes/index.ts';
import * as m from '#lib/paraglide/messages.js';
import PrototypesPage from '../../routes/prototypes/+page.svelte';
import { coach, e646, e656, makeLivery, makePrototype } from '../lib/features/prototypes/fixtures';

const used = { ...e656, usageCount: 12 };
const custom = makePrototype({ id: 'custom', seriesCode: 'E.428', isCustom: true });
const livery = makeLivery();

async function open() {
  const user = userEvent.setup();
  render(PrototypesPage);
  await screen.findByRole('table');
  return user;
}

async function choose(user: UserEvent, filter: string, option: string) {
  const menu = screen
    .getAllByRole('button', { name: new RegExp(`^${filter}`) })
    .find((button) => !button.closest('table'));
  await user.click(menu!);
  await user.click(await screen.findByRole('checkbox', { name: option }));
  await user.keyboard('{Escape}');
}

const categoryChip = (name: string) =>
  within(screen.getByRole('group', { name: 'Category' })).getByRole('button', {
    name: new RegExp(`^${name}`)
  });

const names = () =>
  screen
    .queryAllByRole('rowheader')
    .map((cell) => within(cell).getByRole('button').querySelector('span.font-medium')?.textContent);

const row = (name: RegExp) => screen.getByRole('row', { name });

describe('routes/prototypes/+page.svelte', () => {
  beforeEach(() => {
    vi.clearAllMocks();
    vi.spyOn(console, 'error').mockImplementation(() => {});
    setPrototypeLibrary(new PrototypeLibrary());
    commands.getPrototypes.mockResolvedValue([e646, used, coach, custom]);
    commands.getLiveries.mockResolvedValue([livery]);
    commands.getRailwayCompanies.mockResolvedValue([
      { id: 'trn:railway-company:fs', name: 'FS', countryCode: 'IT' }
    ]);
  });

  afterEach(() => {
    cleanup();
    vi.restoreAllMocks();
  });

  it('lists the prototypes with how often they are used', async () => {
    await open();

    expect(row(/E\.646 · First series/)).toHaveTextContent('Not used');
    expect(row(/E\.656/)).toHaveTextContent('12 vehicles');
  });

  it('filters by text and category, and says when nothing is left', async () => {
    const user = await open();

    await user.click(categoryChip('Passenger Cars'));
    expect(screen.queryByText('E.656')).toBeNull();
    expect(screen.getByText('Bm 235')).toBeInTheDocument();

    await user.type(screen.getByRole('searchbox'), 'caimano');
    expect(screen.queryByRole('table')).toBeNull();
    await user.click(screen.getByRole('button', { name: m.collection_clear_filters() }));
    expect(screen.getByText('E.656')).toBeInTheDocument();
  });

  it('filters by the subcategories of the selected categories', async () => {
    const steam = makePrototype({
      id: 'steam',
      seriesCode: 'Gr. 740',
      rollingStockType: 'STEAM_LOCOMOTIVE'
    });
    commands.getPrototypes.mockResolvedValue([e646, coach, steam]);
    const user = await open();
    const offered = async () => {
      await user.click(screen.getByRole('button', { name: /^Subcategory/ }));
      const labels = (await screen.findAllByRole('checkbox')).map((option) =>
        option.closest('label')?.textContent?.trim()
      );
      await user.keyboard('{Escape}');
      return labels;
    };
    expect(await offered()).toEqual([
      'Steam locomotive',
      'Electric locomotive',
      'Compartment coach'
    ]);

    await user.click(categoryChip('Locomotives'));
    expect(await offered()).toEqual(['Steam locomotive', 'Electric locomotive']);
    await choose(user, 'Subcategory', 'Steam locomotive');
    expect(names()).toEqual(['Gr. 740']);
    expect(screen.getByText('Prototypes: 1')).toBeInTheDocument();
    // The chip tells how many there are in the whole category
    expect(categoryChip('Locomotives')).toHaveTextContent(/2$/);

    // Steam locomotives are not among the coaches, so that choice doesn't count
    await user.click(categoryChip('Locomotives'));
    await user.click(categoryChip('Passenger Cars'));
    expect(names()).toEqual(['Bm 235']);

    await user.click(screen.getByRole('button', { name: 'Clear all' }));
    expect(names()).toHaveLength(3);
    expect(categoryChip('Passenger Cars')).toHaveAttribute('aria-pressed', 'false');
  });

  it('filters by several companies, and keeps them in the other tab', async () => {
    const other = makePrototype({
      id: 'sbb',
      seriesCode: 'Re 460',
      railwayCompanyId: 'trn:railway-company:sbb',
      railwayCompanyName: 'SBB'
    });
    commands.getPrototypes.mockResolvedValue([e646, coach, other]);
    const user = await open();

    await choose(user, 'Companies', coach.railwayCompanyName);
    await choose(user, 'Companies', 'SBB');
    expect(names()).toEqual(['Bm 235', 'Re 460']);

    await user.click(screen.getByRole('button', { name: 'Remove SBB filter' }));
    expect(names()).toEqual(['Bm 235']);

    await user.click(screen.getByRole('tab', { name: m.prototypes_tab_liveries() }));
    expect(await screen.findByText(m.liveries_no_results())).toBeInTheDocument();
    expect(screen.queryByRole('group', { name: 'Category' })).toBeNull();
    expect(screen.queryByRole('button', { name: 'Subcategory' })).toBeNull();
    await user.click(screen.getByRole('button', { name: 'Clear all' }));
    expect(screen.getByText(livery.name)).toBeInTheDocument();
  });

  it('sorts by the header of a column, together with the search', async () => {
    const user = await open();
    const original = names();

    await user.click(screen.getByRole('button', { name: m.prototypes_usage() }));
    await user.click(screen.getByRole('button', { name: m.prototypes_usage() }));
    expect(screen.getByRole('columnheader', { name: m.prototypes_usage() })).toHaveAttribute(
      'aria-sort',
      'descending'
    );
    expect(names()[0]).toBe('E.656');

    await user.click(screen.getByRole('button', { name: m.prototypes_class() }));
    expect(names()).toEqual(['Bm 235', 'E.428', 'E.646 · First series', 'E.656']);
    expect(names()).not.toEqual(original);

    await user.type(screen.getByRole('searchbox'), 'e.6');
    expect(names()).toEqual(['E.646 · First series', 'E.656']);
  });

  it('edits the names in every language, not the company of a prototype in use', async () => {
    commands.updatePrototype.mockResolvedValue(used);
    const user = await open();

    await user.click(screen.getByText('E.656'));
    const dialog = await screen.findByRole('dialog');
    expect(within(dialog).getByLabelText(/Railway company/)).toBeDisabled();
    await user.type(within(dialog).getByLabelText('Nickname: German'), 'Kaiman');
    await user.click(within(dialog).getByRole('button', { name: 'Save' }));

    await waitFor(() => expect(screen.queryByRole('dialog')).toBeNull());
    expect(commands.updatePrototype).toHaveBeenCalledExactlyOnceWith(
      used.id,
      expect.objectContaining({
        seriesCode: 'E.656',
        rollingStockType: 'ELECTRIC_LOCOMOTIVE',
        texts: expect.objectContaining({
          friendlyName: { en: null, it: null, de: 'Kaiman', fr: null }
        })
      }),
      'en'
    );
    expect(commands.getPrototypes).toHaveBeenCalledTimes(2);
  });

  it('shows the symbol of each prototype', async () => {
    await open();

    const symbol = (name: RegExp) => row(name).querySelector('img');
    expect(symbol(/E\.646/)).toHaveAttribute('data-symbol', 'prototypes/fs-e646-1');
    expect(symbol(/Bm 235/)).toHaveAttribute('data-symbol', 'generic/compartment-coach');
  });

  it('previews a prototype in the liveries of its company, without changing it', async () => {
    const unknown = makeLivery({ id: 'trn:livery:fs-mine', name: 'Mine' });
    commands.getLiveries.mockResolvedValue([livery, unknown]);
    const user = await open();
    await user.click(screen.getByText('E.646 · First series'));
    const dialog = await screen.findByRole('dialog');

    const preview = await within(dialog).findByLabelText(m.prototypes_preview_livery());
    expect(preview).toHaveTextContent(m.prototypes_preview_usual_colours());
    await user.click(preview);
    expect(screen.queryByRole('option', { name: 'Mine' })).toBeNull();
    await user.click(await screen.findByRole('option', { name: livery.name }));
    expect(dialog.querySelector('svg[data-symbol]')).toHaveAttribute(
      'style',
      expect.stringContaining('--symbol-body')
    );

    // Nothing to save, so it closes without asking
    await user.click(within(dialog).getByRole('button', { name: 'Cancel' }));
    await waitFor(() => expect(screen.queryByRole('dialog')).toBeNull());
    expect(commands.updatePrototype).not.toHaveBeenCalled();
  });

  it('has no liveries to preview for a symbol that stands for any vehicle', async () => {
    commands.getLiveries.mockResolvedValue([
      makeLivery({ railwayCompanyId: coach.railwayCompanyId })
    ]);
    const user = await open();
    await user.click(screen.getByText('Bm 235'));
    const dialog = await screen.findByRole('dialog');

    await waitFor(() => expect(dialog.querySelector('svg[data-symbol]')).not.toBeNull());
    expect(within(dialog).queryByLabelText(m.prototypes_preview_livery())).toBeNull();
  });

  it('offers the families that the company has in the category', async () => {
    const sixth = { ...e656, id: 'sixth', seriesCode: 'E.656 VI', familyCode: 'E.656' };
    const other = { ...coach, familyCode: 'Silberlinge' };
    commands.getPrototypes.mockResolvedValue([used, sixth, other]);
    commands.updatePrototype.mockResolvedValue(used);
    const user = await open();

    await user.click(screen.getByText('E.656', { selector: 'button span' }));
    const dialog = await screen.findByRole('dialog');
    const known = within(dialog).getByRole('group', { name: m.prototypes_family_known() });
    expect(within(known).getAllByRole('button')).toHaveLength(1);
    await user.click(within(known).getByRole('button', { name: 'E.656' }));
    expect(within(dialog).getByLabelText('Family')).toHaveValue('E.656');
    await user.click(within(dialog).getByRole('button', { name: 'Save' }));

    await waitFor(() =>
      expect(commands.updatePrototype).toHaveBeenCalledExactlyOnceWith(
        used.id,
        expect.objectContaining({ familyCode: 'E.656' }),
        'en'
      )
    );
  });

  it('keeps the form open when the class is taken', async () => {
    commands.updatePrototype.mockRejectedValue({ Conflict: { message: 'taken' } });
    const user = await open();

    await user.click(screen.getByText('E.656'));
    await user.click(await screen.findByRole('button', { name: 'Save' }));

    expect(await screen.findByText(m.prototypes_error_duplicate())).toBeInTheDocument();
    expect(screen.getByLabelText(/^Class/)).toHaveValue('E.656');
  });

  it('explains what a new prototype still needs', async () => {
    const user = await open();

    await user.click(screen.getByRole('button', { name: m.prototypes_add() }));
    await user.click(await screen.findByRole('button', { name: 'Save' }));

    expect(screen.getByText(m.prototypes_validation_class())).toBeInTheDocument();
    expect(screen.getByText(m.add_model_validation_rs_category())).toBeInTheDocument();
    expect(commands.createPrototype).not.toHaveBeenCalled();
  });

  it('deletes only what the user added and nothing uses', async () => {
    commands.deletePrototype.mockResolvedValue(null);
    const user = await open();

    await user.click(within(row(/E\.656/)).getByRole('button', { name: /Actions/ }));
    expect(screen.getByRole('menuitem', { name: 'Edit' })).toBeInTheDocument();
    expect(screen.queryByRole('menuitem', { name: 'Delete' })).toBeNull();
    await user.keyboard('{Escape}');

    await user.click(within(row(/E\.428/)).getByRole('button', { name: /Actions/ }));
    await user.click(screen.getByRole('menuitem', { name: 'Delete' }));
    await user.click(await screen.findByRole('button', { name: 'Delete' }));
    await waitFor(() => expect(commands.deletePrototype).toHaveBeenCalledWith('custom'));
  });

  it('renames a livery in one language and keeps the others', async () => {
    commands.updateLivery.mockResolvedValue(livery);
    const user = await open();

    await user.click(screen.getByRole('tab', { name: m.prototypes_tab_liveries() }));
    await user.click(await screen.findByText('Brown / isabella'));
    await user.type(await screen.findByLabelText('Names: French'), 'Brun / isabelle');
    await user.click(screen.getByRole('button', { name: 'Save' }));

    await waitFor(() =>
      expect(commands.updateLivery).toHaveBeenCalledWith(
        livery.id,
        { en: 'Brown / isabella', it: 'Castano / isabella', de: null, fr: 'Brun / isabelle' },
        'en'
      )
    );
  });

  it('offers to try again when loading fails', async () => {
    commands.getPrototypes.mockRejectedValueOnce(new Error('boom'));
    render(PrototypesPage);

    expect(await screen.findByRole('alert')).toHaveTextContent(m.prototypes_error_load());
    await userEvent.click(screen.getByRole('button', { name: m.maintenance_error_retry() }));
    expect(await screen.findByRole('table')).toBeInTheDocument();
  });
});
