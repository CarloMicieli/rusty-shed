import { beforeEach, describe, expect, it, vi } from 'vitest';
import { fireEvent, render, screen, waitFor, within } from '@testing-library/svelte';

const commands = vi.hoisted(() => ({
  getTrainFormations: vi.fn(),
  getTrainFormation: vi.fn(),
  getFormationCategories: vi.fn(),
  createFormationCategory: vi.fn(),
  renameFormationCategory: vi.fn(),
  deleteFormationCategory: vi.fn(),
  getMissingModels: vi.fn(),
  addFormationSource: vi.fn(),
  updateFormationSource: vi.fn(),
  deleteFormationSource: vi.fn(),
  openFormationSource: vi.fn(),
  createTrainFormation: vi.fn(),
  updateTrainFormation: vi.fn(),
  duplicateTrainFormation: vi.fn(),
  deleteTrainFormation: vi.fn(),
  addFormationElement: vi.fn(),
  removeFormationElement: vi.fn(),
  restoreFormationElement: vi.fn(),
  reorderFormationElements: vi.fn(),
  assignRollingStockToElement: vi.fn(),
  moveRollingStockToElement: vi.fn(),
  getFormationUsages: vi.fn(),
  setTractionOverride: vi.fn(),
  getFormationCandidates: vi.fn(),
  setMatchRule: vi.fn(),
  setPlaceDetails: vi.fn(),
  setWagonLoads: vi.fn(),
  getLiveries: vi.fn(),
  getPrototypes: vi.fn(),
  createPrototype: vi.fn(),
  getRailwayCompanies: vi.fn()
}));
const getDepot = vi.hoisted(() => vi.fn());
const toaster = vi.hoisted(() => ({ success: vi.fn(), error: vi.fn() }));
const goto = vi.hoisted(() => vi.fn());

vi.mock('#lib/bindings.ts', () => ({ commands }));
vi.mock('#lib/features/depot/services/DepotService.ts', () => ({ getDepot }));
vi.mock('#lib/features/prototypes/PrototypeLibrary.svelte.ts', async (importOriginal) =>
  (await import('../mocks/prototype-library')).withPrototypeLibrary(importOriginal)
);
vi.mock('#lib/toaster.ts', () => ({ toaster }));
vi.mock('$app/navigation', () => ({ goto }));
vi.mock('$app/state', () => ({
  page: { params: { id: 'tee' }, url: new URL('http://localhost/') }
}));

import FormationPage from '../../routes/train-formations/[id]/+page.svelte';
import MissingModelsPage from '../../routes/train-formations/missing/+page.svelte';
import FormationsPage from '../../routes/train-formations/+page.svelte';
import { makeLivery } from '../lib/features/prototypes/fixtures';
import {
  makeCandidate,
  makeCategory,
  makeDetail,
  makeElement,
  makePrototype,
  makeSummary,
  noDetails
} from '../lib/features/train-formations/fixtures';
import TooltipHarness from './TooltipHarness.svelte';

const coach = makePrototype({
  id: 'coach',
  seriesCode: 'Gran Confort',
  category: 'PASSENGER_CAR',
  isMotorized: false
});

/** What the comparison says of a model in the train */
function compared(...args: Parameters<typeof makeCandidate>) {
  const { facts, comparison } = makeCandidate(...args);
  return { facts, comparison };
}

const elements = [
  makeElement({
    id: 'loco-slot',
    prototype: makePrototype({ id: 'loco', seriesCode: 'E.444' }),
    owned_rolling_stock_id: 'owned-loco',
    assigned_model: { manufacturer: 'Rivarossi', product_code: 'HR4366' },
    assigned_vehicle: {
      collection_item_id: 'trn:collection-item:42',
      railway_model_id: 'model',
      series_code: 'E.444',
      road_number: 'E.444.005',
      livery: null,
      epoch: 'IV',
      ...compared('owned-loco')
    }
  }),
  makeElement({ id: 'coach-slot', prototype: coach, is_traction_slot: false }),
  makeElement({
    id: 'sold-slot',
    prototype: coach,
    is_traction_slot: false,
    owned_rolling_stock_id: 'sold-coach',
    assigned_model: { manufacturer: 'ACME', product_code: '50001' },
    stock_not_found: true
  })
];

const renderPage = async (
  component: typeof FormationsPage | typeof FormationPage | typeof MissingModelsPage
) => {
  render(TooltipHarness, { component });
  await waitFor(() => expect(screen.queryByRole('status')).not.toBeInTheDocument());
};

async function chooseAction(menu: string | RegExp, action: string) {
  const trigger = screen.getByRole('button', { name: menu });
  await fireEvent.pointerDown(trigger, { button: 0 });
  await fireEvent.click(trigger);
  const item = await screen.findByRole('menuitem', { name: action });
  await fireEvent.pointerUp(item);
  await fireEvent.click(item);
}

const click = (name: string | RegExp) => fireEvent.click(screen.getByRole('button', { name }));

beforeEach(() => {
  vi.resetAllMocks();
  commands.getTrainFormations.mockResolvedValue([
    makeSummary({ id: 'tee', name: 'TEE Settebello', element_count: 3, owned_count: 1 }),
    makeSummary({ id: 'local', name: 'Local', element_count: 2, has_traction: false })
  ]);
  commands.getTrainFormation.mockResolvedValue(
    makeDetail({ id: 'tee', name: 'TEE Settebello', elements })
  );
  commands.getFormationCategories.mockResolvedValue([makeCategory()]);
  commands.getFormationUsages.mockResolvedValue([]);
  commands.getFormationCandidates.mockResolvedValue([]);
  commands.getPrototypes.mockResolvedValue([elements[0].prototype, coach]);
  commands.getRailwayCompanies.mockResolvedValue([{ id: 'trn:railway-company:fs', name: 'FS' }]);
});

