import { cleanup, fireEvent, render, screen, waitFor, within } from '@testing-library/svelte';
import { beforeEach, describe, expect, it, vi } from 'vitest';
import type { RailwayModel, RollingStock } from '#lib/types/railway-model.ts';

const commands = vi.hoisted(() => ({
  getRailwayModelById: vi.fn(),
  getCouplerTypes: vi.fn().mockResolvedValue([]),
  getPrototypes: vi.fn().mockResolvedValue([]),
  getLiveries: vi.fn().mockResolvedValue([]),
  getDigitalRollingStocks: vi.fn().mockResolvedValue([]),
  deleteRollingStock: vi.fn().mockResolvedValue(null),
  updateRailwayModelClassification: vi.fn().mockResolvedValue(null),
  updateRailwayModelDeliveryDate: vi.fn().mockResolvedValue(null),
  updateRailwayModelTotalLength: vi.fn().mockResolvedValue(null),
  updateRailwayModelText: vi.fn().mockResolvedValue(null),
  updateRollingStockDcc: vi.fn().mockResolvedValue(null),
  updateRollingStockIdentification: vi.fn().mockResolvedValue(null),
  updateRollingStockPrototype: vi.fn().mockResolvedValue(null),
  updateRollingStockSpecifications: vi.fn().mockResolvedValue(null)
}));
const toaster = vi.hoisted(() => ({
  error: vi.fn(),
  success: vi.fn(),
  loading: vi.fn(),
  dismiss: vi.fn()
}));
vi.mock('#lib/features/prototypes/PrototypeLibrary.svelte.ts', async (importOriginal) =>
  (await import('../../../mocks/prototype-library')).withPrototypeLibrary(importOriginal)
);
vi.mock('#lib/bindings.ts', () => ({ commands }));
vi.mock('#lib/toaster.ts', () => ({ toaster }));
vi.mock('@tauri-apps/api/event', () => ({ listen: vi.fn(() => Promise.resolve(() => {})) }));

import RailwayModelCard from '#lib/features/catalog/components/RailwayModelCard.svelte';
import { settingsState } from '#lib/state/settings.svelte.ts';
import { getPrototypeLibrary } from '#lib/features/prototypes/index.ts';
import { makeLivery } from '../prototypes/fixtures';

function makeUnit(overrides: Partial<RollingStock> = {}): RollingStock {
  return {
    id: 'rs-1',
    ownedRollingStockId: 'owned-1',
    currentCouplerId: null,
    railway_model_id: 0,
    railway_company: 'FS',
    country_code: 'IT',
    series_code: 'E.444',
    series_name: 'II serie',
    rolling_stock_type: 'Locomotive',
    category: 'LOCOMOTIVE',
    subcategory: 'ELECTRIC_LOCOMOTIVE',
    road_number: 'E.444.005',
    depot: null,
    livery: null,
    length_mm: 195,
    control_type: 'DCC_SOUND',
    dcc_interface: 'MTC_21',
    coupling_type: null,
    close_couplers: true,
    digital_shunting: null,
    ...overrides
  };
}

const coach = (id: string, overrides: Partial<RollingStock> = {}) =>
  makeUnit({
    id,
    category: 'PASSENGER_CAR',
    subcategory: 'COMPARTMENT_COACH',
    series_code: 'Gran Confort',
    series_name: null,
    service_level: 'FIRST',
    road_number: `61 83 ${id}`,
    control_type: null,
    dcc_interface: null,
    close_couplers: null,
    length_mm: 303,
    ...overrides
  });

function makeModel(rolling_stock: RollingStock[], overrides: Partial<RailwayModel> = {}) {
  return {
    id: 'trn:railway-model:acme:1',
    manufacturer: 'A.C.M.E.',
    product_code: '1',
    scale: 'H0',
    era: 'IV',
    power_method: 'DC',
    category: 'LOCOMOTIVES',
    delivery_date: null,
    description: 'A model',
    descriptionLang: 'en',
    details: null,
    detailsLang: null,
    image_path: null,
    status: 'InCollection',
    rolling_stock,
    ...overrides
  } as RailwayModel;
}

