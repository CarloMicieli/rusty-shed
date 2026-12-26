import { cleanup, render, screen } from '@testing-library/svelte';
import userEvent from '@testing-library/user-event';
import { beforeEach, describe, expect, it, vi } from 'vitest';
import RollingStockEntry from '#lib/features/collecting/components/RollingStockEntry.svelte';
import type { RollingStockFormEntry } from '#lib/features/collecting/types/AddModelFormTypes.ts';
import { emptyRollingStock } from '#lib/features/collecting/utils/catalogueMapper.ts';
import { getPrototypeLibrary } from '#lib/features/prototypes/index.ts';
import * as m from '#lib/paraglide/messages.js';
import { coach, e646, e656, makeLivery } from '../prototypes/fixtures';

const commands = vi.hoisted(() => ({ getPrototypes: vi.fn(), getLiveries: vi.fn() }));
vi.mock('#lib/bindings.ts', () => ({ commands }));
vi.mock('#lib/features/prototypes/PrototypeLibrary.svelte.ts', async (importOriginal) =>
  (await import('../../../mocks/prototype-library')).withPrototypeLibrary(importOriginal)
);

const livery = makeLivery();

function renderEntry(values: Partial<RollingStockFormEntry> = {}, errors = {}) {
  const entry = $state({ ...emptyRollingStock(), uid: 'uuid-1', ...values });
  const onRemove = vi.fn();
  render(RollingStockEntry, { entry, canRemove: true, onRemove, errors });
  return { entry, onRemove, user: userEvent.setup() };
}

const prototypeField = () => screen.getByLabelText(/^Prototype/);
const liveryField = () => screen.getByLabelText('Livery');

describe('RollingStockEntry', () => {
  beforeEach(async () => {
    cleanup();
    commands.getPrototypes.mockResolvedValue([e646, e656, coach]);
    commands.getLiveries.mockResolvedValue([livery]);
    await getPrototypeLibrary().load();
  });

  it('asks for the prototype first, as it tells which liveries there are', () => {
    renderEntry({}, { prototypeId: 'Choose a prototype!' });

    expect(prototypeField()).toHaveAccessibleDescription('Choose a prototype!');
    expect(liveryField()).toBeDisabled();
    expect(liveryField()).toHaveTextContent(m.liveries_choose_prototype_first());
  });

  it('finds a prototype by its nickname', async () => {
    const { user } = renderEntry();

    await user.click(prototypeField());
    await user.type(screen.getByRole('searchbox'), 'caim');
    expect(screen.queryByRole('button', { name: /E\.646/ })).toBeNull();
    await user.click(screen.getByRole('button', { name: /E\.656/ }));

    expect(prototypeField()).toHaveTextContent('FS · E.656 · Caimano');
    expect(liveryField()).toBeEnabled();
  });

  it('drops the livery of another company with the prototype', async () => {
    const { user } = renderEntry({ prototypeId: e646.id, liveryId: livery.id });
    expect(liveryField()).toHaveTextContent('Brown / isabella');

    await user.click(prototypeField());
    await user.click(screen.getByRole('button', { name: /E\.656/ }));
    expect(liveryField()).toHaveTextContent('Brown / isabella');

    await user.click(prototypeField());
    await user.click(screen.getByRole('button', { name: /Bm 235/ }));
    expect(liveryField()).toHaveTextContent(m.liveries_choose());
  });

  it('completes a vehicle that is not in the library', () => {
    renderEntry(
      {
        newPrototype: { railwayCompanyId: 'fs', seriesCode: 'E.428', series: null },
        category: 'LOCOMOTIVE',
        newLivery: 'Castano'
      },
      { type: 'Choose the type!' }
    );

    expect(prototypeField()).toHaveTextContent('E.428');
    expect(liveryField()).toHaveTextContent('Castano');
    expect(screen.getAllByText(m.rolling_stock_new_on_save())).toHaveLength(2);
    expect(screen.getByText('Choose the type!')).toBeInTheDocument();
  });

  it('removes the entry', async () => {
    const { user, onRemove } = renderEntry();

    await user.click(screen.getByRole('button', { name: m.add_model_remove_rolling_stock() }));
    expect(onRemove).toHaveBeenCalledOnce();
  });
});
