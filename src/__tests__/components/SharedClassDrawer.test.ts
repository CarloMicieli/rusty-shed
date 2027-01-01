import { cleanup, render, screen, waitFor } from '@testing-library/svelte';
import userEvent from '@testing-library/user-event';
import { beforeEach, describe, expect, it, vi } from 'vitest';
import { coach, e646, e656, makePrototype } from '../lib/features/prototypes/fixtures';

const commands = vi.hoisted(() => ({
  getPrototypes: vi.fn(),
  getLiveries: vi.fn(),
  getRailwayModelById: vi.fn(),
  updateRollingStockPrototype: vi.fn()
}));
vi.mock('#lib/features/prototypes/PrototypeLibrary.svelte.ts', async (importOriginal) =>
  (await import('../mocks/prototype-library')).withPrototypeLibrary(importOriginal)
);
vi.mock('#lib/bindings.ts', () => ({ commands }));

import SharedClassDrawer from '#lib/features/catalog/components/SharedClassDrawer.svelte';
import { RollingStockEditor } from '#lib/features/catalog/RollingStockEditor.svelte.ts';
import { getPrototypeLibrary } from '#lib/features/prototypes/index.ts';
import type { RailwayModel } from '#lib/types/railway-model.ts';

const dbCoach = makePrototype({ ...coach, id: 'trn:prototype:db-avmz', seriesCode: 'Avmz 111' });

/** A vehicle with a livery and a type of its own, both of which a new class can invalidate */
function vehicle(id: string, prototype = e646) {
  return {
    id,
    category: prototype.category,
    railway: { railwayCompanyId: prototype.railwayCompanyId },
    prototypeId: prototype.id,
    liveryId: 'livery-1',
    rollingStockType: prototype.rollingStockType,
    serviceLevel: prototype.serviceLevel,
    ownValues: { rollingStockType: null, serviceLevel: null, friendlyName: 'Own name' }
  };
}

async function renderDrawer(vehicles = [vehicle('unit-1'), vehicle('unit-2')]) {
  commands.getRailwayModelById.mockResolvedValue({ rollingStock: vehicles });
  const onModelUpdated = vi.fn();
  const editor = new RollingStockEditor(() => ({ id: 'model-1' }) as RailwayModel, onModelUpdated);
  const unitIds = vehicles.map(({ id }) => id);
  await editor.loadSpecs(unitIds);
  const onClose = vi.fn();
  render(SharedClassDrawer, { unitIds, editor, onClose });
  return { onClose, onModelUpdated, user: userEvent.setup() };
}

const picker = () => screen.getByLabelText(/^Prototype/);
const save = () => screen.getByRole('button', { name: 'Save' });

async function choose(user: ReturnType<typeof userEvent.setup>, name: RegExp) {
  await user.click(picker());
  await user.click(await screen.findByRole('button', { name }));
}

const changes = () => commands.updateRollingStockPrototype.mock.calls.map(([args]) => args);

describe('SharedClassDrawer', () => {
  beforeEach(async () => {
    cleanup();
    vi.clearAllMocks();
    vi.spyOn(console, 'error').mockImplementation(() => {});
    commands.updateRollingStockPrototype.mockResolvedValue(null);
    commands.getPrototypes.mockResolvedValue([e646, e656, dbCoach]);
    commands.getLiveries.mockResolvedValue([]);
    await getPrototypeLibrary().load();
  });

  it('gives every vehicle the class, and keeps what still fits it', async () => {
    const { onClose, onModelUpdated, user } = await renderDrawer();
    expect(picker()).toHaveTextContent('E.646');

    await choose(user, /E\.656/);
    await user.click(save());

    await waitFor(() => expect(onClose).toHaveBeenCalledOnce());
    // Same company and same kind of vehicle
    const kept = {
      railwayModelId: 'model-1',
      prototypeId: e656.id,
      liveryId: 'livery-1',
      rollingStockType: 'ELECTRIC_LOCOMOTIVE',
      serviceLevel: null,
      friendlyName: 'Own name'
    };
    expect(changes()).toEqual([
      { ...kept, rollingStockId: 'unit-1' },
      { ...kept, rollingStockId: 'unit-2' }
    ]);
    expect(onModelUpdated).toHaveBeenCalledOnce();
  });

  it('drops the livery and the type that belong to another company and category', async () => {
    const { onClose, user } = await renderDrawer([vehicle('unit-1')]);
    await choose(user, /Avmz 111/);
    await user.click(save());

    await waitFor(() => expect(onClose).toHaveBeenCalledOnce());
    expect(changes()).toEqual([
      expect.objectContaining({
        prototypeId: dbCoach.id,
        liveryId: null,
        rollingStockType: null,
        serviceLevel: null
      })
    ]);
  });

  it('asks for a class when the vehicles do not share one', async () => {
    const { onClose, user } = await renderDrawer([
      vehicle('unit-1', e646),
      vehicle('unit-2', e656)
    ]);
    expect(picker()).toHaveTextContent('Choose a prototype');

    await user.click(save());
    expect(picker()).toHaveAccessibleDescription('Choose a prototype');
    await waitFor(() => expect(picker()).toHaveFocus());
    expect(onClose).not.toHaveBeenCalled();
  });

  it('saves nothing when the class is still the same', async () => {
    const { onClose, user } = await renderDrawer();
    await user.click(save());
    await waitFor(() => expect(onClose).toHaveBeenCalledOnce());
    expect(changes()).toEqual([]);
  });

  it('stays open with the choice when saving fails, so that it can be repeated', async () => {
    commands.updateRollingStockPrototype.mockRejectedValueOnce(new Error('locked'));
    const { onClose, user } = await renderDrawer([vehicle('unit-1')]);
    await choose(user, /E\.656/);
    await user.click(save());

    expect(
      await screen.findByText('Failed to save. Your changes are preserved.')
    ).toBeInTheDocument();
    expect(onClose).not.toHaveBeenCalled();
    expect(picker()).toHaveTextContent('E.656');

    await user.click(save());
    await waitFor(() => expect(onClose).toHaveBeenCalledOnce());
  });
});
