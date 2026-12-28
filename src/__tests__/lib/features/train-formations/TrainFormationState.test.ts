import { beforeEach, describe, expect, it, vi } from 'vitest';

const commands = vi.hoisted(() => ({
  getTrainFormations: vi.fn(),
  getTrainFormation: vi.fn(),
  createTrainFormation: vi.fn(),
  updateTrainFormation: vi.fn(),
  deleteTrainFormation: vi.fn(),
  addFormationElement: vi.fn(),
  removeFormationElement: vi.fn(),
  reorderFormationElements: vi.fn(),
  getFormationCategories: vi.fn(),
  createFormationCategory: vi.fn(),
  renameFormationCategory: vi.fn(),
  deleteFormationCategory: vi.fn(),
  getMissingModels: vi.fn(),
  addFormationSource: vi.fn(),
  updateFormationSource: vi.fn(),
  deleteFormationSource: vi.fn(),
  openFormationSource: vi.fn(),
  getPrototypes: vi.fn(),
  createPrototype: vi.fn(),
  assignRollingStockToElement: vi.fn(),
  setTractionOverride: vi.fn(),
  getRailwayCompanies: vi.fn()
}));
vi.mock('#lib/bindings.ts', () => ({ commands }));

import { TrainFormationState } from '#lib/features/train-formations/TrainFormationState.svelte.ts';
import { makeCategory, makeDetail, makeElement, makePrototype, makeSummary } from './fixtures';

const values = {
  name: 'Rapido',
  category_id: null,
  epoch: 'IV',
  start_year: null,
  end_year: null,
  notes: null,
  route: { origin: null, destination: null, train_number: null }
} as const;

const failure = (message: string) => ({ ok: false, error: { message } });

/** A command that answers when the test says so */
function delayed<T>(command: ReturnType<typeof vi.fn>) {
  let answer = (_value: T) => {};
  command.mockImplementationOnce(() => new Promise<T>((resolve) => (answer = resolve)));
  return (value: T) => answer(value);
}

const first = makeElement({ id: 'first' });
const second = makeElement({ id: 'second', position_order: 1 });
const order = (state: TrainFormationState) => state.detail?.elements.map(({ id }) => id);

async function openState(elements = [first, second]) {
  commands.getTrainFormation.mockResolvedValue(makeDetail({ id: 'tee', elements }));
  const state = new TrainFormationState();
  await state.loadDetail('tee');
  return state;
}

