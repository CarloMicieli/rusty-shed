import { beforeEach, describe, expect, it, vi } from 'vitest';

const { commandMocks } = vi.hoisted(() => ({
  commandMocks: {
    getTrainFormations: vi.fn(),
    getTrainFormation: vi.fn(),
    createTrainFormation: vi.fn(),
    updateTrainFormation: vi.fn(),
    deleteTrainFormation: vi.fn(),
    addFormationElement: vi.fn(),
    removeFormationElement: vi.fn(),
    reorderFormationElements: vi.fn(),
    assignRollingStockToElement: vi.fn(),
    setTractionOverride: vi.fn(),
    getPrototypes: vi.fn(),
    createPrototype: vi.fn(),
    getFormationCategories: vi.fn(),
    createFormationCategory: vi.fn(),
    renameFormationCategory: vi.fn(),
    deleteFormationCategory: vi.fn(),
    getMissingModels: vi.fn(),
    addFormationSource: vi.fn(),
    updateFormationSource: vi.fn(),
    deleteFormationSource: vi.fn(),
    openFormationSource: vi.fn()
  }
}));

vi.mock('#lib/bindings.ts', () => ({
  commands: commandMocks
}));

import {
  addFormationElement,
  assignRollingStockToElement,
  createPrototype,
  createFormationCategory,
  addFormationSource,
  getMissingModels,
  deleteFormationCategory,
  deleteFormationSource,
  openFormationSource,
  updateFormationSource,
  renameFormationCategory,
  createTrainFormation,
  deleteTrainFormation,
  getFormationCategories,
  getPrototypes,
  getTrainFormation,
  getTrainFormations,
  removeFormationElement,
  reorderFormationElements,
  setTractionOverride,
  updateTrainFormation
} from '#lib/features/train-formations/services/formations.service.ts';