describe('routes/train-formations/+page.svelte', () => {
  it('lists the formations and flags the ones nothing can pull', async () => {
    await renderPage(FormationsPage);
    expect(screen.getByRole('link', { name: 'TEE Settebello' })).toHaveAttribute(
      'href',
      '/train-formations/tee'
    );
    expect(screen.getByText('1', { exact: false, selector: 'td' })).toHaveTextContent('1/3');
    const local = within(screen.getByRole('rowheader', { name: /Local/ }));
    expect(local.getByText('No motorised vehicle')).toBeInTheDocument();
  });

  it('searches the list', async () => {
    await renderPage(FormationsPage);
    const search = screen.getByRole('searchbox');
    await fireEvent.input(search, { target: { value: 'sette' } });
    expect(screen.queryByRole('link', { name: 'Local' })).not.toBeInTheDocument();
    await fireEvent.input(search, { target: { value: 'nothing' } });
    await click('Clear all filters');
    expect(within(screen.getByRole('table')).getAllByRole('link')).toHaveLength(2);
  });

  it('shows a failed load and tries again', async () => {
    commands.getTrainFormations.mockRejectedValueOnce(new Error('Database unavailable'));
    await renderPage(FormationsPage);
    expect(screen.getByRole('alert')).toBeInTheDocument();
    await click('Retry');
    expect(await screen.findByRole('link', { name: 'Local' })).toBeInTheDocument();
  });

  it('opens the formation it created', async () => {
    commands.getTrainFormations.mockResolvedValue([]);
    commands.createTrainFormation.mockResolvedValue({ id: 'new' });
    await renderPage(FormationsPage);
    await click('New Formation');
    await fireEvent.input(screen.getByLabelText(/Name/), { target: { value: '  Rapido  ' } });
    await fireEvent.input(screen.getByLabelText('Start Year'), { target: { value: '1975' } });
    await fireEvent.input(screen.getByLabelText('Origin'), { target: { value: ' Milano ' } });
    await fireEvent.input(screen.getByLabelText('Train number'), { target: { value: 'TEE 57' } });
    await click('Save');
    await waitFor(() => expect(goto).toHaveBeenCalledWith('/train-formations/new'));
    expect(commands.createTrainFormation).toHaveBeenCalledExactlyOnceWith({
      name: 'Rapido',
      category_id: null,
      start_year: 1975,
      end_year: null,
      epoch: null,
      notes: null,
      route: { origin: 'Milano', destination: null, train_number: 'TEE 57' }
    });
  });

  it('warns about years of another epoch, and saves them all the same', async () => {
    commands.updateTrainFormation.mockResolvedValue({});
    commands.getTrainFormation.mockResolvedValue(
      makeDetail({ id: 'tee', epoch: 'VI', start_year: null, end_year: null })
    );
    await renderPage(FormationsPage);
    await chooseAction(/More actions: TEE/, 'Edit Formation');
    const year = await screen.findByLabelText('End Year');
    expect(screen.queryByText(/doesn't fit/)).not.toBeInTheDocument();
    await fireEvent.input(year, { target: { value: '1960' } });
    expect(screen.getByText("–1960 doesn't fit epoch VI")).toBeInTheDocument();
    await click('Save');
    await waitFor(() => expect(commands.updateTrainFormation).toHaveBeenCalledOnce());
  });

  it('keeps the drawer open when the values are wrong or refused', async () => {
    commands.createTrainFormation.mockRejectedValue({ BusinessRule: { message: 'Name taken' } });
    await renderPage(FormationsPage);
    await click('New Formation');
    await click('Save');
    expect(screen.getByText('Enter a name of up to 100 characters')).toBeInTheDocument();
    await fireEvent.input(screen.getByLabelText(/Name/), { target: { value: 'Local' } });
    await fireEvent.input(screen.getByLabelText('Start Year'), { target: { value: '1980' } });
    await fireEvent.input(screen.getByLabelText('End Year'), { target: { value: '1975' } });
    expect(screen.getByText('The end year is before the start year')).toBeInTheDocument();
    await click('Save');
    expect(commands.createTrainFormation).not.toHaveBeenCalled();
    await fireEvent.input(screen.getByLabelText('End Year'), { target: { value: '1985' } });
    await click('Save');
    expect(await within(screen.getByRole('dialog')).findByRole('alert')).toHaveTextContent(
      'Name taken'
    );
    expect(toaster.error).not.toHaveBeenCalled();
  });

  it('keeps the notes when editing from the list', async () => {
    commands.updateTrainFormation.mockResolvedValue({});
    await renderPage(FormationsPage);
    await chooseAction(/More actions: TEE/, 'Edit Formation');
    await fireEvent.input(await screen.findByLabelText(/Name/), { target: { value: 'TEE' } });
    await click('Save');
    await waitFor(() =>
      expect(commands.updateTrainFormation).toHaveBeenCalledWith(
        'tee',
        expect.objectContaining({ name: 'TEE', notes: 'Classic consist' })
      )
    );
  });

  it('opens only the last formation chosen for editing', async () => {
    let answerFirst = (_value: unknown) => {};
    const slowAnswer = new Promise((resolve) => (answerFirst = resolve));
    commands.getTrainFormation.mockReturnValue(slowAnswer);
    await renderPage(FormationsPage);
    await chooseAction(/More actions: TEE/, 'Edit Formation');
    await waitFor(() => expect(screen.queryByRole('menu')).not.toBeInTheDocument());
    commands.getTrainFormation.mockResolvedValue(makeDetail({ id: 'local', name: 'Local' }));
    await chooseAction(/More actions: Local/, 'Edit Formation');
    answerFirst(makeDetail({ id: 'tee', name: 'TEE Settebello' }));
    expect(await screen.findByLabelText(/Name/)).toHaveValue('Local');
    expect(toaster.error).not.toHaveBeenCalled();
  });

  it.each([
    ['With models', true],
    ['Without models', false]
  ])('duplicates a formation: %s', async (choice, withModels) => {
    commands.duplicateTrainFormation.mockResolvedValue({ id: 'copy', name: 'TEE (2)' });
    await renderPage(FormationsPage);
    await chooseAction(/More actions: TEE/, 'Duplicate Formation');
    await fireEvent.click(await screen.findByRole('button', { name: choice }));
    await waitFor(() => expect(goto).toHaveBeenCalledWith('/train-formations/copy'));
    expect(commands.duplicateTrainFormation).toHaveBeenCalledExactlyOnceWith('tee', {
      with_models: withModels
    });
    expect(toaster.success).toHaveBeenCalledWith('“TEE (2)” created');
  });

  it('duplicates a formation without models at once, and tells when that fails', async () => {
    commands.getTrainFormations.mockResolvedValue([makeSummary({ name: 'Local', owned_count: 0 })]);
    commands.duplicateTrainFormation.mockRejectedValue(new Error('Locked'));
    await renderPage(FormationsPage);
    await chooseAction(/More actions: Local/, 'Duplicate Formation');
    await waitFor(() => expect(toaster.error).toHaveBeenCalledOnce());
    expect(commands.duplicateTrainFormation).toHaveBeenCalledWith(expect.any(String), {
      with_models: false
    });
    expect(goto).not.toHaveBeenCalled();
  });

  it('links to the missing models while there are some', async () => {
    commands.getTrainFormations.mockResolvedValue([
      makeSummary({ id: 'tee', planned_count: 2 }),
      makeSummary({ id: 'local', planned_count: 3 })
    ]);
    const { unmount } = render(TooltipHarness, { component: FormationsPage });
    const link = await screen.findByRole('link', { name: 'Missing models (5)' });
    expect(link).toHaveAttribute('href', '/train-formations/missing');
    unmount();

    commands.getTrainFormations.mockResolvedValue([makeSummary({ planned_count: 0 })]);
    await renderPage(FormationsPage);
    expect(screen.queryByRole('link', { name: /Missing models/ })).not.toBeInTheDocument();
  });

  describe('the categories', () => {
    const night = makeCategory({ id: 'night', name: 'Night', is_custom: true });
    const openCategories = async () => {
      await renderPage(FormationsPage);
      await click('Categories');
      return within(screen.getByRole('dialog', { name: 'Categories' }));
    };

    it('creates one, and leaves the built-in ones alone', async () => {
      commands.createFormationCategory.mockResolvedValue(night);
      const drawer = await openCategories();
      expect(drawer.getByRole('listitem')).toHaveTextContent('EuroCity Built-in');
      expect(within(drawer.getByRole('listitem')).queryByRole('button')).not.toBeInTheDocument();
      expect(drawer.getByRole('button', { name: 'Add' })).toBeDisabled();

      const input = drawer.getByLabelText('New category');
      await fireEvent.input(input, { target: { value: ' Night ' } });
      commands.getFormationCategories.mockResolvedValue([makeCategory(), night]);
      await click('Add');
      expect(await drawer.findByRole('button', { name: 'Rename Night' })).toBeInTheDocument();
      expect(commands.createFormationCategory).toHaveBeenCalledExactlyOnceWith({ name: 'Night' });
      await waitFor(() => expect(input).toHaveValue(''));
    });

    it('renames one, or keeps its name', async () => {
      commands.getFormationCategories.mockResolvedValue([night]);
      commands.renameFormationCategory.mockResolvedValue(night);
      const drawer = await openCategories();
      await click('Rename Night');
      const input = await drawer.findByRole('textbox', { name: 'Rename Night' });
      await fireEvent.keyDown(input, { key: 'Escape' });
      await waitFor(() =>
        expect(screen.getByRole('button', { name: 'Rename Night' })).toHaveFocus()
      );
      expect(drawer.getByLabelText('New category')).toBeInTheDocument();

      await click('Rename Night');
      await fireEvent.input(drawer.getByRole('textbox', { name: 'Rename Night' }), {
        target: { value: 'Overnight' }
      });
      commands.getFormationCategories.mockResolvedValue([{ ...night, name: 'Overnight' }]);
      await click('Save');
      expect(await drawer.findByText('Overnight')).toBeInTheDocument();
      expect(commands.renameFormationCategory).toHaveBeenCalledExactlyOnceWith('night', {
        name: 'Overnight'
      });
    });

    it('asks before deleting one, and tells when it is in use', async () => {
      commands.getFormationCategories.mockResolvedValue([night]);
      commands.deleteFormationCategory.mockRejectedValue({
        BusinessRule: { message: 'in use', reason: { code: 'IN_USE' } }
      });
      const drawer = await openCategories();
      await click('Delete Night');
      expect(commands.deleteFormationCategory).not.toHaveBeenCalled();
      await fireEvent.click(await screen.findByRole('button', { name: 'Delete' }));
      expect(await drawer.findByRole('alert')).toHaveTextContent(
        "This entry is in use, so it can't be deleted."
      );
      expect(commands.deleteFormationCategory).toHaveBeenCalledExactlyOnceWith('night');
      expect(drawer.getByText('Night')).toBeInTheDocument();
    });
  });

  it('asks before deleting a formation', async () => {
    commands.deleteTrainFormation.mockResolvedValue(null);
    await renderPage(FormationsPage);
    await chooseAction(/More actions: Local/, 'Delete Formation');
    expect(commands.deleteTrainFormation).not.toHaveBeenCalled();
    commands.getTrainFormations.mockResolvedValue([makeSummary({ id: 'tee', name: 'TEE' })]);
    await fireEvent.click(await screen.findByRole('button', { name: 'Delete' }));
    await waitFor(() =>
      expect(screen.queryByRole('link', { name: 'Local' })).not.toBeInTheDocument()
    );
    expect(commands.deleteTrainFormation).toHaveBeenCalledExactlyOnceWith('local');
  });
});

describe('routes/train-formations/[id]/+page.svelte', () => {
  it('shows the train in order, with the assigned models', async () => {
    await renderPage(FormationPage);
    expect(screen.getByRole('heading', { level: 1 })).toHaveTextContent('TEE Settebello');
    expect(screen.getByText('EuroCity · IV · 1974–1982')).toBeInTheDocument();
    expect(screen.getByText('1 of 3 with your own model')).toBeInTheDocument();
    const vehicles = screen.getAllByRole('listitem');
    expect(vehicles).toHaveLength(3);
    expect(within(vehicles[0]).getByRole('link')).toHaveAttribute('href', '/collection/42');
    expect(within(vehicles[0]).getByText('Powered')).toBeInTheDocument();
    expect(within(vehicles[2]).getByText('Model no longer in inventory')).toBeInTheDocument();
  });

  it('shows the article of each model, also once it was sold', async () => {
    await renderPage(FormationPage);
    const [assigned, empty, sold] = screen.getAllByRole('listitem');
    expect(assigned).toHaveTextContent('Rivarossi HR4366');
    expect(empty).not.toHaveTextContent('ACME');
    expect(sold).toHaveTextContent('Model no longer in inventory ACME 50001');
  });

  it('shows a failed load and tries again', async () => {
    commands.getTrainFormation.mockRejectedValueOnce(new Error('Database unavailable'));
    await renderPage(FormationPage);
    expect(screen.getByRole('alert')).toBeInTheDocument();
    await click('Retry');
    expect(await screen.findByRole('heading', { level: 1 })).toBeInTheDocument();
  });

  it('says that a deleted formation is gone, with a way back to the list', async () => {
    commands.getTrainFormation.mockRejectedValue({
      NotFound: { message: "TrainFormation with identifier 'tee' not found", error_id: 'e1' }
    });
    await renderPage(FormationPage);
    expect(screen.getByRole('heading', { name: 'Train formation not found' })).toBeInTheDocument();
    expect(screen.queryByText(/identifier/)).not.toBeInTheDocument();
    expect(screen.queryByRole('button', { name: 'Retry' })).not.toBeInTheDocument();
    await click('All train formations');
    expect(goto).toHaveBeenCalledWith('/train-formations');
  });

  it('assigns a model of the same kind', async () => {
    const owned = {
      id: 'owned-coach',
      collectionItemId: 'trn:collection-item:7',
      railwayModelId: 'model',
      description: 'Coach',
      category: 'PASSENGER_CAR',
      seriesCode: 'Gran Confort',
      roadNumber: '61 83',
      manufacturerName: 'ACME',
      productCode: '50001'
    };
    getDepot.mockResolvedValue({
      ok: true,
      data: {
        rollingStocks: [
          owned,
          { ...owned, id: 'other', category: 'LOCOMOTIVE', seriesCode: 'E.646' }
        ]
      }
    });
    // The other kinds are not among the candidates
    commands.getFormationCandidates.mockResolvedValue([makeCandidate('owned-coach')]);
    commands.assignRollingStockToElement.mockResolvedValue(
      makeElement({ ...elements[1], owned_rolling_stock_id: 'owned-coach' })
    );
    await renderPage(FormationPage);
    await fireEvent.click(screen.getAllByRole('button', { name: /^Assign a model/ })[0]);
    const drawer = within(screen.getByRole('dialog'));
    const option = await drawer.findByRole('button', { name: /Gran Confort 61 83/ });
    expect(drawer.queryByText(/E\.646/)).not.toBeInTheDocument();
    await fireEvent.click(option);
    await waitFor(() => expect(screen.queryByRole('dialog')).not.toBeInTheDocument());
    expect(commands.assignRollingStockToElement).toHaveBeenCalledExactlyOnceWith(
      'coach-slot',
      {
        owned_rolling_stock_id: 'owned-coach'
      },
      'en'
    );
  });

  describe('with models that are not quite the ones of the train', () => {
    const uicX = makePrototype({
      id: 'uic-x',
      railwayCompanyName: 'FS',
      category: 'PASSENGER_CAR',
      seriesCode: 'UIC-X Tipo 1968',
      familyCode: 'UIC-X',
      rollingStockType: 'COMPARTMENT_COACH',
      serviceLevel: 'SECOND',
      isMotorized: false
    });
    const firstClass = [
      'first',
      { outcome: 'SUBSTITUTE', closeness: 'FAMILY', different: ['SERVICE_LEVEL'] },
      { series_code: 'UIC-X Tipo 1982', service_level: 'FIRST' }
    ] satisfies Parameters<typeof makeCandidate>;
    const difference = 'Service Level: expected 2nd class, this is 1st class';

    const place = (id: string, model?: Parameters<typeof makeCandidate>) =>
      makeElement({
        id,
        prototype: uicX,
        match_rule: 'FAMILY',
        is_traction_slot: false,
        assigned_vehicle: model
          ? {
              collection_item_id: `trn:collection-item:${id}`,
              railway_model_id: 'model',
              series_code: 'UIC-X',
              road_number: null,
              livery: null,
              epoch: 'IV',
              ...compared(...model)
            }
          : null
      });

    const show = (...places: ReturnType<typeof makeElement>[]) =>
      commands.getTrainFormation.mockResolvedValue(makeDetail({ id: 'tee', elements: places }));

    it('marks the substitutes, and counts them on their own', async () => {
      show(
        place('right', ['right']),
        place('first', firstClass),
        place('unknown', ['unknown', { outcome: 'UNKNOWN', unknown: ['SERVICE_LEVEL'] }]),
        place('empty')
      );
      await renderPage(FormationPage);
      expect(screen.getByText('3 of 4 with your own model')).toBeInTheDocument();
      expect(
        screen.getByText('As in the real train: 1 · Substitutes: 1 · Not certain: 1')
      ).toBeInTheDocument();

      const [right, substitute, unknown, empty] = screen.getAllByRole('listitem');
      expect(
        within(substitute).getByRole('button', { name: `Substitute. ${difference}` })
      ).toBeInTheDocument();
      expect(within(unknown).getByRole('button', { name: /^Not certain\./ })).toBeInTheDocument();
      for (const row of [right, empty]) {
        expect(row).toHaveTextContent('Any of the family UIC-X');
        expect(row).not.toHaveTextContent(/Substitute|Not certain/);
      }
    });

    it('offers the best matches first, and says why the others are not', async () => {
      show(place('empty'));
      getDepot.mockResolvedValue({
        ok: true,
        data: {
          rollingStocks: ['other', 'first', 'sibling'].map((id) => ({
            id,
            collectionItemId: `trn:collection-item:${id}`,
            railwayModelId: 'model',
            description: 'With interior lights',
            category: 'PASSENGER_CAR',
            seriesCode: 'Coach',
            roadNumber: id,
            manufacturerName: 'ACME',
            productCode: '50001'
          }))
        }
      });
      const other = makeCandidate('other', {
        outcome: 'SUBSTITUTE',
        closeness: 'OTHER',
        different: ['PROTOTYPE']
      });
      commands.getFormationCandidates.mockResolvedValue([
        other,
        makeCandidate(...firstClass),
        makeCandidate('sibling', { closeness: 'FAMILY_AND_TYPE' })
      ]);
      await renderPage(FormationPage);
      await click(/^Assign a model/);
      const drawer = within(screen.getByRole('dialog'));
      const sibling = await drawer.findByRole('button', { name: /sibling/ });
      expect(
        drawer.getAllByRole('heading', { level: 3 }).map((heading) => heading.textContent.trim())
      ).toEqual(['Same family, type and class', 'Same family', 'Other vehicles']);
      expect(sibling).toHaveTextContent('Compartment coach · 2nd class');
      expect(sibling).toHaveTextContent('With interior lights');
      expect(drawer.getByRole('button', { name: /first/ })).toHaveTextContent(difference);
      expect(drawer.queryByText(/None of these/)).not.toBeInTheDocument();

      await click('Cancel');
      await waitFor(() => expect(screen.queryByRole('dialog')).not.toBeInTheDocument());
      commands.getFormationCandidates.mockResolvedValue([other]);
      await click(/^Assign a model/);
      expect(await screen.findByText(/None of these/)).toBeInTheDocument();
    });

    it('marks a wagon in the place of a coach, also when only its prototype is different', async () => {
      show(place('empty'));
      getDepot.mockResolvedValue({
        ok: true,
        data: {
          rollingStocks: [
            {
              id: 'van',
              collectionItemId: 'trn:collection-item:van',
              railwayModelId: 'model',
              description: 'Luggage van',
              category: 'FREIGHT_CAR',
              seriesCode: 'DUI',
              manufacturerName: 'ACME',
              productCode: '50001'
            }
          ]
        }
      });
      commands.getFormationCandidates.mockResolvedValue([
        makeCandidate(
          'van',
          { outcome: 'SUBSTITUTE', closeness: 'OTHER', different: ['PROTOTYPE'] },
          { category: 'FREIGHT_CAR', series_code: 'DUI', rolling_stock_type: null }
        )
      ]);
      await renderPage(FormationPage);
      await click(/^Assign a model/);
      expect(await screen.findByRole('button', { name: /DUI/ })).toHaveTextContent(
        'Vehicle: expected UIC-X, this is DUI'
      );
    });

    it('goes on from the menu of the place once it has a model', async () => {
      show(place('empty'));
      commands.getFormationCandidates.mockResolvedValue([makeCandidate(...firstClass)]);
      getDepot.mockResolvedValue({
        ok: true,
        data: {
          rollingStocks: [
            {
              id: 'first',
              collectionItemId: 'trn:collection-item:7',
              railwayModelId: 'model',
              description: 'Coach',
              category: 'PASSENGER_CAR',
              seriesCode: 'UIC-X Tipo 1982',
              roadNumber: null,
              manufacturerName: 'ACME',
              productCode: '50001'
            }
          ]
        }
      });
      commands.assignRollingStockToElement.mockResolvedValue(place('empty', firstClass));
      await renderPage(FormationPage);
      const assign = screen.getByRole('button', { name: /^Assign a model/ });
      assign.focus();
      await fireEvent.click(assign);
      const drawer = within(screen.getByRole('dialog'));
      const option = await drawer.findByRole('button', { name: /UIC-X Tipo 1982/ });
      show(place('empty', firstClass));
      await fireEvent.click(option);

      await waitFor(() => expect(assign).not.toBeInTheDocument());
      await waitFor(() =>
        expect(screen.getByRole('button', { name: /^More actions: 1/ })).toHaveFocus()
      );
    });

    it('chooses between the prototype and its family', async () => {
      show(place('empty'));
      commands.setMatchRule.mockResolvedValue(place('empty'));
      await renderPage(FormationPage);
      await chooseAction(/More actions: 1,/, 'Accept only this prototype');
      expect(commands.setMatchRule).toHaveBeenCalledWith(
        'empty',
        { match_rule: 'PROTOTYPE' },
        'en'
      );
    });

    it('does not offer a family that the prototype does not have', async () => {
      show(place('empty'), makeElement({ id: 'no-family', prototype: coach }));
      await renderPage(FormationPage);
      const trigger = screen.getByRole('button', { name: /More actions: 2,/ });
      await fireEvent.pointerDown(trigger, { button: 0 });
      await fireEvent.click(trigger);
      expect(await screen.findByRole('menuitem', { name: 'Move forward' })).toBeInTheDocument();
      expect(screen.queryByRole('menuitem', { name: /^Accept/ })).not.toBeInTheDocument();
    });

    it.each([
      ['UIC-X Tipo 1968', 'uic-x', 'FAMILY'],
      ['Gran Confort', 'coach', 'PROTOTYPE']
    ])('accepts the family of %s only when there is one', async (series, id, rule) => {
      commands.getPrototypes.mockResolvedValue([uicX, coach]);
      commands.addFormationElement.mockResolvedValue([]);
      await renderPage(FormationPage);
      await click('Add vehicle');
      await fireEvent.click(await screen.findByRole('checkbox'));
      const drawer = within(screen.getByRole('dialog'));
      await fireEvent.click(drawer.getByRole('button', { name: new RegExp(series) }));
      await waitFor(() =>
        expect(commands.addFormationElement).toHaveBeenCalledExactlyOnceWith(
          'tee',
          {
            prototype_id: id,
            owned_rolling_stock_id: null,
            match_rule: rule,
            count: 1,
            position: null
          },
          'en'
        )
      );
    });
  });

  describe('with details of the real vehicles', () => {
    const livery = makeLivery({
      id: 'grey',
      railwayCompanyId: coach.railwayCompanyId,
      name: 'Slate grey'
    });

    it('shows them, and whether they are a guess', async () => {
      const details = {
        ...noDetails,
        service_level: 'SECOND',
        livery_id: 'grey',
        livery: 'Slate grey',
        road_number: '61 83',
        note: 'Seen in Milan',
        evidence: 'ASSUMED'
      } as const;
      commands.getTrainFormation.mockResolvedValue(
        makeDetail({
          id: 'tee',
          elements: [makeElement({ prototype: coach, details }), elements[1]]
        })
      );
      await renderPage(FormationPage);
      const [described, plain] = screen.getAllByRole('listitem');
      expect(described).toHaveTextContent('2nd class · Slate grey · 61 83');
      expect(described).toHaveTextContent('Assumed');
      expect(described).toHaveTextContent('Seen in Milan');
      expect(plain).not.toHaveTextContent(/Assumed|Documented/);
    });

    it('saves them, and keeps the drawer open when it fails', async () => {
      commands.getLiveries.mockResolvedValue([livery]);
      commands.setPlaceDetails.mockRejectedValueOnce(new Error('Locked'));
      commands.setPlaceDetails.mockResolvedValue(elements[1]);
      await renderPage(FormationPage);
      await chooseAction(/More actions: 2,/, 'Details of the real vehicle');
      const drawer = within(await screen.findByRole('dialog'));
      await fireEvent.input(drawer.getByLabelText('Road Number'), { target: { value: ' 61 83 ' } });
      await fireEvent.input(drawer.getByLabelText('Note'), { target: { value: 'From a photo' } });
      await fireEvent.click(drawer.getByRole('button', { name: 'Save' }));
      expect(await drawer.findByRole('alert')).toBeInTheDocument();
      await fireEvent.click(drawer.getByRole('button', { name: 'Save' }));
      await waitFor(() => expect(screen.queryByRole('dialog')).not.toBeInTheDocument());
      expect(commands.setPlaceDetails).toHaveBeenLastCalledWith(
        'coach-slot',
        {
          service_level: null,
          livery_id: null,
          road_number: '61 83',
          evidence: null,
          note: 'From a photo'
        },
        'en'
      );
    });

    it('offers a class only for the vehicles that have one', async () => {
      commands.getLiveries.mockResolvedValue([livery]);
      await renderPage(FormationPage);
      await chooseAction(/More actions: 1,/, 'Details of the real vehicle');
      const drawer = within(await screen.findByRole('dialog'));
      expect(drawer.getByLabelText('How sure are you?')).toBeInTheDocument();
      expect(drawer.queryByLabelText('Service Level')).not.toBeInTheDocument();
    });
  });

  describe('going on with the next empty place', () => {
    const vehicle = (id: string, roadNumber: string) => ({
      id,
      roadNumber,
      collectionItemId: 'trn:collection-item:7',
      railwayModelId: 'model',
      description: 'Coach',
      category: 'PASSENGER_CAR',
      seriesCode: 'Gran Confort',
      manufacturerName: 'ACME',
      productCode: '50001'
    });

    beforeEach(() => {
      getDepot.mockResolvedValue({
        ok: true,
        data: { rollingStocks: [vehicle('a', '61 83'), vehicle('b', '61 84')] }
      });
      commands.getFormationCandidates.mockResolvedValue([makeCandidate('a'), makeCandidate('b')]);
      commands.assignRollingStockToElement.mockImplementation(async (id: string) => {
        const detail = await commands.getTrainFormation();
        const filled = detail.elements.map((element: (typeof elements)[number]) =>
          element.id === id
            ? {
                ...element,
                owned_rolling_stock_id: id === 'coach-slot' ? 'a' : 'b',
                assigned_vehicle: elements[0].assigned_vehicle
              }
            : element
        );
        commands.getTrainFormation.mockResolvedValue(makeDetail({ id: 'tee', elements: filled }));
      });
    });

    async function openDrawer() {
      await renderPage(FormationPage);
      await fireEvent.click(screen.getAllByRole('button', { name: /^Assign a model/ })[0]);
      const drawer = within(screen.getByRole('dialog'));
      await fireEvent.click(
        drawer.getByRole('checkbox', { name: 'Go on with the next empty place' })
      );
      return drawer;
    }

    it('fills one place after the other, and closes after the last', async () => {
      const drawer = await openDrawer();
      await fireEvent.click(await drawer.findByRole('button', { name: /61 83/ }));
      await waitFor(() =>
        expect(commands.getFormationCandidates).toHaveBeenLastCalledWith('sold-slot', 'en')
      );
      await waitFor(() =>
        expect(drawer.queryByRole('button', { name: /61 83/ })).not.toBeInTheDocument()
      );
      await waitFor(() => expect(drawer.getByRole('searchbox')).toHaveFocus());
      expect(drawer.getByRole('button', { name: 'Done' })).toBeInTheDocument();
      expect(drawer.queryByRole('checkbox')).not.toBeInTheDocument();

      await fireEvent.click(drawer.getByRole('button', { name: /61 84/ }));
      await waitFor(() => expect(screen.queryByRole('dialog')).not.toBeInTheDocument());
      expect(commands.assignRollingStockToElement.mock.calls).toEqual([
        ['coach-slot', { owned_rolling_stock_id: 'a' }, 'en'],
        ['sold-slot', { owned_rolling_stock_id: 'b' }, 'en']
      ]);
    });

    it('skips a place', async () => {
      const drawer = await openDrawer();
      await drawer.findByRole('button', { name: /61 83/ });
      await fireEvent.click(drawer.getByRole('button', { name: 'Skip' }));
      await waitFor(() =>
        expect(commands.getFormationCandidates).toHaveBeenLastCalledWith('sold-slot', 'en')
      );
      expect(commands.assignRollingStockToElement).not.toHaveBeenCalled();
      expect(drawer.getByRole('button', { name: 'Cancel' })).toBeInTheDocument();
    });
  });

  describe('with containers on a wagon', () => {
    const wagon = makeElement({
      id: 'wagon-slot',
      prototype: makePrototype({ seriesCode: 'Sgns', category: 'FREIGHT_CAR', isMotorized: false }),
      is_traction_slot: false,
      loads: [
        { size: 'FEET45', livery: 'Hapag-Lloyd', quantity: 1 },
        { size: 'FEET20', livery: null, quantity: 2 }
      ]
    });
    const show = (...places: (typeof wagon)[]) =>
      commands.getTrainFormation.mockResolvedValue(makeDetail({ id: 'tee', elements: places }));

    it('lists them, and warns when they are too long', async () => {
      show(
        { ...wagon, loads_too_long: { loads_mm: 296.9, wagon_mm: 228.7 } },
        { ...wagon, id: 'other' }
      );
      await renderPage(FormationPage);
      const [first, second] = screen.getAllByRole('list', { name: 'Containers' });
      expect(
        within(first)
          .getAllByRole('listitem')
          .map((item) => item.textContent)
      ).toEqual(['1 × 45 feet · Hapag-Lloyd', '2 × 20 feet']);
      expect(second).toBeInTheDocument();
      expect(screen.getAllByText(/longer than the wagon/)).toHaveLength(1);
      expect(screen.getByText(/longer than the wagon: 296.9 mm.* 228.7 mm/)).toBeInTheDocument();
    });

    it('changes, adds and removes them', async () => {
      show(wagon);
      commands.setWagonLoads.mockRejectedValueOnce(new Error('Locked'));
      commands.setWagonLoads.mockResolvedValue(wagon);
      await renderPage(FormationPage);
      await chooseAction(/More actions: 1,/, 'Containers');
      const drawer = within(await screen.findByRole('dialog'));
      await fireEvent.click(drawer.getByRole('button', { name: 'Remove the containers 1' }));
      await fireEvent.click(drawer.getByRole('button', { name: 'Add containers' }));
      const quantities = drawer.getAllByLabelText('Quantity');
      expect(quantities).toHaveLength(2);
      await fireEvent.input(quantities[1], { target: { value: '0' } });
      await fireEvent.input(drawer.getAllByLabelText('Livery')[1], { target: { value: ' DB ' } });
      await fireEvent.click(drawer.getByRole('button', { name: 'Save' }));
      expect(drawer.getByText('Use a whole number from 1 to 99')).toBeInTheDocument();
      expect(commands.setWagonLoads).not.toHaveBeenCalled();
      await fireEvent.input(quantities[1], { target: { value: '3' } });
      await fireEvent.click(drawer.getByRole('button', { name: 'Save' }));
      expect(await drawer.findByRole('alert')).toBeInTheDocument();
      await fireEvent.click(drawer.getByRole('button', { name: 'Save' }));
      await waitFor(() => expect(screen.queryByRole('dialog')).not.toBeInTheDocument());
      expect(commands.setWagonLoads).toHaveBeenLastCalledWith(
        'wagon-slot',
        {
          loads: [
            { size: 'FEET20', livery: null, quantity: 2 },
            { size: 'FEET20', livery: 'DB', quantity: 3 }
          ]
        },
        'en'
      );
    });

    it('offers them only for a wagon', async () => {
      await renderPage(FormationPage);
      const trigger = screen.getByRole('button', { name: /More actions: 2,/ });
      await fireEvent.pointerDown(trigger, { button: 0 });
      await fireEvent.click(trigger);
      expect(await screen.findByRole('menuitem', { name: 'Assign a model' })).toBeInTheDocument();
      expect(screen.queryByRole('menuitem', { name: 'Containers' })).not.toBeInTheDocument();
    });
  });

  describe('with a model that other formations use', () => {
    const owned = {
      collectionItemId: 'trn:collection-item:7',
      railwayModelId: 'model',
      description: 'Coach',
      category: 'PASSENGER_CAR',
      seriesCode: 'Gran Confort',
      manufacturerName: 'ACME',
      productCode: '50001'
    };
    const usage = (vehicle: string, formation: string) => ({
      owned_rolling_stock_id: vehicle,
      formation_id: formation,
      formation_name: formation
    });

    beforeEach(() => {
      // Two copies of the same article
      getDepot.mockResolvedValue({
        ok: true,
        data: {
          rollingStocks: [
            { ...owned, id: 'used', roadNumber: '61 83' },
            { ...owned, id: 'free', roadNumber: '61 84' }
          ]
        }
      });
      commands.getFormationUsages.mockResolvedValue([
        usage('used', 'Rapido'),
        usage('used', 'Settebello')
      ]);
      commands.getFormationCandidates.mockResolvedValue([
        makeCandidate('used'),
        makeCandidate('free')
      ]);
      commands.assignRollingStockToElement.mockResolvedValue({});
      commands.moveRollingStockToElement.mockResolvedValue({});
    });

    async function openDrawer() {
      await renderPage(FormationPage);
      await fireEvent.click(screen.getAllByRole('button', { name: /^Assign a model/ })[0]);
      return within(screen.getByRole('dialog'));
    }

    async function chooseUsed() {
      const drawer = await openDrawer();
      await fireEvent.click(await drawer.findByRole('button', { name: /61 83/ }));
      return within(await screen.findByRole('alertdialog'));
    }

    it('names the formations, and can leave out the models in use', async () => {
      const drawer = await openDrawer();
      expect(await drawer.findByRole('button', { name: /61 83/ })).toHaveTextContent(
        'In use: Rapido, Settebello'
      );
      expect(drawer.getByRole('button', { name: /61 84/ })).not.toHaveTextContent('In use');

      await fireEvent.click(drawer.getByRole('button', { name: 'Only models not in use' }));
      expect(drawer.queryByRole('button', { name: /61 83/ })).not.toBeInTheDocument();
      expect(drawer.getByRole('button', { name: /61 84/ })).toBeInTheDocument();
    });

    it('warns about the models of another epoch', async () => {
      const { data } = await getDepot();
      const epochs = ['III', 'IV/V'];
      const rollingStocks = data.rollingStocks.map((vehicle: object, index: number) => ({
        ...vehicle,
        epoch: epochs[index]
      }));
      getDepot.mockResolvedValue({ ok: true, data: { rollingStocks } });
      const drawer = await openDrawer();
      expect(await drawer.findByRole('button', { name: /61 83/ })).toHaveTextContent(
        "Epoch III doesn't fit this train (IV)"
      );
      expect(drawer.getByRole('button', { name: /61 84/ })).not.toHaveTextContent("doesn't fit");
    });

    it('moves the model', async () => {
      const question = await chooseUsed();
      expect(question.getByText(/Rapido, Settebello/)).toBeInTheDocument();
      expect(commands.assignRollingStockToElement).not.toHaveBeenCalled();
      await fireEvent.click(question.getByRole('button', { name: 'Move it here' }));
      await waitFor(() => expect(screen.queryByRole('dialog')).not.toBeInTheDocument());
      expect(commands.moveRollingStockToElement).toHaveBeenCalledExactlyOnceWith(
        'coach-slot',
        { owned_rolling_stock_id: 'used' },
        'en'
      );
      expect(commands.assignRollingStockToElement).not.toHaveBeenCalled();
    });

    it('keeps the model in both', async () => {
      const question = await chooseUsed();
      await fireEvent.click(question.getByRole('button', { name: 'Keep both' }));
      await waitFor(() => expect(screen.queryByRole('dialog')).not.toBeInTheDocument());
      expect(commands.assignRollingStockToElement).toHaveBeenCalledExactlyOnceWith(
        'coach-slot',
        { owned_rolling_stock_id: 'used' },
        'en'
      );
      expect(commands.moveRollingStockToElement).not.toHaveBeenCalled();
    });

    it.each(['Cancel', 'Escape'])('changes nothing after %s', async (way) => {
      const question = await chooseUsed();
      const cancel = question.getByRole('button', { name: 'Cancel' });
      if (way === 'Cancel') await fireEvent.click(cancel);
      else await fireEvent.keyDown(cancel, { key: 'Escape' });
      await waitFor(() => expect(screen.queryByRole('alertdialog')).not.toBeInTheDocument());
      expect(screen.getByRole('dialog')).toBeInTheDocument();
      expect(commands.assignRollingStockToElement).not.toHaveBeenCalled();
      expect(commands.moveRollingStockToElement).not.toHaveBeenCalled();
    });

    it('does not show models as free when their use is unknown', async () => {
      commands.getFormationUsages.mockRejectedValueOnce(new Error('Usage unavailable'));
      const drawer = await openDrawer();
      expect(await drawer.findByRole('alert')).toHaveTextContent('An unexpected error occurred.');
      expect(drawer.queryByRole('button', { name: /61 83/ })).not.toBeInTheDocument();
      await fireEvent.click(drawer.getByRole('button', { name: 'Retry' }));
      expect(await drawer.findByRole('button', { name: /61 83/ })).toHaveTextContent('In use');
    });
  });

  it('tries again when the models to assign cannot be loaded', async () => {
    getDepot.mockResolvedValueOnce({
      ok: false,
      error: { kind: 'database', message: 'Depot unavailable', retryable: true }
    });
    await renderPage(FormationPage);
    await fireEvent.click(screen.getAllByRole('button', { name: /^Assign a model/ })[0]);
    const drawer = within(screen.getByRole('dialog'));
    expect(await drawer.findByRole('alert')).toHaveTextContent(
      "The database can't be read or changed."
    );

    getDepot.mockResolvedValueOnce({ ok: true, data: { rollingStocks: [] } });
    await fireEvent.click(drawer.getByRole('button', { name: 'Retry' }));
    await waitFor(() => expect(drawer.queryByRole('alert')).not.toBeInTheDocument());
  });

  it('moves a vehicle from the menu', async () => {
    commands.reorderFormationElements.mockResolvedValue({});
    await renderPage(FormationPage);
    await chooseAction(/More actions: 2,/, 'Move forward');
    expect(commands.reorderFormationElements).toHaveBeenCalledExactlyOnceWith(
      'tee',
      {
        element_ids: ['coach-slot', 'loco-slot', 'sold-slot']
      },
      'en'
    );
  });

  it('warns once the only locomotive is not counted as powered', async () => {
    const unpowered = { ...elements[0], traction_override: -1, is_traction_slot: false };
    commands.setTractionOverride.mockResolvedValue(unpowered);
    await renderPage(FormationPage);
    commands.getTrainFormation.mockResolvedValue(
      makeDetail({ id: 'tee', elements: [unpowered, ...elements.slice(1)] })
    );
    await chooseAction(/More actions: 1,/, "Don't count as powered");
    expect(commands.setTractionOverride).toHaveBeenCalledWith(
      'loco-slot',
      {
        traction_override: -1
      },
      'en'
    );
    expect(await screen.findByText('No motorised vehicle')).toBeInTheDocument();
  });

  it('says when a vehicle was removed, or why it was not', async () => {
    commands.removeFormationElement.mockRejectedValueOnce(new Error('Locked'));
    await renderPage(FormationPage);
    await chooseAction(/More actions: 2,/, 'Remove from formation');
    await waitFor(() =>
      expect(toaster.error).toHaveBeenCalledWith('An unexpected error occurred.')
    );
    expect(toaster.success).not.toHaveBeenCalled();

    commands.removeFormationElement.mockResolvedValue(null);
    await chooseAction(/More actions: 2,/, 'Remove from formation');
    await waitFor(() => expect(toaster.success).toHaveBeenCalledOnce());
  });

  it('puts a removed vehicle back, and can try again', async () => {
    const removed = { formation_id: 'tee', element: { id: 'coach-slot' } };
    commands.removeFormationElement.mockResolvedValue(removed);
    commands.restoreFormationElement.mockRejectedValueOnce(new Error('Locked'));
    commands.restoreFormationElement.mockResolvedValue(elements[1]);
    await renderPage(FormationPage);
    await chooseAction(/More actions: 2,/, 'Remove from formation');
    const undo = {
      action: { label: 'Undo', onClick: expect.any(Function) },
      duration: expect.any(Number)
    };
    await waitFor(() =>
      expect(toaster.success).toHaveBeenCalledWith('Unit removed from formation', undo)
    );

    toaster.success.mock.lastCall?.[1].action.onClick();
    await waitFor(() => expect(toaster.error).toHaveBeenCalledWith(expect.any(String), undo));
    toaster.error.mock.lastCall?.[1].action.onClick();
    await waitFor(() =>
      expect(toaster.success).toHaveBeenLastCalledWith('Unit back in the formation')
    );
    expect(commands.restoreFormationElement.mock.calls).toEqual([
      [removed, 'en'],
      [removed, 'en']
    ]);
  });

  it('warns about the models and the years of another time', async () => {
    commands.getTrainFormation.mockResolvedValue(
      makeDetail({ id: 'tee', elements, epoch: 'VI', start_year: 1960, end_year: 1960 })
    );
    await renderPage(FormationPage);
    expect(screen.getByText("1960 doesn't fit epoch VI")).toBeInTheDocument();
    const [loco] = screen.getAllByRole('listitem');
    expect(loco).toHaveTextContent("Epoch IV doesn't fit this train (VI)");
    expect(screen.getByText(/Of another epoch: 1/)).toBeInTheDocument();
  });

  it('says that the train is out of date when it cannot be loaded after a change', async () => {
    commands.setTractionOverride.mockResolvedValue(elements[0]);
    await renderPage(FormationPage);
    commands.getTrainFormation.mockRejectedValue(new Error('Refresh failed'));
    await chooseAction(/More actions: 1,/, "Don't count as powered");
    await waitFor(() =>
      expect(toaster.error).toHaveBeenCalledWith('An unexpected error occurred.')
    );
    expect(screen.getByRole('heading', { level: 1 })).toHaveTextContent('TEE Settebello');
  });

  it('tries again when the prototypes cannot be loaded, and tells why one was not added', async () => {
    commands.getPrototypes.mockRejectedValueOnce(new Error('Prototypes unavailable'));
    commands.addFormationElement.mockRejectedValue(new Error('Not added'));
    await renderPage(FormationPage);
    await click('Add vehicle');
    const drawer = within(screen.getByRole('dialog'));
    expect(await drawer.findByRole('alert')).toHaveTextContent('An unexpected error occurred.');
    await click('Retry');
    await fireEvent.click(await screen.findByRole('button', { name: /Gran Confort.*In train: 2/ }));
    expect(await drawer.findByRole('alert')).toHaveTextContent('An unexpected error occurred.');
  });

  it('adds vehicles one after the other', async () => {
    commands.addFormationElement.mockResolvedValue([]);
    await renderPage(FormationPage);
    await click('Add vehicle');
    const option = await screen.findByRole('button', { name: /Gran Confort.*In train: 2/ });
    await fireEvent.click(option);
    await waitFor(() =>
      expect(commands.addFormationElement).toHaveBeenCalledExactlyOnceWith(
        'tee',
        {
          prototype_id: 'coach',
          owned_rolling_stock_id: null,
          match_rule: 'PROTOTYPE',
          count: 1,
          position: null
        },
        'en'
      )
    );
    expect(screen.getByRole('dialog')).toBeInTheDocument();
  });

  it('adds several vehicles after a certain one, and the next ones after them', async () => {
    commands.addFormationElement.mockImplementation(async () => {
      const added = ['new-1', 'new-2'].map((id) => makeElement({ id, prototype: coach }));
      commands.getTrainFormation.mockResolvedValue(
        makeDetail({ id: 'tee', elements: [elements[0], ...added, elements[1], elements[2]] })
      );
      return added;
    });
    await renderPage(FormationPage);
    await chooseAction(/More actions: 1,/, 'Add a vehicle after this one');
    const place = await screen.findByLabelText('Place in the train');
    expect(place).toHaveTextContent('After 1 · E.444');
    const quantity = screen.getByLabelText('Quantity');
    const option = await screen.findByRole('button', { name: /Gran Confort.*In train: 2/ });

    for (const wrong of ['0', '51', '1.5', '']) {
      await fireEvent.input(quantity, { target: { value: wrong } });
      expect(screen.getByText('From 1 to 50')).toBeInTheDocument();
      await fireEvent.click(option);
    }
    expect(commands.addFormationElement).not.toHaveBeenCalled();

    await fireEvent.input(quantity, { target: { value: '2' } });
    await fireEvent.click(option);
    await waitFor(() => expect(place).toHaveTextContent('After 3 · Gran Confort'));
    expect(quantity).toHaveValue(1);
    await fireEvent.click(option);
    await waitFor(() => expect(commands.addFormationElement).toHaveBeenCalledTimes(2));
    const args = commands.addFormationElement.mock.calls.map(([, args]) => args);
    expect(args).toMatchObject([
      { count: 2, position: 1 },
      { count: 1, position: 3 }
    ]);
  });

  it('creates a prototype that is not listed and adds it', async () => {
    commands.createPrototype.mockResolvedValue(makePrototype({ id: 'custom' }));
    commands.addFormationElement.mockResolvedValue([]);
    await renderPage(FormationPage);
    await click('Add vehicle');
    await fireEvent.input(await screen.findByRole('searchbox'), { target: { value: 'E.402' } });
    await click('Locomotive');
    await click('Not listed?');
    await click('Create and add');
    expect(screen.getByText('Choose a railway company')).toBeInTheDocument();
    await fireEvent.click(screen.getByLabelText(/Railway Company/));
    await fireEvent.click(await screen.findByRole('button', { name: 'FS' }));
    await click('Create and add');
    await waitFor(() =>
      expect(commands.addFormationElement).toHaveBeenCalledWith(
        'tee',
        {
          prototype_id: 'custom',
          owned_rolling_stock_id: null,
          match_rule: 'PROTOTYPE',
          count: 1,
          position: null
        },
        'en'
      )
    );
    expect(commands.createPrototype).toHaveBeenCalledWith(
      expect.objectContaining({
        railwayCompanyId: 'trn:railway-company:fs',
        seriesCode: 'E.402',
        category: 'LOCOMOTIVE',
        isMotorized: true
      }),
      'en'
    );
  });

  it('opens the copy of the formation', async () => {
    commands.duplicateTrainFormation.mockResolvedValue({ id: 'copy', name: 'TEE (2)' });
    await renderPage(FormationPage);
    await chooseAction('More actions', 'Duplicate Formation');
    await fireEvent.click(await screen.findByRole('button', { name: 'With models' }));
    await waitFor(() => expect(goto).toHaveBeenCalledWith('/train-formations/copy'));
    expect(commands.duplicateTrainFormation).toHaveBeenCalledExactlyOnceWith('tee', {
      with_models: true
    });
  });

  it('goes back to the list after deleting, but not when that fails', async () => {
    commands.deleteTrainFormation.mockRejectedValueOnce({ DatabaseError: { message: 'Locked' } });
    await renderPage(FormationPage);
    const confirm = async () => {
      await chooseAction('More actions', 'Delete Formation');
      await fireEvent.click(await screen.findByRole('button', { name: 'Delete' }));
    };
    await confirm();
    await waitFor(() =>
      expect(toaster.error).toHaveBeenCalledWith("The database can't be read or changed.")
    );
    expect(goto).not.toHaveBeenCalled();
    commands.deleteTrainFormation.mockResolvedValueOnce(null);
    await confirm();
    await waitFor(() => expect(goto).toHaveBeenCalledWith('/train-formations'));
  });

  describe('the sources', () => {
    const page = {
      id: 'page',
      title: 'Seat61',
      link: 'https://example.org/tee',
      note: 'With photos'
    };
    const book = { id: 'book', title: 'TEE book', link: null, note: null };
    beforeEach(() => {
      commands.getTrainFormation.mockResolvedValue(
        makeDetail({ id: 'tee', sources: [page, book] })
      );
    });

    it('opens the page of the one with a link', async () => {
      await renderPage(FormationPage);
      const list = within(screen.getByRole('region', { name: 'Sources' }));
      expect(list.getByText('With photos')).toBeInTheDocument();
      expect(list.queryByRole('button', { name: /^TEE book/ })).not.toBeInTheDocument();
      commands.openFormationSource.mockResolvedValueOnce(null);
      await click(/^Seat61/);
      expect(commands.openFormationSource).toHaveBeenCalledExactlyOnceWith('page');
      expect(toaster.error).not.toHaveBeenCalled();

      commands.openFormationSource.mockRejectedValueOnce(new Error('No browser'));
      await click(/^Seat61/);
      await waitFor(() => expect(toaster.error).toHaveBeenCalledOnce());
    });

    it('adds one, only with a title and a link to the web', async () => {
      commands.addFormationSource.mockResolvedValue(book);
      await renderPage(FormationPage);
      await click('Add source');
      const type = (label: RegExp | string, value: string) =>
        fireEvent.input(screen.getByLabelText(label), { target: { value } });
      await type('Link', 'file:///etc/passwd');
      await click('Save');
      expect(screen.getByText('Enter a title')).toBeInTheDocument();
      expect(
        screen.getByText('Enter a link that starts with http:// or https://')
      ).toBeInTheDocument();
      expect(commands.addFormationSource).not.toHaveBeenCalled();

      await type(/Title/, ' Timetable ');
      await type('Link', ' https://example.org ');
      await click('Save');
      await waitFor(() => expect(screen.queryByRole('dialog')).not.toBeInTheDocument());
      expect(commands.addFormationSource).toHaveBeenCalledExactlyOnceWith('tee', {
        title: 'Timetable',
        link: 'https://example.org',
        note: null
      });
    });

    it('changes and deletes one', async () => {
      commands.updateFormationSource.mockResolvedValue(page);
      commands.deleteFormationSource.mockResolvedValue(null);
      await renderPage(FormationPage);
      await click('Edit Seat61');
      await fireEvent.input(screen.getByLabelText('Link'), { target: { value: '' } });
      await click('Save');
      await waitFor(() => expect(screen.queryByRole('dialog')).not.toBeInTheDocument());
      expect(commands.updateFormationSource).toHaveBeenCalledExactlyOnceWith('page', {
        title: 'Seat61',
        link: null,
        note: 'With photos'
      });

      await click('Delete TEE book');
      expect(commands.deleteFormationSource).not.toHaveBeenCalled();
      await fireEvent.click(await screen.findByRole('button', { name: 'Delete' }));
      await waitFor(() => expect(commands.getTrainFormation).toHaveBeenCalledTimes(3));
      expect(commands.deleteFormationSource).toHaveBeenCalledExactlyOnceWith('book');
    });
  });
});

describe('routes/train-formations/missing/+page.svelte', () => {
  it('groups the missing models, and links to their trains', async () => {
    const inFamily = { ...coach, familyCode: 'Gran Confort' };
    commands.getMissingModels.mockResolvedValue([
      {
        prototypes: [inFamily, { ...inFamily, id: 'van', seriesCode: 'Vz' }],
        match_rule: 'FAMILY',
        count: 3,
        formations: [
          { formation_id: 'tee', formation_name: 'TEE', count: 2 },
          { formation_id: 'ic', formation_name: 'IC', count: 1 }
        ]
      },
      {
        prototypes: [inFamily],
        match_rule: 'PROTOTYPE',
        count: 1,
        formations: [{ formation_id: 'tee', formation_name: 'TEE', count: 1 }]
      }
    ]);
    await renderPage(MissingModelsPage);
    expect(screen.getByText('Any of the family Gran Confort')).toBeInTheDocument();
    expect(screen.getByText(/^Gran Confort, Vz · Passenger car/)).toBeInTheDocument();
    expect(screen.getAllByText('Gran Confort')).toHaveLength(1);
    const [link] = screen.getAllByRole('link', { name: 'TEE' });
    expect(link).toHaveAttribute('href', '/train-formations/tee');
    expect(link?.closest('li')).toHaveTextContent('TEE × 2');
  });

  it('tells when nothing is missing', async () => {
    commands.getMissingModels.mockResolvedValue([]);
    await renderPage(MissingModelsPage);
    expect(screen.getByText('No models are missing')).toBeInTheDocument();
  });

  it('can be loaded again after an error', async () => {
    commands.getMissingModels.mockRejectedValueOnce(new Error('No database'));
    await renderPage(MissingModelsPage);
    expect(await screen.findByRole('alert')).toBeInTheDocument();
    commands.getMissingModels.mockResolvedValue([]);
    await click('Retry');
    expect(await screen.findByText('No models are missing')).toBeInTheDocument();
  });
});