describe('TrainFormationState', () => {
  beforeEach(() => {
    vi.resetAllMocks();
    vi.spyOn(console, 'error').mockImplementation(() => {});
  });

  it('starts with nothing loaded', () => {
    const state = new TrainFormationState();
    expect(state.summaries).toEqual([]);
    expect(state.hasLoaded).toBe(false);
    expect(state.detail).toBeNull();
    expect(state.categories).toEqual([]);
    expect(state.prototypes).toBeNull();
    expect(state.hasTraction).toBe(false);
  });

  describe('the list', () => {
    it('is loaded', async () => {
      commands.getTrainFormations.mockResolvedValue([makeSummary({ id: 'tee' })]);
      const state = new TrainFormationState();
      await state.load();
      expect(state.summaries.map(({ id }) => id)).toEqual(['tee']);
      expect(state.hasLoaded).toBe(true);
    });

    it('is not taken for an empty one when loading fails, until it works', async () => {
      commands.getTrainFormations.mockRejectedValueOnce(new Error('Load failed'));
      const state = new TrainFormationState();
      await state.load();
      expect(state.error).toMatchObject({ message: 'Load failed' });
      expect(state.hasLoaded).toBe(false);

      commands.getTrainFormations.mockResolvedValue([]);
      await state.load();
      expect(state.error).toBeNull();
      expect(state.hasLoaded).toBe(true);
    });

    it('ignores an answer that is out of date', async () => {
      const answerFirst = delayed(commands.getTrainFormations);
      const state = new TrainFormationState();
      const older = state.load();
      commands.getTrainFormations.mockResolvedValue([makeSummary({ id: 'new' })]);
      await state.load();
      answerFirst([makeSummary({ id: 'old' })]);
      await older;
      expect(state.summaries.map(({ id }) => id)).toEqual(['new']);
      expect(state.isLoading).toBe(false);
    });

    it('is loaded again after a formation is created', async () => {
      commands.getTrainFormations.mockResolvedValueOnce([]);
      const state = new TrainFormationState();
      await state.load();
      commands.createTrainFormation.mockResolvedValue({ id: 'new' });
      commands.getTrainFormations.mockResolvedValue([makeSummary({ id: 'new' })]);

      expect(await state.create(values)).toEqual({ ok: true, data: 'new' });
      expect(state.summaries).toHaveLength(1);
    });

    it('is loaded again after a formation is deleted', async () => {
      commands.getTrainFormations.mockResolvedValueOnce([makeSummary({ id: 'tee' })]);
      const state = await openState();
      await state.load();
      commands.deleteTrainFormation.mockResolvedValue(null);
      commands.getTrainFormations.mockResolvedValue([]);

      expect(await state.delete('tee')).toEqual({ ok: true, data: null });
      expect(state.summaries).toEqual([]);
      expect(state.detail).toBeNull();
    });
  });

  describe('the open formation', () => {
    it('knows whether something pulls it', async () => {
      const state = await openState([first]);
      expect(state.detail?.id).toBe('tee');
      expect(state.hasTraction).toBe(true);
    });

    it('ignores a slow answer about one that is no longer on screen', async () => {
      const answerFirst = delayed(commands.getTrainFormation);
      const state = new TrainFormationState();
      const older = state.loadDetail('first');
      commands.getTrainFormation.mockResolvedValue(makeDetail({ id: 'second' }));
      await state.loadDetail('second');
      answerFirst(makeDetail({ id: 'first' }));
      await older;
      expect(state.detail?.id).toBe('second');
    });

    it('stays on screen when refreshing it fails', async () => {
      const state = await openState();
      commands.getTrainFormation.mockRejectedValueOnce(new Error('Refresh failed'));
      await state.loadDetail('tee');
      expect(state.detail?.id).toBe('tee');
      expect(state.detailError).toMatchObject({ message: 'Refresh failed' });
      expect(state.isDetailMissing).toBe(false);
    });

    it('is missing when the backend does not have it', async () => {
      commands.getTrainFormation.mockRejectedValue({
        NotFound: { message: 'Detail missing', error_id: 'e1' }
      });
      const state = new TrainFormationState();
      await state.loadDetail('gone');
      expect(state.isDetailMissing).toBe(true);
      expect(state.detailError).toMatchObject({ message: 'Detail missing' });
    });

    it('is loaded again after it is updated, without the list that nobody shows', async () => {
      const state = await openState();
      commands.updateTrainFormation.mockResolvedValue({});
      commands.getTrainFormation.mockResolvedValue(makeDetail({ id: 'tee', name: 'Rapido' }));
      expect((await state.update('tee', values)).ok).toBe(true);
      expect(state.detail?.name).toBe('Rapido');
      expect(commands.getTrainFormations).not.toHaveBeenCalled();
    });

    it.each([
      [
        'a vehicle is added',
        commands.addFormationElement,
        (state: TrainFormationState) =>
          state.addElement('tee', { prototype_id: 'loco', owned_rolling_stock_id: null })
      ],
      [
        'a vehicle is removed',
        commands.removeFormationElement,
        (state: TrainFormationState) => state.removeElement('second')
      ],
      [
        'a model is assigned',
        commands.assignRollingStockToElement,
        (state: TrainFormationState) =>
          state.assignRollingStock('second', { owned_rolling_stock_id: 'owned' })
      ],
      [
        'the traction changes',
        commands.setTractionOverride,
        (state: TrainFormationState) => state.setTractionOverride('second', 1)
      ]
    ])('is loaded again after %s, but not when that is refused', async (_, command, change) => {
      const state = await openState();
      commands.getTrainFormation.mockClear();
      command.mockRejectedValueOnce(new Error('Refused'));
      expect(await change(state)).toMatchObject(failure('Refused'));
      expect(commands.getTrainFormation).not.toHaveBeenCalled();

      command.mockResolvedValue(null);
      commands.getTrainFormation.mockResolvedValue(makeDetail({ id: 'tee', elements: [second] }));
      expect((await change(state)).ok).toBe(true);
      expect(order(state)).toEqual(['second']);
    });
  });

  describe('moving a vehicle', () => {
    it('shows the new order before it is saved, and goes back when it is refused', async () => {
      const state = await openState();
      let refuse = (_error: Error) => {};
      commands.reorderFormationElements.mockImplementationOnce(
        () => new Promise((_, reject) => (refuse = reject))
      );
      const move = state.reorderElements('tee', [second, first]);
      expect(order(state)).toEqual(['second', 'first']);

      refuse(new Error('Save failed'));
      expect(await move).toMatchObject(failure('Save failed'));
      expect(order(state)).toEqual(['first', 'second']);
    });

    it('is not undone by an answer from before the move', async () => {
      const state = await openState();
      const answerOld = delayed(commands.getTrainFormation);
      const older = state.loadDetail('tee');
      const answerMove = delayed(commands.reorderFormationElements);
      const move = state.reorderElements('tee', [second, first]);

      answerOld(makeDetail({ id: 'tee', elements: [first, second] }));
      await older;
      expect(order(state)).toEqual(['second', 'first']);

      commands.getTrainFormation.mockResolvedValue(
        makeDetail({ id: 'tee', elements: [second, first] })
      );
      answerMove(null);
      await move;
      expect(order(state)).toEqual(['second', 'first']);
    });

    it('loads the order again only after the newest of two moves', async () => {
      const state = await openState();
      commands.getTrainFormation.mockClear();
      const answerFirst = delayed(commands.reorderFormationElements);
      const older = state.reorderElements('tee', [second, first]);
      const answerSecond = delayed(commands.reorderFormationElements);
      const newer = state.reorderElements('tee', [first, second]);

      answerFirst(null);
      await older;
      expect(commands.getTrainFormation).not.toHaveBeenCalled();
      expect(order(state)).toEqual(['first', 'second']);

      answerSecond(null);
      await newer;
      expect(commands.getTrainFormation).toHaveBeenCalledOnce();
    });
  });

  it('returns why a formation could not be created, updated or deleted', async () => {
    const state = new TrainFormationState();
    commands.createTrainFormation.mockRejectedValue(new Error('Name is required'));
    commands.updateTrainFormation.mockRejectedValue(new Error('Update rejected'));
    commands.deleteTrainFormation.mockRejectedValue(new Error('Delete failed'));

    expect(await state.create(values)).toMatchObject(failure('Name is required'));
    expect(await state.update('tee', values)).toMatchObject(failure('Update rejected'));
    expect(await state.delete('tee')).toMatchObject(failure('Delete failed'));
  });

  it('has a new category after it is created', async () => {
    commands.createFormationCategory.mockResolvedValue(makeCategory({ id: 'custom' }));
    commands.getFormationCategories.mockResolvedValue([makeCategory({ id: 'custom' })]);
    const state = new TrainFormationState();
    expect((await state.createCategory('Regional')).ok).toBe(true);
    expect(state.categories.map(({ id }) => id)).toEqual(['custom']);
  });

  it('shows a renamed category in the list, and drops a deleted one', async () => {
    commands.getTrainFormations.mockResolvedValue([]);
    commands.getFormationCategories.mockResolvedValue([]);
    commands.renameFormationCategory.mockResolvedValue(makeCategory({ id: 'custom' }));
    commands.deleteFormationCategory.mockResolvedValue(null);
    const state = new TrainFormationState();
    await state.load();

    expect((await state.renameCategory('custom', 'Night')).ok).toBe(true);
    expect(commands.getTrainFormations).toHaveBeenCalledTimes(2);
    expect((await state.deleteCategory('custom')).ok).toBe(true);
    expect(commands.getFormationCategories).toHaveBeenCalledTimes(2);

    commands.deleteFormationCategory.mockRejectedValue(new Error('In use'));
    expect(await state.deleteCategory('custom')).toMatchObject(failure('In use'));
    expect(commands.getFormationCategories).toHaveBeenCalledTimes(2);
  });

  it('keeps the newest missing models when the first answer arrives last', async () => {
    const state = new TrainFormationState();
    const answerFirst = delayed(commands.getMissingModels);
    const first = state.loadMissing();
    const newest = [{ prototypes: [makePrototype()], count: 2 }];
    commands.getMissingModels.mockResolvedValueOnce(newest);
    await state.loadMissing();
    answerFirst([]);
    await first;
    expect(state.missing).toEqual(newest);
    expect(state.isMissingLoading).toBe(false);

    commands.getMissingModels.mockRejectedValueOnce(new Error('No database'));
    await state.loadMissing();
    expect(state.missingError).toMatchObject({ message: 'No database' });
    expect(state.missing).toEqual(newest);
  });

  it('has no categories when they cannot be loaded', async () => {
    commands.getFormationCategories.mockRejectedValue(new Error('Categories failed'));
    const state = new TrainFormationState();
    await state.loadCategories();
    expect(state.categories).toEqual([]);
  });

  it('tells why the prototypes could not be loaded, and tries again', async () => {
    commands.getPrototypes.mockRejectedValueOnce(new Error('Search failed'));
    const state = new TrainFormationState();
    await state.loadPrototypes();
    expect(state.prototypes).toBeNull();
    expect(state.prototypesError).toMatchObject({ message: 'Search failed' });

    commands.getPrototypes.mockResolvedValue([makePrototype()]);
    await state.loadPrototypes();
    expect(state.prototypes).toHaveLength(1);
    expect(state.prototypesError).toBeNull();
  });

  it('returns why a prototype could not be created', async () => {
    commands.createPrototype.mockRejectedValue(new Error('Prototype invalid'));
    const args = {
      railwayCompanyId: 'trn:railway-company:fs',
      category: 'LOCOMOTIVE' as const,
      seriesCode: 'E.444',
      isMotorized: true,
      defaultIsDummy: false,
      texts: {}
    };
    expect(await new TrainFormationState().createPrototype(args)).toMatchObject(
      failure('Prototype invalid')
    );
  });
});