function toView(unit: RollingStock) {
  return {
    id: unit.id,
    category: unit.category,
    railway: { railwayCompanyId: 'trn:railway-company:fs', display: 'FS', countryCode: 'IT' },
    prototypeId: 'trn:prototype:fs-e444',
    liveryId: null,
    rollingStockType: unit.subcategory,
    serviceLevel: unit.service_level ?? null,
    ownValues: { rollingStockType: null, serviceLevel: null, friendlyName: null },
    roadNumber: unit.road_number,
    depot: unit.depot,
    dccInterface: unit.dcc_interface,
    control: unit.control_type,
    isDummy: false
  };
}

/** Renders an editable page once the vehicles can be edited */
async function show(model: RailwayModel) {
  commands.getRailwayModelById.mockResolvedValue({
    rollingStock: model.rolling_stock.map(toView)
  });
  const onModelUpdated = vi.fn();
  render(RailwayModelCard, { props: { model, editable: true, onModelUpdated } });
  await waitFor(() =>
    expect(within(tile('minimumRadius')).getByRole('button')).toBeInTheDocument()
  );
  return onModelUpdated;
}

const tile = (id: string) => screen.getByTestId(`spec-${id}`);

async function type(container: HTMLElement, text: string) {
  await fireEvent.click(within(container).getByRole('button'));
  const input = within(container).getByRole('textbox');
  await fireEvent.input(input, { target: { value: text } });
  await fireEvent.keyDown(input, { key: 'Enter' });
}

