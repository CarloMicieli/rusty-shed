import { beforeEach, describe, expect, it, vi } from 'vitest';

const commandMocks = vi.hoisted(() => ({
  getRailwayModelById: vi.fn(),
  updateRollingStockIdentification: vi.fn(),
  updateRollingStockDcc: vi.fn(),
  updateRollingStockSpecifications: vi.fn(),
  updateRollingStockPrototype: vi.fn(),
  deleteRollingStock: vi.fn()
}));

vi.mock('#lib/bindings.ts', () => ({ commands: commandMocks }));
vi.mock('#lib/paraglide/runtime.js', async (importOriginal) => ({
  ...(await importOriginal<object>()),
  getLocale: () => 'en'
}));

import { RollingStockEditor } from '#lib/features/catalog/RollingStockEditor.svelte.ts';
import { InvalidInputError } from '#lib/utils/user-input.ts';
import type { RailwayModel, RollingStock } from '#lib/types/railway-model.ts';

function makeModel(): RailwayModel {
  return {
    id: 'model-1',
    manufacturer_id: 'trn:manufacturer:acme',
    manufacturer: 'Roco',
    product_code: '12345',
    scale: 'H0',
    era: 'VI',
    power_method: 'DC',
    category: 'Locomotive',
    delivery_date: null,
    description: null,
    descriptionLang: 'en',
    details: null,
    detailsLang: null,
    status: 'InCollection',
    rolling_stock: [makeRollingStock()]
  };
}

function makeRollingStock(): RollingStock {
  return {
    id: 'unit-1',
    ownedRollingStockId: 'owned-1',
    currentCouplerId: null,
    railway_model_id: 1,
    railway_company: 'FS',
    country_code: 'IT',
    series_code: 'E656',
    series_name: 'E656',
    rolling_stock_type: 'LOCOMOTIVE',
    category: 'LOCOMOTIVE',
    subcategory: 'ELECTRIC',
    road_number: 'E656 001',
    depot: 'Milano',
    livery: 'Green',
    length_mm: 220,
    control_type: 'DCC',
    dcc_interface: 'NEM652',
    coupling_type: null,
    close_couplers: true,
    digital_shunting: false
  };
}

function makeView(overrides: Record<string, unknown> = {}) {
  return {
    id: 'unit-1',
    category: 'LOCOMOTIVE',
    railway: { railwayCompanyId: 'trn:railway-company:fs', display: 'FS', countryCode: 'IT' },
    prototypeId: 'trn:prototype:fs-e656',
    seriesCode: 'E.656',
    series: null,
    liveryId: null,
    livery: null,
    rollingStockType: 'ELECTRIC_LOCOMOTIVE',
    serviceLevel: null,
    friendlyName: 'Caimano',
    ownValues: { rollingStockType: null, serviceLevel: null, friendlyName: null },
    roadNumber: '001',
    depot: 'Milano',
    dccInterface: 'NEM_652',
    control: 'DCC_READY',
    isDummy: false,
    ...overrides
  };
}

