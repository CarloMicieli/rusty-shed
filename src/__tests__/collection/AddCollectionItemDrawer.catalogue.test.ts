import { cleanup, render, screen, waitFor, within } from '@testing-library/svelte';
import userEvent from '@testing-library/user-event';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { page } from '$app/state';
import * as m from '#lib/paraglide/messages.js';
import { catalogueDetails, catalogueModel, storedModel } from './catalogue-fixture';
import { makeLivery, makePrototype } from '../lib/features/prototypes/fixtures';

const commands = vi.hoisted(() => ({
  getManufacturers: vi.fn(),
  getRailwayCompanies: vi.fn(),
  getSellers: vi.fn(),
  getPrototypes: vi.fn(),
  getLiveries: vi.fn(),
  lookupCatalogueModel: vi.fn(),
  findStoredModel: vi.fn()
}));
const collectionState = vi.hoisted(() => ({ addRailwayModel: vi.fn() }));

vi.mock('#lib/features/prototypes/PrototypeLibrary.svelte.ts', async (importOriginal) =>
  (await import('../mocks/prototype-library')).withPrototypeLibrary(importOriginal)
);
vi.mock('#lib/bindings.ts', async (importOriginal) => ({
  ...(await importOriginal<typeof import('#lib/bindings.ts')>()),
  commands
}));
vi.mock('#lib/features/collecting/CollectionState.svelte.ts', () => ({
  getCollectionContext: () => collectionState
}));

// Submits for real, unlike the shared mock, so that Superforms validates the form
vi.mock('$app/forms', () => ({
  applyAction: async (result: { status: number; data: unknown }) =>
    Object.assign(page, { status: result.status, form: result.data }),
  deserialize: vi.fn(),
  enhance: (form: HTMLFormElement, submit: (input: unknown) => unknown) => {
    const onSubmit = (event: Event) => {
      event.preventDefault();
      void submit({
        action: new URL('http://localhost/'),
        formData: new FormData(form),
        formElement: form,
        controller: new AbortController(),
        submitter: null,
        cancel: () => {}
      });
    };
    form.addEventListener('submit', onSubmit);
    return { destroy: () => form.removeEventListener('submit', onSubmit) };
  }
}));

import Harness from './AddCollectionItemDrawerHarness.svelte';
import { toaster } from '#lib/toaster.ts';
import { settingsState } from '#lib/state/settings.svelte.ts';

/** Opens the drawer and picks ACME 1680, leaving the rest empty. */
async function openWithModelCode() {
  const user = userEvent.setup();
  const onSuccess = vi.fn();
  render(Harness, { onSuccess });
  await waitFor(() => expect(commands.getManufacturers).toHaveBeenCalled());

  await user.click(await screen.findByRole('button', { name: /^manufacturer/i }));
  await user.click(await screen.findByRole('button', { name: /ACME/ }));
  await user.type(codeInput(), '1680');
  return { user, onSuccess };
}

const codeInput = () => document.querySelector<HTMLInputElement>('#model-info-product-code')!;
const descriptionInput = () => document.querySelector<HTMLInputElement>('#model-info-description')!;
const lookupButton = () => screen.getByRole('button', { name: m.catalogue_lookup_button() });