describe('the page of a model', () => {
  beforeEach(async () => {
    cleanup();
    vi.clearAllMocks();
    settingsState.settings.measureUnit = 'Metric';
    const liveries = [
      makeLivery(),
      makeLivery({ id: 'db-red', railwayCompanyId: 'db', name: 'Purpurrot' })
    ];
    commands.getLiveries.mockResolvedValue(liveries);
    commands.getPrototypes.mockResolvedValue([]);
    await getPrototypeLibrary().load();
  });

  describe('specification tiles', () => {
    it('name and explain every value', async () => {
      await show(makeModel([makeUnit()], { delivery_date: '2027/Q2' }));

      expect(tile('power')).toHaveTextContent('=');
      expect(within(tile('power')).getByRole('button')).toHaveAccessibleName('Power Method: DC');
      expect(within(tile('power')).getByRole('button')).toHaveAccessibleDescription(
        /electrical system/
      );
      expect(within(tile('control')).getByRole('button')).toHaveAccessibleName(
        'Control Type: DCC Sound'
      );
      expect(within(tile('deliveryDate')).getByRole('button')).toHaveAccessibleName(
        'Delivery Date: Q2 2027'
      );
      expect(tile('dccInterface')).toHaveTextContent('MTC 21');
    });

    it('show the explanation on focus, until Escape', async () => {
      await show(makeModel([makeUnit()]));
      const tooltip = within(tile('scale')).getByRole('tooltip');
      expect(tooltip).toHaveClass('sr-only');

      await fireEvent.focusIn(within(tile('scale')).getByRole('button'));
      expect(tooltip).not.toHaveClass('sr-only');
      await fireEvent.keyDown(within(tile('scale')).getByRole('button'), { key: 'Escape' });
      expect(tooltip).toHaveClass('sr-only');
    });

    it('change the power method', async () => {
      const onModelUpdated = await show(makeModel([makeUnit()]));
      await fireEvent.click(within(tile('power')).getByRole('button'));
      await fireEvent.click(screen.getByRole('option', { name: 'AC' }));

      expect(commands.updateRailwayModelClassification).toHaveBeenCalledWith(
        expect.objectContaining({ powerMethod: 'AC', scale: null, availabilityStatus: null })
      );
      await waitFor(() => expect(onModelUpdated).toHaveBeenCalledOnce());
    });

    it('refuse an invalid delivery date and save a valid one', async () => {
      await show(makeModel([makeUnit()]));
      expect(tile('deliveryDate')).toHaveTextContent('+ Delivery Date');

      await type(tile('deliveryDate'), '2024/13');
      expect(await within(tile('deliveryDate')).findByRole('alert')).toBeInTheDocument();
      expect(commands.updateRailwayModelDeliveryDate).not.toHaveBeenCalled();

      const input = within(tile('deliveryDate')).getByRole('textbox');
      await fireEvent.input(input, { target: { value: '2024/q2' } });
      await fireEvent.keyDown(input, { key: 'Enter' });
      expect(commands.updateRailwayModelDeliveryDate).toHaveBeenCalledWith(
        expect.objectContaining({ deliveryDate: '2024/Q2' })
      );
    });

    it('save nothing when nothing changed', async () => {
      await show(makeModel([makeUnit({ minimum_radius_mm: 360 })]));
      await fireEvent.click(within(tile('minimumRadius')).getByRole('button'));
      await fireEvent.blur(within(tile('minimumRadius')).getByRole('textbox'));
      expect(commands.updateRollingStockSpecifications).not.toHaveBeenCalled();
    });
  });

  describe('the description', () => {
    const input = () => screen.findByRole('textbox', { name: 'Description' });

    async function write(text: string) {
      await fireEvent.click(screen.getByRole('button', { name: 'A model' }));
      await fireEvent.input(await input(), { target: { value: text } });
      await fireEvent.keyDown(await input(), { key: 'Enter' });
    }

    it('is saved in the language of the app', async () => {
      const onModelUpdated = await show(makeModel([makeUnit()]));
      await write('Another model');

      await waitFor(() => expect(onModelUpdated).toHaveBeenCalledOnce());
      expect(commands.updateRailwayModelText).toHaveBeenCalledWith({
        railwayModelId: 'trn:railway-model:acme:1',
        field: 'Description',
        value: 'Another model',
        lang: 'en'
      });
      await waitFor(() => expect(screen.queryByRole('textbox')).toBeNull());
    });

    it('keeps what was written when it cannot be saved, and says so', async () => {
      const onModelUpdated = await show(makeModel([makeUnit()]));
      commands.updateRailwayModelText.mockRejectedValueOnce(new Error('Locked'));
      await write('Another model');

      await waitFor(() => expect(toaster.error).toHaveBeenCalledOnce());
      await waitFor(async () => expect(await input()).toBeEnabled());
      expect(await input()).toHaveValue('Another model');
      expect(onModelUpdated).not.toHaveBeenCalled();

      await fireEvent.keyDown(await input(), { key: 'Enter' });
      await waitFor(() => expect(onModelUpdated).toHaveBeenCalledOnce());
      expect(commands.updateRailwayModelText).toHaveBeenCalledTimes(2);
    });
  });

  describe('in inches', () => {
    beforeEach(() => {
      settingsState.settings.measureUnit = 'Imperial';
    });

    it('shows and edits the length and the radius of a vehicle', async () => {
      await show(makeModel([makeUnit({ length_mm: 172, minimum_radius_mm: 360 })]));
      expect(tile('length')).toHaveTextContent('6.77 in');
      expect(tile('minimumRadius')).toHaveTextContent('14.17 in');

      await fireEvent.click(within(tile('length')).getByRole('button'));
      const input = within(tile('length')).getByRole('textbox');
      expect(input).toHaveValue('6.77');
      expect(input).toHaveAccessibleDescription('In inches.');
      await fireEvent.blur(input);
      expect(commands.updateRollingStockDcc).not.toHaveBeenCalled();

      await type(tile('length'), '10');
      expect(commands.updateRollingStockDcc).toHaveBeenCalledWith(
        expect.objectContaining({ lengthMillimeters: 254, lengthInches: null })
      );
      await waitFor(() => expect(within(tile('length')).getByRole('button')).toHaveFocus());
      await type(tile('minimumRadius'), '15');
      await waitFor(() =>
        expect(commands.updateRollingStockSpecifications).toHaveBeenCalledWith(
          expect.objectContaining({ minimumRadius: 381 })
        )
      );
    });

    it('stores the same millimetres when the shown inches are typed again', async () => {
      await show(makeModel([makeUnit({ length_mm: 172.04 })]));
      await type(tile('length'), '6,770');
      expect(commands.updateRollingStockDcc).toHaveBeenCalledWith(
        expect.objectContaining({ lengthMillimeters: 172.04 })
      );
    });

    it('shows and edits the lengths of a set', async () => {
      const units = [coach('1', { minimum_radius_mm: 360 }), coach('2')];
      await show(makeModel(units));
      expect(tile('length')).toHaveTextContent('23.86 in');
      const [first] = screen.getAllByTestId('unit');
      expect(first).toHaveTextContent('11.93 in');
      expect(first).toHaveTextContent('14.17 in');

      const length = () => within(first).getByRole('button', { name: /^Length/ });
      await type(length().parentElement!, '12');
      expect(commands.updateRollingStockDcc).toHaveBeenCalledWith(
        expect.objectContaining({ rollingStockId: '1', lengthMillimeters: 304.8 })
      );
      await waitFor(() => expect(length()).toHaveFocus());

      await fireEvent.click(within(tile('length')).getByRole('button'));
      expect(within(tile('length')).getByRole('textbox')).toHaveAccessibleDescription(/^In inches/);
      await fireEvent.keyDown(within(tile('length')).getByRole('textbox'), { key: 'Escape' });
      await waitFor(() => expect(within(tile('length')).getByRole('button')).toHaveFocus());
      await type(tile('length'), '24');
      expect(commands.updateRailwayModelTotalLength).toHaveBeenCalledWith(
        expect.objectContaining({ totalLengthMillimeters: 609.6 })
      );
    });
  });

  describe('a single vehicle', () => {
    it('asks for the main fields, and for no other', async () => {
      await show(makeModel([makeUnit({ dcc_interface: null })]));
      const unit = screen.getByTestId('unit');

      expect(within(unit).getByRole('button', { name: 'Livery: + Add' })).toBeInTheDocument();
      expect(within(unit).getByRole('button', { name: 'Depot: + Add' })).toBeInTheDocument();
      expect(tile('dccInterface')).toHaveTextContent('+ DCC Interface');
      expect(within(unit).getByText('Close Couplers')).toBeInTheDocument();
      expect(within(unit).queryByText('Flywheel')).toBeNull();
      expect(within(unit).queryByText('Length')).toBeNull();
      expect(
        within(unit).getByRole('button', { name: 'Add technical details' })
      ).toBeInTheDocument();
    });

    it('offers only the liveries of its company', async () => {
      await show(makeModel([makeUnit()]));
      await fireEvent.click(screen.getByRole('button', { name: 'Livery: + Add' }));
      expect(screen.queryByRole('option', { name: 'Purpurrot' })).toBeNull();
      await fireEvent.click(screen.getByRole('option', { name: 'Brown / isabella' }));
      expect(commands.updateRollingStockPrototype).toHaveBeenCalledWith(
        expect.objectContaining({ liveryId: 'trn:livery:fs-castano-isabella' })
      );
    });

    it('opens the drawer from the class and from what is only there', async () => {
      await show(makeModel([makeUnit({ flywheel_fitted: true, friendly_name: 'Tartaruga' })]));
      await fireEvent.click(
        screen.getByRole('button', { name: 'Class: E.444 · II serie · "Tartaruga"' })
      );
      const dialog = await screen.findByRole('dialog');
      await fireEvent.click(within(dialog).getByRole('button', { name: 'Cancel' }));
      await waitFor(() => expect(screen.queryByRole('dialog')).toBeNull());

      await fireEvent.click(screen.getByRole('button', { name: 'Flywheel: Yes' }));
      expect(await screen.findByLabelText('Minimum radius (mm)')).toBeInTheDocument();
      expect(screen.queryByLabelText('Coupling Socket')).toBeNull();
    });

    it('does not offer a car what needs a motor, but shows it if recorded', async () => {
      await show(makeModel([coach('1')]));
      expect(screen.queryByText('Depot')).toBeNull();
      expect(screen.queryByTestId('spec-control')).toBeNull();
      expect(screen.queryByTestId('spec-dccInterface')).toBeNull();
      expect(screen.getByRole('button', { name: 'Service Level: 1st class' })).toBeInTheDocument();
      cleanup();

      await show(makeModel([coach('1', { depot: 'Roma' })]));
      expect(screen.getByRole('button', { name: 'Depot: Roma' })).toBeInTheDocument();
    });

    it('can only be read when its specs could not be loaded, until a retry works', async () => {
      const error = vi.spyOn(console, 'error').mockImplementation(() => {});
      commands.getRailwayModelById.mockRejectedValue(new Error('Locked'));
      const model = makeModel([makeUnit()]);
      render(RailwayModelCard, { props: { model, editable: true } });

      expect(await screen.findByRole('alert')).toBeInTheDocument();
      expect(within(tile('control')).queryByRole('button')).toBeNull();
      expect(tile('control')).toHaveTextContent('DCC Sound');

      commands.getRailwayModelById.mockResolvedValue({ rollingStock: [toView(makeUnit())] });
      await fireEvent.click(screen.getByRole('button', { name: 'Retry' }));
      expect(await within(tile('control')).findByRole('button')).toBeInTheDocument();
      expect(screen.queryByRole('alert')).toBeNull();
      error.mockRestore();
    });

    it('still cannot change the specs that could not be loaded once the number is saved', async () => {
      vi.spyOn(console, 'error').mockImplementation(() => {});
      commands.getRailwayModelById.mockRejectedValue(new Error('Locked'));
      const onModelUpdated = vi.fn();
      const model = makeModel([makeUnit()]);
      render(RailwayModelCard, { props: { model, editable: true, onModelUpdated } });
      expect(await screen.findByRole('alert')).toBeInTheDocument();

      await type(screen.getByRole('button', { name: /^Road Number/ }).parentElement!, 'E.444.006');
      await waitFor(() => expect(onModelUpdated).toHaveBeenCalledOnce());

      expect(commands.updateRollingStockIdentification).toHaveBeenCalledWith(
        expect.objectContaining({ roadNumber: 'E.444.006', depot: null })
      );
      // Saving one would clear all the others, which nobody knows
      expect(within(tile('control')).queryByRole('button')).toBeNull();
      expect(screen.queryByRole('button', { name: /^Depot/ })).toBeNull();
    });

    it('says when a value could not be saved', async () => {
      const onModelUpdated = await show(makeModel([makeUnit()]));
      commands.updateRollingStockIdentification.mockRejectedValueOnce(new Error('Locked'));
      const number = screen.getByRole('button', { name: /^Road Number/ }).parentElement!;
      await type(number, 'E.444.006');

      expect(await within(number).findByRole('alert')).toBeInTheDocument();
      expect(within(number).getByRole('textbox')).toHaveValue('E.444.006');
      expect(onModelUpdated).not.toHaveBeenCalled();
    });

    it('asks before deleting from the menu', async () => {
      await show(makeModel([makeUnit()]));
      const menu = screen.getByRole('button', { name: 'More actions: E.444.005' });
      await fireEvent.keyDown(menu, { key: 'Enter' });
      await fireEvent.click(await screen.findByRole('menuitem', { name: 'Delete rolling stock' }));
      expect(commands.deleteRollingStock).not.toHaveBeenCalled();
      await fireEvent.click(await screen.findByRole('button', { name: 'Delete' }));
      await waitFor(() => expect(commands.deleteRollingStock).toHaveBeenCalledOnce());
    });
  });

  describe('a set with mixed classes', () => {
    const units = () => [
      coach('1', { minimum_radius_mm: 360 }),
      coach('2', { minimum_radius_mm: 420, close_couplers: true, lights: true }),
      coach('3', { series_code: 'UIC-Z', service_level: 'SECOND', road_number: null })
    ];

    it('shows what tells the units apart, without opening anything', async () => {
      await show(makeModel(units()));
      const [first, second, third] = screen.getAllByTestId('unit');

      expect(first).toHaveTextContent('Gran Confort');
      expect(third).toHaveTextContent('UIC-Z');
      expect(third).toHaveTextContent('2nd class');
      expect(within(second).getByRole('button', { name: 'Close Couplers: Yes' })).toBeVisible();
      expect(within(second).getByRole('button', { name: 'Lighting: Yes' })).toBeVisible();
      // The number can be added from the row
      await type(
        within(third).getByRole('button', { name: /^Road Number/ }).parentElement!,
        '61 83 9'
      );
      expect(commands.updateRollingStockIdentification).toHaveBeenCalledWith(
        expect.objectContaining({ rollingStockId: '3', roadNumber: '61 83 9' })
      );
    });

    it('has the largest minimum radius, and changes it for all units', async () => {
      await show(makeModel(units()));
      expect(tile('minimumRadius')).toHaveTextContent('420 mm');
      expect(screen.getAllByTestId('unit')[0]).toHaveTextContent('360 mm');

      await type(tile('minimumRadius'), '430');
      await waitFor(() =>
        expect(commands.updateRollingStockSpecifications).toHaveBeenCalledTimes(3)
      );
    });

    it('says whether the total length is recorded or calculated', async () => {
      await show(makeModel(units()));
      expect(tile('length')).toHaveTextContent('909 mm');
      expect(tile('length')).toHaveTextContent(/Calculated/);
      await type(tile('length'), '919');
      expect(commands.updateRailwayModelTotalLength).toHaveBeenCalledWith(
        expect.objectContaining({ totalLengthMillimeters: 919 })
      );
      cleanup();

      await show(makeModel(units(), { total_length_mm: 919 }));
      expect(tile('length')).toHaveTextContent('919 mm');
      expect(tile('length')).toHaveTextContent(/as recorded/);
      await type(tile('length'), '');
      expect(commands.updateRailwayModelTotalLength).toHaveBeenLastCalledWith(
        expect.objectContaining({ totalLengthMillimeters: null })
      );
    });

    it('can record a total without knowing every length', async () => {
      await show(makeModel([coach('1'), coach('2', { length_mm: null })]));
      expect(tile('length')).toHaveTextContent('+ Total length');
      expect(
        within(screen.getAllByTestId('unit')[1]).getByRole('button', { name: 'Length: + Add' })
      ).toBeInTheDocument();
    });
  });

  describe('a set of identical units', () => {
    const units = () => ['1', '2'].map((id) => makeUnit({ id, livery: 'Rosso' }));

    it('names the class and the livery once', async () => {
      await show(makeModel(units()));
      expect(screen.getAllByText('E.444 · II serie')).toHaveLength(1);
      expect(screen.getAllByText('Rosso')).toHaveLength(1);
      expect(screen.getAllByText('DCC Sound')).toHaveLength(1);
    });

    it('changes a shared livery on all units, and says so first', async () => {
      await show(makeModel(units()));
      const shared = screen.getByTestId('shared-facts');
      await fireEvent.click(within(shared).getByRole('button', { name: /^Livery/ }));
      expect(screen.getByText('Applies to all 2 units.')).toBeInTheDocument();
      await fireEvent.click(screen.getByRole('option', { name: 'Brown / isabella' }));
      await waitFor(() => expect(commands.updateRollingStockPrototype).toHaveBeenCalledTimes(2));
    });

    it('moves the control to the rows when it differs', async () => {
      const [first, second] = units();
      await show(makeModel([first, { ...second, control_type: null }]));
      expect(screen.queryByTestId('spec-control')).toBeNull();
      const rows = screen.getAllByTestId('unit');
      expect(
        within(rows[0]).getByRole('button', { name: 'Control Type: DCC Sound' })
      ).toBeVisible();
      expect(within(rows[1]).getByRole('button', { name: 'Control Type: + Add' })).toBeVisible();
    });
  });
});