describe('RollingStockEditor', () => {
  beforeEach(() => {
    vi.clearAllMocks();
  });

  it('loads and caches a matching locomotive form, including technical specifications', async () => {
    commandMocks.getRailwayModelById.mockResolvedValue({
      rollingStock: [
        makeView({
          technicalSpecifications: {
            flywheel_fitted: 'YES',
            sprung_buffers: 'NO',
            body_shell: 'METAL_DIE_CAST',
            coupling: { socket: 'NEM_652', close_couplers: 'YES', digital_shunting: 'NO' }
          }
        })
      ]
    });

    const onModelUpdated = vi.fn();
    const editor = new RollingStockEditor(makeModel, onModelUpdated);

    await editor.loadSpec('unit-1');
    await editor.loadSpec('unit-1');

    expect(commandMocks.getRailwayModelById).toHaveBeenCalledTimes(1);
    expect(editor.formState.get('unit-1')).toMatchObject({
      category: 'LOCOMOTIVE',
      subcategory: 'ELECTRIC_LOCOMOTIVE',
      flywheelFitted: true,
      sprungBuffers: false,
      closeCouplers: true,
      digitalShunting: false,
      isDummy: false
    });
  });

  it('maps passenger car specific fields including service level', async () => {
    commandMocks.getRailwayModelById.mockResolvedValue({
      rollingStock: [
        makeView({
          id: 'unit-passenger',
          category: 'PASSENGER_CAR',
          rollingStockType: 'OPEN_COACH',
          serviceLevel: 'FIRST',
          technicalSpecifications: { coupling: { socket: 'NEM_362', close_couplers: null } }
        })
      ]
    });

    const editor = new RollingStockEditor(makeModel, vi.fn());
    await editor.loadSpec('unit-passenger');

    expect(editor.formState.get('unit-passenger')).toMatchObject({
      category: 'PASSENGER_CAR',
      subcategory: 'OPEN_COACH',
      serviceLevel: 'FIRST',
      closeCouplers: null,
      digitalShunting: null
    });
  });

  it('uses an empty form when the model or unit is missing', async () => {
    commandMocks.getRailwayModelById.mockResolvedValueOnce(null).mockResolvedValueOnce({
      rollingStock: []
    });
    const editor = new RollingStockEditor(makeModel, vi.fn());

    await editor.loadSpec('missing-1');
    expect(editor.formState.get('missing-1')).toMatchObject({
      prototypeId: '',
      roadNumber: '',
      category: null
    });

    await editor.reloadSpec('missing-1');
    expect(editor.formState.get('missing-1')).toMatchObject({
      prototypeId: '',
      roadNumber: '',
      category: null
    });
  });

  it('leaves a vehicle without a form when loading fails, as saving an empty one would clear it', async () => {
    commandMocks.getRailwayModelById.mockRejectedValue(new Error('Backend unavailable'));
    const editor = new RollingStockEditor(makeModel, vi.fn());

    await editor.loadSpec('unit-1');

    expect(editor.loadFailed).toBe(true);
    expect(editor.specLoaded.has('unit-1')).toBe(false);
    await editor.saveSpec('unit-1', 'control', 'DCC_SOUND');
    await editor.saveLength('unit-1', '210');
    expect(commandMocks.updateRollingStockSpecifications).not.toHaveBeenCalled();
    expect(commandMocks.updateRollingStockDcc).not.toHaveBeenCalled();

    commandMocks.getRailwayModelById.mockResolvedValue({ rollingStock: [makeView()] });
    await editor.loadSpecs(['unit-1']);
    expect(editor.loadFailed).toBe(false);
    expect(editor.formState.get('unit-1')).toMatchObject({ control: 'DCC_READY' });
  });

  it('updates identification fields and refreshes the model', async () => {
    commandMocks.updateRollingStockIdentification.mockResolvedValue(undefined);
    const onModelUpdated = vi.fn().mockResolvedValue(undefined);
    commandMocks.getRailwayModelById.mockResolvedValue({ rollingStock: [makeView()] });
    const editor = new RollingStockEditor(makeModel, onModelUpdated);
    await editor.loadSpec('unit-1');

    await editor.saveIdentification('unit-1', 'roadNumber', '002', makeRollingStock());

    expect(commandMocks.updateRollingStockIdentification).toHaveBeenCalledWith({
      railwayModelId: 'model-1',
      rollingStockId: 'unit-1',
      roadNumber: '002',
      depot: 'Milano'
    });
    expect(editor.formState.get('unit-1')).toMatchObject({
      roadNumber: '002',
      depot: 'Milano'
    });
    expect(onModelUpdated).toHaveBeenCalledTimes(1);
  });

  it('does not bring the old number back with a load that started before the change', async () => {
    const slow = Promise.withResolvers<unknown>();
    commandMocks.getRailwayModelById
      .mockReturnValueOnce(slow.promise)
      .mockResolvedValue({ rollingStock: [makeView({ roadNumber: '002' })] });
    commandMocks.updateRollingStockIdentification.mockResolvedValue(null);
    const editor = new RollingStockEditor(makeModel, vi.fn());

    const firstLoad = editor.loadSpec('unit-1');
    await editor.saveIdentification('unit-1', 'roadNumber', '002', makeRollingStock());
    slow.resolve({ rollingStock: [makeView()] });
    await firstLoad;

    expect(editor.formState.get('unit-1')).toMatchObject({
      roadNumber: '002',
      control: 'DCC_READY'
    });
  });

  it('clears an empty length and refuses what is not one', async () => {
    commandMocks.updateRollingStockDcc.mockResolvedValue(undefined);
    const onModelUpdated = vi.fn();
    const editor = new RollingStockEditor(makeModel, onModelUpdated);

    commandMocks.getRailwayModelById.mockResolvedValue({ rollingStock: [makeView()] });
    await editor.loadSpec('unit-1');

    await editor.saveLength('unit-1', '  ');
    await editor.saveLength('unit-1', '210,5');
    for (const text of ['not-a-number', '0', '-3']) {
      await expect(editor.saveLength('unit-1', text)).rejects.toThrow(InvalidInputError);
    }

    expect(commandMocks.updateRollingStockDcc).toHaveBeenCalledTimes(2);
    expect(commandMocks.updateRollingStockDcc).toHaveBeenNthCalledWith(
      1,
      expect.objectContaining({ lengthMillimeters: null, lengthInches: null })
    );
    expect(commandMocks.updateRollingStockDcc).toHaveBeenNthCalledWith(
      2,
      expect.objectContaining({ lengthMillimeters: 210.5, control: 'DCC_READY' })
    );
  });

  it('updates boolean specifications and refreshes the model', async () => {
    commandMocks.updateRollingStockSpecifications.mockResolvedValue(undefined);
    const onModelUpdated = vi.fn().mockResolvedValue(undefined);
    const editor = new RollingStockEditor(makeModel, onModelUpdated);
    commandMocks.getRailwayModelById.mockResolvedValue({ rollingStock: [makeView()] });
    await editor.loadSpec('unit-1');

    await editor.saveSpec('unit-1', 'closeCouplers', false);

    expect(editor.formState.get('unit-1')?.closeCouplers).toBe(false);
    expect(commandMocks.updateRollingStockSpecifications).toHaveBeenCalledWith(
      expect.objectContaining({
        railwayModelId: 'model-1',
        rollingStockId: 'unit-1',
        closeCouplers: false
      })
    );
    expect(onModelUpdated).toHaveBeenCalledTimes(1);
  });

  it('does not call updateRollingStockSpecifications when saving bool spec without loaded form', async () => {
    const editor = new RollingStockEditor(makeModel, vi.fn());

    await editor.saveSpec('unknown-unit', 'digitalShunting', true);

    expect(commandMocks.updateRollingStockSpecifications).not.toHaveBeenCalled();
  });

  it('saves arbitrary specification field and refreshes model', async () => {
    commandMocks.getRailwayModelById.mockResolvedValueOnce({
      rollingStock: [makeView({ technicalSpecifications: { minimum_radius: '420.5' } })]
    });
    commandMocks.updateRollingStockSpecifications.mockResolvedValue(undefined);
    const onModelUpdated = vi.fn();
    const editor = new RollingStockEditor(makeModel, onModelUpdated);

    await editor.loadSpec('unit-1');
    await editor.saveSpec('unit-1', 'bodyShell', 'Plastic');

    expect(commandMocks.updateRollingStockSpecifications).toHaveBeenCalledWith(
      expect.objectContaining({
        rollingStockId: 'unit-1',
        bodyShell: 'Plastic',
        minimumRadius: 420.5
      })
    );
    expect(onModelUpdated).toHaveBeenCalledTimes(1);
  });

  it('skips saveSpec when form is not loaded', async () => {
    const editor = new RollingStockEditor(makeModel, vi.fn());

    await editor.saveSpec('missing-unit', 'bodyShell', 'Plastic');

    expect(commandMocks.updateRollingStockSpecifications).not.toHaveBeenCalled();
  });

  it('keeps the other values of the vehicle when one differs from the prototype', async () => {
    const own = { rollingStockType: null, serviceLevel: null, friendlyName: 'Pirata' };
    commandMocks.getRailwayModelById
      .mockResolvedValueOnce({ rollingStock: [makeView({ liveryId: 'green', ownValues: own })] })
      .mockResolvedValueOnce({ rollingStock: [makeView({ liveryId: 'red', ownValues: own })] });
    commandMocks.updateRollingStockPrototype.mockResolvedValue(null);
    const onModelUpdated = vi.fn();
    const editor = new RollingStockEditor(makeModel, onModelUpdated);
    await editor.loadSpec('unit-1');

    await editor.savePrototypeChanges('unit-1', { liveryId: 'red' });

    expect(commandMocks.updateRollingStockPrototype).toHaveBeenCalledWith({
      railwayModelId: 'model-1',
      rollingStockId: 'unit-1',
      prototypeId: 'trn:prototype:fs-e656',
      liveryId: 'red',
      rollingStockType: null,
      serviceLevel: null,
      friendlyName: 'Pirata'
    });
    // What is shown comes from the backend, which knows what the prototype has
    expect(editor.formState.get('unit-1')?.liveryId).toBe('red');
    expect(onModelUpdated).toHaveBeenCalledOnce();
  });

  it('does not change the prototype of a vehicle that could not be loaded', async () => {
    commandMocks.getRailwayModelById.mockResolvedValue(null);
    const editor = new RollingStockEditor(makeModel, vi.fn());
    await editor.loadSpec('unit-1');

    await editor.savePrototypeChanges('unit-1', { rollingStockType: 'STEAM_LOCOMOTIVE' });

    expect(commandMocks.updateRollingStockPrototype).not.toHaveBeenCalled();
  });

  describe('changing several vehicles', () => {
    async function loadTwo(onModelUpdated: () => void) {
      commandMocks.getRailwayModelById.mockResolvedValue({
        rollingStock: [makeView(), makeView({ id: 'unit-2', control: 'DCC_SOUND' })]
      });
      const editor = new RollingStockEditor(makeModel, onModelUpdated);
      await editor.loadSpecs(['unit-1', 'unit-2']);
      expect(commandMocks.getRailwayModelById).toHaveBeenCalledTimes(1);
      return editor;
    }

    it('keeps what each has of its own, and refreshes the model once', async () => {
      commandMocks.updateRollingStockSpecifications.mockResolvedValue(null);
      const onModelUpdated = vi.fn();
      const editor = await loadTwo(onModelUpdated);

      await editor.saveSpec(['unit-1', 'unit-2'], 'minimumRadius', '360');

      const calls = commandMocks.updateRollingStockSpecifications.mock.calls.map(([args]) => args);
      expect(calls).toMatchObject([
        { rollingStockId: 'unit-1', minimumRadius: 360, control: 'DCC_READY' },
        { rollingStockId: 'unit-2', minimumRadius: 360, control: 'DCC_SOUND' }
      ]);
      expect(onModelUpdated).toHaveBeenCalledOnce();
    });

    it('reports a failure midway, and shows what was saved before it', async () => {
      commandMocks.updateRollingStockSpecifications
        .mockResolvedValueOnce(null)
        .mockRejectedValueOnce(new Error('Locked'));
      const onModelUpdated = vi.fn();
      const editor = await loadTwo(onModelUpdated);

      const result = await editor.saveSpec(['unit-1', 'unit-2'], 'minimumRadius', '360');

      expect(result).toMatchObject({ ok: false, error: { message: 'Locked' } });

      expect(editor.formState.get('unit-1')?.minimumRadius).toBe('360');
      expect(editor.formState.get('unit-2')?.minimumRadius).toBe('');
      expect(onModelUpdated).toHaveBeenCalledOnce();
    });
  });

  it('deletes a unit and refreshes the model', async () => {
    commandMocks.deleteRollingStock.mockResolvedValue(undefined);
    const onModelUpdated = vi.fn();
    const editor = new RollingStockEditor(makeModel, onModelUpdated);

    await editor.deleteUnit('unit-1');

    expect(commandMocks.deleteRollingStock).toHaveBeenCalledWith({
      railwayModelId: 'model-1',
      rollingStockId: 'unit-1'
    });
    expect(onModelUpdated).toHaveBeenCalledTimes(1);
  });
});