describe('formations.service', () => {
  beforeEach(() => {
    vi.clearAllMocks();
  });

  it('returns ok result for successful train formation calls', async () => {
    commandMocks.getTrainFormations.mockResolvedValueOnce([{ id: 'f-1' }]);
    commandMocks.getTrainFormation.mockResolvedValueOnce({ id: 'f-1' });
    commandMocks.createTrainFormation.mockResolvedValueOnce({ id: 'f-new' });
    commandMocks.updateTrainFormation.mockResolvedValueOnce({ id: 'f-1', name: 'Updated' });
    commandMocks.deleteTrainFormation.mockResolvedValueOnce(null);

    expect(await getTrainFormations()).toEqual({ ok: true, data: [{ id: 'f-1' }] });
    expect(await getTrainFormation('f-1')).toEqual({ ok: true, data: { id: 'f-1' } });
    expect(await createTrainFormation({} as never)).toEqual({ ok: true, data: { id: 'f-new' } });
    expect(await updateTrainFormation('f-1', {} as never)).toEqual({
      ok: true,
      data: { id: 'f-1', name: 'Updated' }
    });
    expect(await deleteTrainFormation('f-1')).toEqual({ ok: true, data: null });
  });

  it('returns ok result for successful formation element and prototype/category calls', async () => {
    commandMocks.addFormationElement.mockResolvedValueOnce({ id: 'el-1' });
    commandMocks.removeFormationElement.mockResolvedValueOnce(null);
    commandMocks.reorderFormationElements.mockResolvedValueOnce({ id: 'f-1', elements: [] });
    commandMocks.assignRollingStockToElement.mockResolvedValueOnce({ id: 'el-2' });
    commandMocks.setTractionOverride.mockResolvedValueOnce({ id: 'el-3' });
    commandMocks.getPrototypes.mockResolvedValueOnce([{ key: 'group' }]);
    commandMocks.createPrototype.mockResolvedValueOnce({ id: 'p-1' });
    commandMocks.getFormationCategories.mockResolvedValueOnce([{ id: 'cat-1' }]);
    commandMocks.createFormationCategory.mockResolvedValueOnce({ id: 'cat-2' });

    expect(await addFormationElement('f-1', {} as never)).toEqual({
      ok: true,
      data: { id: 'el-1' }
    });
    expect(await removeFormationElement('el-1')).toEqual({ ok: true, data: null });
    expect(await reorderFormationElements('f-1', {} as never)).toEqual({
      ok: true,
      data: { id: 'f-1', elements: [] }
    });
    expect(await assignRollingStockToElement('el-2', {} as never)).toEqual({
      ok: true,
      data: { id: 'el-2' }
    });
    expect(await setTractionOverride('el-3', {} as never)).toEqual({
      ok: true,
      data: { id: 'el-3' }
    });
    expect(await getPrototypes()).toEqual({ ok: true, data: [{ key: 'group' }] });
    expect(await createPrototype({} as never)).toEqual({ ok: true, data: { id: 'p-1' } });
    expect(await getFormationCategories()).toEqual({ ok: true, data: [{ id: 'cat-1' }] });
    expect(await createFormationCategory({} as never)).toEqual({ ok: true, data: { id: 'cat-2' } });

    commandMocks.getMissingModels.mockResolvedValueOnce([]);
    expect(await getMissingModels()).toEqual({ ok: true, data: [] });
    expect(commandMocks.getMissingModels).toHaveBeenCalledWith('en');

    const source = { title: 'Book', link: null, note: null };
    commandMocks.addFormationSource.mockResolvedValueOnce({ id: 's-1', ...source });
    commandMocks.updateFormationSource.mockResolvedValueOnce({ id: 's-1', ...source });
    commandMocks.deleteFormationSource.mockResolvedValueOnce(null);
    commandMocks.openFormationSource.mockResolvedValueOnce(null);
    expect((await addFormationSource('f-1', source)).ok).toBe(true);
    expect(commandMocks.addFormationSource).toHaveBeenCalledWith('f-1', source);
    expect((await updateFormationSource('s-1', source)).ok).toBe(true);
    expect(commandMocks.updateFormationSource).toHaveBeenCalledWith('s-1', source);
    expect(await deleteFormationSource('s-1')).toEqual({ ok: true, data: null });
    expect(await openFormationSource('s-1')).toEqual({ ok: true, data: null });

    commandMocks.renameFormationCategory.mockResolvedValueOnce({ id: 'cat-2' });
    commandMocks.deleteFormationCategory.mockResolvedValueOnce(null);
    expect(await renameFormationCategory('cat-2', { name: 'Night' })).toEqual({
      ok: true,
      data: { id: 'cat-2' }
    });
    expect(commandMocks.renameFormationCategory).toHaveBeenCalledWith('cat-2', { name: 'Night' });
    expect(await deleteFormationCategory('cat-2')).toEqual({ ok: true, data: null });
  });

  it('maps all command error variants into normalized safe errors', async () => {
    commandMocks.getTrainFormations.mockRejectedValueOnce({
      DatabaseError: { message: 'db down' }
    });
    commandMocks.getTrainFormation.mockRejectedValueOnce({
      NotFound: { message: 'missing formation' }
    });
    commandMocks.createTrainFormation.mockRejectedValueOnce({
      ValidationError: { name: 'required' }
    });
    commandMocks.updateTrainFormation.mockRejectedValueOnce({
      PermissionDenied: { message: 'forbidden' }
    });
    commandMocks.deleteTrainFormation.mockRejectedValueOnce({
      Conflict: { message: 'already used' }
    });
    commandMocks.addFormationElement.mockRejectedValueOnce({
      BusinessRule: { message: 'cannot add twice' }
    });
    commandMocks.removeFormationElement.mockRejectedValueOnce({
      Unknown: { message: 'unexpected backend error' }
    });

    expect(await getTrainFormations()).toEqual({
      ok: false,
      error: { kind: 'database', message: 'db down', retryable: true }
    });
    expect(await getTrainFormation('missing')).toEqual({
      ok: false,
      error: { kind: 'not_found', message: 'missing formation', retryable: false }
    });
    expect(await createTrainFormation({} as never)).toEqual({
      ok: false,
      error: {
        kind: 'validation',
        message: 'Validation failed',
        fields: { name: 'required' },
        retryable: false
      }
    });
    expect(await updateTrainFormation('f-1', {} as never)).toEqual({
      ok: false,
      error: { kind: 'permission_denied', message: 'forbidden', retryable: false }
    });
    expect(await deleteTrainFormation('f-1')).toEqual({
      ok: false,
      error: { kind: 'conflict', message: 'already used', retryable: false }
    });
    expect(await addFormationElement('f-1', {} as never)).toEqual({
      ok: false,
      error: { kind: 'business_rule', message: 'cannot add twice', retryable: false }
    });
    expect(await removeFormationElement('el-1')).toEqual({
      ok: false,
      error: { kind: 'unknown', message: 'unexpected backend error', retryable: false }
    });
  });

  it('handles non-object thrown values and unknown object shapes', async () => {
    commandMocks.getPrototypes.mockRejectedValueOnce('string failure');
    commandMocks.createPrototype.mockRejectedValueOnce(new Error('boom'));
    commandMocks.getFormationCategories.mockRejectedValueOnce({
      Unexpected: { message: 'ignored shape' }
    });

    expect(await getPrototypes()).toEqual({
      ok: false,
      error: { kind: 'unknown', message: 'string failure', retryable: false }
    });
    expect(await createPrototype({} as never)).toEqual({
      ok: false,
      error: { kind: 'unknown', message: 'boom', retryable: false }
    });
    expect(await getFormationCategories()).toEqual({
      ok: false,
      error: { kind: 'unknown', message: '[object Object]', retryable: false }
    });
  });
});