describe('AddCollectionItemDrawer catalogue lookup', () => {
  beforeEach(() => {
    vi.clearAllMocks();
    commands.getManufacturers.mockResolvedValue([{ id: 'trn:manufacturer:acme', name: 'ACME' }]);
    commands.getRailwayCompanies.mockResolvedValue([{ id: 'trn:railway-company:fs', name: 'FS' }]);
    commands.getSellers.mockResolvedValue([]);
    commands.getPrototypes.mockResolvedValue([]);
    commands.getLiveries.mockResolvedValue([]);
    commands.lookupCatalogueModel.mockResolvedValue(catalogueModel);
    commands.findStoredModel.mockResolvedValue(null);
    collectionState.addRailwayModel.mockResolvedValue({
      ok: true,
      data: { modelAlreadyExisted: false, filledDetails: [] }
    });
  });

  afterEach(() => {
    cleanup();
    vi.restoreAllMocks();
  });

  it('needs a manufacturer and a product code', async () => {
    render(Harness, { onSuccess: vi.fn() });

    expect(lookupButton()).toBeDisabled();
    expect(screen.getByText(m.catalogue_lookup_hint())).toBeInTheDocument();
  });

  it('fills in the form, and saves only when it is submitted', async () => {
    const { user, onSuccess } = await openWithModelCode();
    await user.click(lookupButton());

    expect(await screen.findByText(m.catalogue_lookup_success())).toBeInTheDocument();
    expect(commands.lookupCatalogueModel).toHaveBeenCalledWith({
      manufacturerId: 'trn:manufacturer:acme',
      productCode: '1680'
    });
    expect(descriptionInput().value).toBe(catalogueModel.description);
    expect(await screen.findByText('ALe 601')).toBeInTheDocument();
    expect(screen.getByText('315 mm')).toBeInTheDocument();
    expect(collectionState.addRailwayModel).not.toHaveBeenCalled();

    await user.click(screen.getByRole('button', { name: m.add_model_submit() }));

    await waitFor(() => expect(onSuccess).toHaveBeenCalled());
    const { railwayModel } = collectionState.addRailwayModel.mock.calls[0][0];
    expect(railwayModel).toMatchObject({
      manufacturerId: 'trn:manufacturer:acme',
      productCode: '1680',
      description: catalogueModel.descriptions,
      details: catalogueModel.details,
      deliveryDate: '2019/05',
      availabilityStatus: 'DISCONTINUED'
    });
    expect(railwayModel.rollingStocks[0]).toEqual({
      prototype: {
        kind: 'described',
        railwayCompanyId: 'trn:railway-company:fs',
        category: 'ELECTRIC_MULTIPLE_UNIT',
        seriesCode: 'ALe 601',
        series: null,
        language: 'en'
      },
      livery: { kind: 'described', name: 'TEE', language: 'en' },
      rollingStockType: 'POWER_CAR',
      serviceLevel: null,
      friendlyName: null,
      roadNumber: null,
      depot: catalogueDetails.depot,
      isDummy: catalogueDetails.isDummy,
      control: catalogueDetails.control,
      dccInterface: catalogueDetails.dccInterface,
      lengthOverBuffers: catalogueDetails.lengthOverBuffers,
      technicalSpecifications: catalogueDetails.technicalSpecifications
    });
  });

  it('duplicates a vehicle, and asks for its road number', async () => {
    const { user, onSuccess } = await openWithModelCode();
    await user.click(lookupButton());
    const roadNumber = await screen.findByLabelText(m.add_model_road_number());
    await user.type(roadNumber, '001');
    await user.click(screen.getByRole('button', { name: m.add_model_duplicate_rolling_stock() }));

    const roadNumbers = screen.getAllByLabelText(m.add_model_road_number());
    expect(roadNumbers).toHaveLength(2);
    expect(roadNumbers[1]).toHaveValue('');
    await waitFor(() => expect(roadNumbers[1]).toHaveFocus());
    await user.type(roadNumbers[1], '002');
    await user.click(screen.getByRole('button', { name: m.add_model_submit() }));

    await waitFor(() => expect(onSuccess).toHaveBeenCalled());
    const [first, second] =
      collectionState.addRailwayModel.mock.calls[0][0].railwayModel.rollingStocks;
    expect(first.roadNumber).toBe('001');
    expect(second).toEqual({ ...first, roadNumber: '002' });
  });

  it('links what is already in the library', async () => {
    const prototype = makePrototype({
      id: 'trn:prototype:fs-ale601',
      railwayCompanyId: 'trn:railway-company:fs',
      category: 'ELECTRIC_MULTIPLE_UNIT',
      seriesCode: 'ALe 601',
      rollingStockType: 'POWER_CAR'
    });
    const livery = makeLivery({ id: 'trn:livery:fs-tee', name: 'TEE' });
    commands.getPrototypes.mockResolvedValue([prototype]);
    commands.getLiveries.mockResolvedValue([livery]);
    commands.lookupCatalogueModel.mockResolvedValue({
      ...catalogueModel,
      rollingStocks: [{ ...catalogueModel.rollingStocks[0], prototype, livery }]
    });
    const { user, onSuccess } = await openWithModelCode();
    await user.click(lookupButton());
    await screen.findByText(m.catalogue_lookup_success());
    await user.click(screen.getByRole('button', { name: m.add_model_submit() }));

    await waitFor(() => expect(onSuccess).toHaveBeenCalled());
    expect(
      collectionState.addRailwayModel.mock.calls[0][0].railwayModel.rollingStocks[0]
    ).toMatchObject({
      prototype: { kind: 'existing', id: prototype.id },
      livery: { kind: 'existing', id: livery.id },
      // As the prototype
      rollingStockType: null
    });
  });

  it('keeps the form when saving fails', async () => {
    collectionState.addRailwayModel.mockResolvedValue({
      ok: false,
      error: { kind: 'database', message: 'locked', retryable: true }
    });
    const { user, onSuccess } = await openWithModelCode();
    await user.click(lookupButton());
    await screen.findByText(m.catalogue_lookup_success());

    await user.click(screen.getByRole('button', { name: m.add_model_submit() }));
    await waitFor(() => expect(collectionState.addRailwayModel).toHaveBeenCalledOnce());
    await new Promise((resolve) => setTimeout(resolve, 50));

    expect(descriptionInput().value).toBe(catalogueModel.description);
    expect(screen.getByText('ALe 601')).toBeInTheDocument();
    expect(screen.getByRole('alert')).toHaveTextContent("The database can't be read or changed.");
    expect(onSuccess).not.toHaveBeenCalled();
  });

  it.each([
    [{ modelAlreadyExisted: false, filledDetails: [] }, 'success', m.add_model_success()],
    [
      { modelAlreadyExisted: true, filledDetails: ['deliveryDate'] },
      'info',
      m.add_model_missing_details_filled({
        code: '1680',
        details: m.railway_model_field_delivery_date()
      })
    ]
  ] as const)('tells what became of the model: %o', async (data, kind, message) => {
    const toast = vi.spyOn(toaster, kind).mockReturnValue('toast');
    collectionState.addRailwayModel.mockResolvedValue({ ok: true, data });
    const { user, onSuccess } = await openWithModelCode();
    await user.click(lookupButton());
    await screen.findByText(m.catalogue_lookup_success());

    await user.click(screen.getByRole('button', { name: m.add_model_submit() }));

    await waitFor(() => expect(onSuccess).toHaveBeenCalledOnce());
    expect(toast).toHaveBeenCalledExactlyOnceWith(message, expect.anything());
  });

  it('makes the user choose the category the catalogue does not tell', async () => {
    commands.lookupCatalogueModel.mockResolvedValue({
      ...catalogueModel,
      rollingStocks: [{ ...catalogueModel.rollingStocks[0], category: null, subcategory: null }]
    });
    const { user } = await openWithModelCode();
    await user.click(lookupButton());
    await screen.findByText(m.catalogue_lookup_success());

    await user.click(screen.getByRole('button', { name: m.add_model_submit() }));

    expect(await screen.findByText(m.add_model_validation_rs_category())).toBeInTheDocument();
    expect(collectionState.addRailwayModel).not.toHaveBeenCalled();
  });

  it.each([
    [{ kind: 'notFound' }, m.catalogue_lookup_error_not_found()],
    [{ kind: 'unreachable', message: 'x' }, m.catalogue_lookup_error_unreachable()],

    [
      { kind: 'unknownRailwayCompany', name: 'NS' },
      m.catalogue_lookup_error_unknown_company({ name: 'NS' })
    ],
    [new Error('boom'), m.catalogue_lookup_error_internal()]
  ])('explains %o and leaves the form as it is', async (error, message) => {
    commands.lookupCatalogueModel.mockRejectedValue(error);
    const { user } = await openWithModelCode();
    await user.type(descriptionInput(), 'Mine');
    await user.click(lookupButton());

    expect(await screen.findByText(message)).toBeInTheDocument();
    expect(descriptionInput().value).toBe('Mine');
  });

  it('asks before replacing the details already entered', async () => {
    const confirm = vi.fn().mockReturnValueOnce(false).mockReturnValueOnce(true);
    vi.stubGlobal('confirm', confirm);
    const { user } = await openWithModelCode();
    await user.type(descriptionInput(), 'Mine');

    await user.click(lookupButton());
    await waitFor(() => expect(confirm).toHaveBeenCalledOnce());
    expect(descriptionInput().value).toBe('Mine');

    await user.click(lookupButton());
    await waitFor(() => expect(descriptionInput().value).toBe(catalogueModel.description));
    vi.unstubAllGlobals();
  });

  describe('with a favourite scale and power method', () => {
    const initial = settingsState.settings;
    const select = (name: string) => screen.getByRole('combobox', { name: new RegExp(name, 'i') });

    beforeEach(() => {
      settingsState.settings = { ...initial, favouriteScale: 'N', powerMethod: 'AC' };
    });

    afterEach(() => {
      settingsState.settings = initial;
      vi.unstubAllGlobals();
    });

    it('starts with them', async () => {
      render(Harness, { onSuccess: vi.fn() });

      await waitFor(() => expect(select(m.wishlist_modal_scale())).toHaveTextContent(/^N \(/));
      expect(select(m.wishlist_modal_power_method())).toHaveTextContent('AC');
    });

    it('starts with no scale when none was chosen', async () => {
      settingsState.settings = { ...initial, favouriteScale: '' };
      render(Harness, { onSuccess: vi.fn() });

      await waitFor(() => expect(commands.getManufacturers).toHaveBeenCalled());
      expect(select(m.wishlist_modal_scale())).toHaveTextContent('—');
    });

    it('replaces them with those of the catalogue without asking', async () => {
      const confirm = vi.fn();
      vi.stubGlobal('confirm', confirm);
      const { user } = await openWithModelCode();
      await user.click(lookupButton());

      await waitFor(() => expect(descriptionInput().value).toBe(catalogueModel.description));
      expect(confirm).not.toHaveBeenCalled();
      expect(select(m.wishlist_modal_scale())).toHaveTextContent(/^H0 \(/);
    });

    it('keeps what was entered when the settings change', async () => {
      await openWithModelCode();
      settingsState.settings = { ...settingsState.settings, theme: 'steampunk-light' };
      await new Promise((resolve) => setTimeout(resolve));

      expect(codeInput().value).toBe('1680');
    });
  });

  describe('submitted with empty fields', () => {
    const submit = () => screen.getByRole('button', { name: m.add_model_submit() });

    it('marks the manufacturer and moves the focus to it', async () => {
      const user = userEvent.setup();
      render(Harness, { onSuccess: vi.fn() });
      const manufacturer = await screen.findByRole('button', { name: /^manufacturer/i });

      await user.click(submit());

      await waitFor(() => expect(manufacturer).toHaveAttribute('aria-invalid', 'true'));
      expect(manufacturer).toHaveAccessibleDescription(m.add_model_validation_manufacturer());
      await waitFor(() => expect(manufacturer).toHaveFocus());
    });

    it('moves the focus to the epochs when only they are missing', async () => {
      const { user } = await openWithModelCode();
      await user.click(lookupButton());
      await screen.findByText(m.catalogue_lookup_success());
      const epochs = screen.getByRole('group', { name: /epoch/i });
      for (const epoch of catalogueModel.epoch.split('/')) {
        await user.click(within(epochs).getByText(epoch, { exact: true }));
      }

      await user.click(submit());

      await waitFor(() =>
        expect(epochs).toHaveAccessibleDescription(m.add_model_validation_epoch())
      );
      await waitFor(() => expect(within(epochs).getByText('I', { exact: true })).toHaveFocus());
    });
  });

  it('marks the scale and the power method as required', () => {
    render(Harness, { onSuccess: vi.fn() });

    for (const label of [m.wishlist_modal_scale(), m.wishlist_modal_power_method()]) {
      expect(screen.getByText(`${label} *`)).toBeInTheDocument();
    }
  });

  it('ignores an answer for a product code that was changed meanwhile', async () => {
    let answer: (model: typeof catalogueModel) => void = () => {};
    commands.lookupCatalogueModel.mockReturnValue(new Promise((resolve) => (answer = resolve)));
    const { user } = await openWithModelCode();
    await user.click(lookupButton());
    expect(await screen.findByText(m.catalogue_lookup_loading())).toBeInTheDocument();

    await user.type(codeInput(), '9');
    answer(catalogueModel);
    await new Promise((resolve) => setTimeout(resolve));

    expect(codeInput().value).toBe('16809');
    expect(descriptionInput().value).toBe('');
    expect(screen.queryByText(m.catalogue_lookup_success())).not.toBeInTheDocument();
    expect(lookupButton()).toBeEnabled();
  });

  it('tells how many copies of a stored model there are, and only shows its details', async () => {
    commands.findStoredModel.mockResolvedValue(
      storedModel([
        { collectionItemId: 'trn:collection-item:first', isPreorder: false },
        { collectionItemId: 'trn:collection-item:second', isPreorder: false },
        { collectionItemId: 'trn:collection-item:third', isPreorder: true }
      ])
    );
    const info = vi.spyOn(toaster, 'info');
    collectionState.addRailwayModel.mockResolvedValue({
      ok: true,
      data: { modelAlreadyExisted: true, filledDetails: [] }
    });
    const { user, onSuccess } = await openWithModelCode();

    expect(
      await screen.findByText(new RegExp(m.stored_model_owned({ count: 2 })))
    ).toHaveTextContent(m.stored_model_preordered({ count: 1 }));
    expect(screen.getByRole('link', { name: m.stored_model_show() })).toHaveAttribute(
      'href',
      '/collection/first'
    );
    expect(descriptionInput()).toHaveValue('Set of two railcars');
    expect(descriptionInput()).toBeDisabled();
    expect(codeInput()).toBeEnabled();
    expect(
      screen.queryByRole('button', { name: m.catalogue_lookup_button() })
    ).not.toBeInTheDocument();

    await user.click(screen.getByRole('button', { name: m.add_model_submit() }));

    await waitFor(() => expect(onSuccess).toHaveBeenCalled());
    const { railwayModel } = collectionState.addRailwayModel.mock.calls[0][0];
    // The text stays in its language, and isn't saved as a translation
    expect(railwayModel).toMatchObject({
      description: { en: null, it: 'Set of two railcars', de: null, fr: null },
      rollingStocks: []
    });
    expect(info).not.toHaveBeenCalled();
  });

  it('gives back what was entered when the code is no longer of a stored model', async () => {
    commands.findStoredModel.mockImplementation((_manufacturer: string, code: string) =>
      Promise.resolve(code === '1680' ? storedModel([]) : null)
    );
    const user = userEvent.setup();
    render(Harness, { onSuccess: vi.fn() });
    await user.type(descriptionInput(), 'Mine');
    await user.click(await screen.findByRole('button', { name: /^manufacturer/i }));
    await user.click(await screen.findByRole('button', { name: /ACME/ }));
    await user.type(codeInput(), '1680');

    expect(await screen.findByText(m.stored_model_known())).toBeInTheDocument();
    expect(screen.queryByRole('link', { name: m.stored_model_show() })).not.toBeInTheDocument();
    expect(descriptionInput()).toHaveValue('Set of two railcars');

    await user.type(codeInput(), '9');

    await waitFor(() => expect(descriptionInput()).toHaveValue('Mine'));
    expect(descriptionInput()).toBeEnabled();
    expect(screen.queryByText(m.stored_model_known())).not.toBeInTheDocument();
    expect(lookupButton()).toBeEnabled();
  });

  it('asks for the description that a stored model lacks', async () => {
    commands.findStoredModel.mockResolvedValue(storedModel([], ''));
    await openWithModelCode();

    expect(await screen.findByText(m.stored_model_known())).toBeInTheDocument();
    expect(descriptionInput()).toBeEnabled();
  });
});
