import { cleanup, fireEvent, render, screen, waitFor, within } from '@testing-library/svelte';
import { beforeEach, describe, expect, it, vi } from 'vitest';
import { catalogueModel, storedModel } from '../../../collection/catalogue-fixture';
import { makeBook, owned } from '../publications/fixtures';

const commands = vi.hoisted(() => ({
  createManufacturer: vi.fn(),
  getManufacturers: vi.fn(),
  getSellers: vi.fn(),
  getDecoders: vi.fn(),
  createDecoder: vi.fn(),
  getPublications: vi.fn(),
  getMagazineSeries: vi.fn(),
  getRailwayTrackInventories: vi.fn(),
  getRailwayTrackProducts: vi.fn(),
  createRailwayTrackInventory: vi.fn(),
  createRailwayTrackProduct: vi.fn(),
  getSceneryKitInventories: vi.fn(),
  getSceneryKitProducts: vi.fn(),
  getSpareProducts: vi.fn(),
  createSpareProduct: vi.fn(),
  lookupCatalogueModel: vi.fn(),
  findStoredModel: vi.fn(),
  recordPurchase: vi.fn()
}));
const toaster = vi.hoisted(() => ({ success: vi.fn(), error: vi.fn() }));

vi.mock('#lib/bindings.ts', async (importOriginal) => ({
  ...(await importOriginal<typeof import('#lib/bindings.ts')>()),
  commands
}));
vi.mock('#lib/toaster.ts', () => ({ toaster }));
vi.mock('#lib/state/settings.svelte.ts', () => ({
  settingsState: { settings: { currency: 'EUR', favouriteScale: 'H0', powerMethod: 'DC' } }
}));
vi.mock('#lib/features/quick-add/QuickAddDrawer.svelte', async () => ({
  default: (await import('../../../stubs/QuickAddDrawerStub.svelte')).default
}));

import type { RecordPurchaseArgs_Deserialize } from '#lib/bindings.ts';
import Harness from './PurchaseDrawerHarness.svelte';

const spareProduct = {
  id: 'trn:spare-product:couplers',
  name: 'Close couplers',
  manufacturerId: 'trn:manufacturer:roco',
  manufacturerName: 'Roco',
  productCode: null,
  description: null,
  partType: 'COUPLERS',
  packageSize: 50,
  available: 0
};
const track = {
  track_id: 'trn:track:roco:42410',
  manufacturer_id: 'trn:manufacturer:roco',
  manufacturer_name: 'Roco',
  product_code: '42410',
  description: 'Straight',
  track_type: 'STRAIGHT',
  track_code: 'CODE_83',
  with_roadbed: false
};

const several = [
  { id: 'trn:track-inventory:layout', name: 'Layout' },
  { id: 'trn:track-inventory:box', name: 'Box' }
];

const onClose = vi.fn();
const onSaved = vi.fn();

const button = (name: string | RegExp) => screen.getByRole('button', { name });
const click = (name: string | RegExp) => fireEvent.click(button(name));
const items = () => screen.getAllByRole('listitem', { name: /^Item \d+$/ });

async function type(label: string, value: string) {
  const input = screen.getByLabelText(label);
  await fireEvent.input(input, { target: { value } });
  await fireEvent.blur(input);
}

/** Picks from a searchable list */
async function pick(label: string, option: string | RegExp) {
  await fireEvent.click(screen.getByLabelText(label));
  await fireEvent.click(await screen.findByRole('button', { name: option }));
}

/** Picks from a plain list */
async function select(label: string, option: string) {
  await fireEvent.click(screen.getByLabelText(label));
  await fireEvent.pointerUp(await screen.findByRole('option', { name: option }));
}

async function open() {
  render(Harness, { onClose, onSaved });
  await screen.findByRole('listitem', { name: 'Item 1' });
}

/** The button is inside the one that shows its tooltip */
const chooseEpoch = () => fireEvent.click(screen.getAllByRole('button', { name: 'IV' }).at(-1)!);

async function fillModel() {
  await pick('Manufacturer *', 'Roco');
  await type('Product Code *', '37858');
  await type('Description *', 'Diesel');
  await select('Category *', 'Locomotives');
  await chooseEpoch();
}

describe('PurchaseDrawer', () => {
  beforeEach(() => {
    cleanup();
    vi.resetAllMocks();
    commands.findStoredModel.mockResolvedValue(null);
    commands.getManufacturers.mockResolvedValue([{ id: 'trn:manufacturer:roco', name: 'Roco' }]);
    commands.getSellers.mockResolvedValue([{ id: 'trn:seller:shop', name: 'Shop' }]);
    commands.getDecoders.mockResolvedValue([
      {
        id: 'trn:decoder:roco:d1',
        manufacturerId: 'trn:manufacturer:roco',
        productCode: 'D1',
        decoderType: 'SOUND',
        protocol: 'DCC',
        decoderInterface: 'NEM_652'
      }
    ]);
    commands.getPublications.mockResolvedValue([
      makeBook('Steam'),
      makeBook('Diesel', owned()),
      {
        ...makeBook('Bought', owned()),
        purchase: {
          price: { amount: 100, currency: 'EUR' },
          sellerId: null,
          sellerName: null,
          purchaseDate: '2026-01-01'
        }
      }
    ]);
    commands.getMagazineSeries.mockResolvedValue([]);
    commands.getRailwayTrackInventories.mockResolvedValue([
      { id: 'trn:track-inventory:layout', name: 'Layout' }
    ]);
    commands.getRailwayTrackProducts.mockResolvedValue([track]);
    commands.getSceneryKitInventories.mockResolvedValue([]);
    commands.getSceneryKitProducts.mockResolvedValue([]);
    commands.getSpareProducts.mockResolvedValue([spareProduct]);
    commands.recordPurchase.mockResolvedValue(null);
  });

  it('goes to the first wrong field, also in an item that is folded', async () => {
    await open();
    await click('Add another item');
    await click('Add another item');
    expect(screen.queryByLabelText('Manufacturer *')).toHaveAttribute(
      'id',
      'purchase-item-3-manufacturer'
    );

    await click('Save purchase');

    await waitFor(() =>
      expect(document.getElementById('purchase-item-1-manufacturer')).toHaveFocus()
    );
  });

  it('records products of different kinds together', async () => {
    await open();
    await pick('Seller', 'Shop');
    await fillModel();
    await type('Price', '200.00');

    await click('Add another item');
    expect(items()).toHaveLength(2);
    // The first one shrinks to a summary
    expect(within(items()[0]).getByText('Roco 37858 Diesel')).toBeInTheDocument();
    await select('Product type *', 'Spare part');
    await pick('Product *', /Close couplers/);
    await type('Packages *', '2');
    await type('Price per package *', '8.00');
    expect(screen.getByText(/216\.00/)).toBeInTheDocument();

    await click('Save purchase');
    await waitFor(() => expect(onClose).toHaveBeenCalledOnce());
    expect(onSaved).toHaveBeenCalledOnce();
    expect(toaster.success).toHaveBeenCalledWith({ title: 'Purchase saved' });
    expect(commands.recordPurchase).toHaveBeenCalledExactlyOnceWith(
      expect.objectContaining({
        sellerId: 'trn:seller:shop',
        items: [
          expect.objectContaining({
            type: 'RAILWAY_MODEL',
            railwayModel: expect.objectContaining({
              manufacturerId: 'trn:manufacturer:roco',
              scale: 'H0',
              epoch: 'IV',
              powerMethod: 'DC'
            }) as unknown,
            priceAmount: 20000
          }),
          {
            type: 'SPARE_PART',
            spareProductId: 'trn:spare-product:couplers',
            quantity: 2,
            unitPrice: { amount: 800, currency: 'EUR' }
          }
        ]
      })
    );
  });

  it('fills in models from the catalogue, each with its own scale and its vehicles', async () => {
    commands.lookupCatalogueModel.mockImplementation(({ productCode }: { productCode: string }) =>
      Promise.resolve({
        ...catalogueModel,
        manufacturerId: 'trn:manufacturer:roco',
        productCode,
        scale: productCode === '1' ? 'N' : 'H0'
      })
    );
    const lookUp = async (code: string) => {
      await pick('Manufacturer *', 'Roco');
      await type('Product Code *', code);
      await click('Look up in catalogue');
      await screen.findByText('Vehicles that come with the model: 1');
    };
    await open();
    expect(screen.getByText(/saved without its vehicles/)).toBeInTheDocument();

    await lookUp('1');
    // The only model decides what is shared
    expect(screen.queryByText(/^Unlike the other models/)).not.toBeInTheDocument();
    await click('Add another item');
    await lookUp('2');
    expect(screen.getByText(/^Unlike the other models.* H0.*, DC\.$/)).toBeInTheDocument();

    await click('Save purchase');
    await waitFor(() => expect(onClose).toHaveBeenCalledOnce());
    const [[args]] = commands.recordPurchase.mock.calls as [[RecordPurchaseArgs_Deserialize]];
    const models = args.items.map((item) =>
      item.type === 'RAILWAY_MODEL' ? item.railwayModel : null
    );
    expect(models).toMatchObject([
      { productCode: '1', scale: 'N', rollingStocks: [{ rollingStockType: 'POWER_CAR' }] },
      { productCode: '2', scale: 'H0', rollingStocks: [{ rollingStockType: 'POWER_CAR' }] }
    ]);
  });

  it('keeps the details of a model closed until they are asked for', async () => {
    await open();
    await fillModel();
    expect(screen.queryByLabelText('Notes (optional)')).not.toBeInTheDocument();

    await click(/^More details/);
    await select('Purchase Condition (optional)', 'Pre-owned');
    await select('Box Condition (optional)', 'No Box');
    await type('Notes (optional)', 'One buffer is missing');
    await click('More details');
    expect(screen.getByRole('button', { name: /^More details/ })).toHaveTextContent(
      'Pre-owned · No Box · One buffer is missing'
    );

    await click('Save purchase');
    await waitFor(() => expect(commands.recordPurchase).toHaveBeenCalledOnce());
    const args = commands.recordPurchase.mock.calls[0][0] as RecordPurchaseArgs_Deserialize;
    expect(args.items).toMatchObject([
      {
        purchaseCondition: 'PRE_OWNED',
        modelCondition: null,
        boxCondition: 'NO_BOX',
        notes: 'One buffer is missing',
        preorder: null
      }
    ]);
  });

  it('records a preorder, and shows a deposit that is too high', async () => {
    await open();
    await fillModel();
    await click(/^More details/);
    await click('Preorder');
    await type('Total Preorder Price', '90.00');
    await type('Deposit Amount', '100.00');
    await click('More details');
    await click('Save purchase');

    // The section opens again for the message
    expect(await screen.findByRole('alert')).toHaveTextContent(
      "The deposit can't be higher than the total price."
    );
    expect(commands.recordPurchase).not.toHaveBeenCalled();
    await waitFor(() => expect(screen.getByLabelText('Deposit Amount')).toHaveFocus());

    await type('Deposit Amount', '10.00');
    await click('Save purchase');
    await waitFor(() => expect(commands.recordPurchase).toHaveBeenCalledOnce());
    const args = commands.recordPurchase.mock.calls[0][0] as RecordPurchaseArgs_Deserialize;
    expect(args.items).toMatchObject([
      { priceAmount: 9000, preorder: { depositAmount: 1000, expectedDate: null } }
    ]);
  });

  it('adds a manufacturer that was typed, which the next item can have, too', async () => {
    commands.createManufacturer.mockResolvedValue({
      id: 'trn:manufacturer:small-maker',
      name: 'Small maker'
    });
    await open();
    await fireEvent.click(screen.getByLabelText('Manufacturer *'));
    const search = await screen.findByPlaceholderText(/Search or/);
    await fireEvent.input(search, { target: { value: 'Small maker' } });
    await fireEvent.keyDown(search, { key: 'Enter' });
    await waitFor(() =>
      expect(screen.getByLabelText('Manufacturer *')).toHaveTextContent('Small maker')
    );

    await click('Add another item');
    await pick('Manufacturer *', 'Small maker');
    expect(commands.createManufacturer).toHaveBeenCalledOnce();
  });

  it('shows a stored model, and gives back what was entered for another code', async () => {
    commands.findStoredModel.mockImplementation((_manufacturer: string, code: string) =>
      Promise.resolve(
        code === '1680'
          ? storedModel([{ collectionItemId: 'trn:collection-item:first', isPreorder: false }])
          : null
      )
    );
    await open();
    await fillModel();

    await type('Product Code *', '1680');
    expect(await screen.findByText(/You own 1 of these/)).toBeInTheDocument();
    expect(screen.getByLabelText('Description *')).toHaveValue('Set of two railcars');
    expect(screen.getByLabelText('Description *')).toBeDisabled();

    await type('Product Code *', '37858');
    await waitFor(() => expect(screen.getByLabelText('Description *')).toHaveValue('Diesel'));
    expect(screen.getByLabelText('Description *')).toBeEnabled();
    expect(screen.queryByText(/You own/)).not.toBeInTheDocument();
  });

  it('sends another currency, and keeps the form when there is no exchange rate', async () => {
    commands.recordPurchase.mockRejectedValueOnce({
      ExchangeRateUnavailable: { reason: 'UNREACHABLE', message: 'offline', error_id: 'ERR-1' }
    });
    await open();
    expect(screen.queryByText(/Converted to EUR/)).not.toBeInTheDocument();
    await select('Currency', 'USD ($)');
    expect(screen.getByText(/Converted to EUR/)).toBeInTheDocument();
    await fillModel();
    await type('Price', '200.00');

    await click('Save purchase');
    expect(
      await screen.findByText(/^The exchange rate could not be downloaded/)
    ).toBeInTheDocument();
    expect(onClose).not.toHaveBeenCalled();
    expect(screen.getByLabelText('Product Code *')).toHaveValue('37858');

    await click('Save purchase');
    await waitFor(() => expect(onClose).toHaveBeenCalledOnce());
    expect(commands.recordPurchase).toHaveBeenLastCalledWith(
      expect.objectContaining({
        items: [expect.objectContaining({ priceAmount: 20000, priceCurrency: 'USD' })]
      })
    );
  });

  it('closes without asking when nothing was changed, also the second time', async () => {
    await open();
    await click('Cancel');
    expect(screen.queryByRole('alertdialog')).not.toBeInTheDocument();
    expect(onClose).toHaveBeenCalledOnce();

    cleanup();
    await open();
    await fireEvent.keyDown(window, { key: 'Escape' });
    expect(screen.queryByRole('alertdialog')).not.toBeInTheDocument();
    expect(onClose).toHaveBeenCalledTimes(2);
  });

  it('asks before losing a change, but not once it was undone', async () => {
    await open();
    await type('Description *', 'Diesel');
    await click('Cancel');
    expect(await screen.findByRole('alertdialog')).toBeInTheDocument();
    expect(onClose).not.toHaveBeenCalled();
    await click('Keep editing');

    await type('Description *', '');
    await select('Product type *', 'Track');
    await select('Product type *', 'Railway model');
    await click('Add another item');
    await fireEvent.click(within(items()[1]).getByRole('button', { name: 'Remove item' }));
    await click('Cancel');
    expect(screen.queryByRole('alertdialog')).not.toBeInTheDocument();
    expect(onClose).toHaveBeenCalledOnce();
  });

  it('asks on Escape while a price is being typed', async () => {
    await open();
    const price = screen.getByLabelText('Price');
    price.focus();
    await fireEvent.input(price, { target: { value: '12.50' } });
    await fireEvent.keyDown(price, { key: 'Escape' });
    expect(await screen.findByRole('alertdialog')).toBeInTheDocument();
    expect(onClose).not.toHaveBeenCalled();
  });

  it('duplicates and removes items, but never the last one', async () => {
    await open();
    expect(screen.queryByRole('button', { name: 'Remove item' })).not.toBeInTheDocument();
    await fillModel();
    await click('Duplicate item');
    expect(items()).toHaveLength(2);
    // The same model twice is rare: more often it is another one of the series
    expect(screen.getByLabelText('Product Code *')).toHaveValue('');
    expect(screen.getByLabelText('Description *')).toHaveValue('Diesel');
    await fireEvent.click(within(items()[0]).getByRole('button', { name: 'Remove item' }));
    expect(items()).toHaveLength(1);
    expect(screen.getByLabelText('Product Code *')).toHaveValue('');
  });

  it('opens the items to correct', async () => {
    await open();
    await click('Add another item');
    await select('Product type *', 'Decoder');
    // Closed by hand
    await click(/2\. Decoder/);
    expect(screen.queryByLabelText('Product *')).not.toBeInTheDocument();

    await click('Save purchase');
    expect(await screen.findByText('Manufacturer is required')).toBeInTheDocument();
    await waitFor(() => expect(screen.getByLabelText('Manufacturer *')).toHaveFocus());
    expect(screen.getByText('Price must be greater than zero')).toBeInTheDocument();
    expect(commands.recordPurchase).not.toHaveBeenCalled();
  });

  it('keeps what was entered when it cannot be saved', async () => {
    commands.recordPurchase.mockRejectedValue({
      Conflict: { message: 'Already recorded', error_id: 'ERR-1' }
    });
    await open();
    await fillModel();
    await click('Save purchase');
    expect(await screen.findByText(/^Nothing was saved: /)).toBeInTheDocument();
    expect(screen.getByLabelText('Product Code *')).toHaveValue('37858');
    expect(onClose).not.toHaveBeenCalled();
    expect(onSaved).not.toHaveBeenCalled();

    commands.recordPurchase.mockResolvedValue(null);
    await click('Save purchase');
    await waitFor(() => expect(onSaved).toHaveBeenCalledOnce());
  });

  it.each([
    'getSellers',
    'getPublications',
    'getRailwayTrackInventories',
    'getSceneryKitProducts'
  ] as const)('cannot be saved when a list is missing, until it is loaded: %s', async (list) => {
    commands[list].mockRejectedValueOnce(new Error('Database unavailable'));
    render(Harness, { onClose, onSaved });
    expect(await screen.findByText('Could not load the form')).toBeInTheDocument();
    expect(button('Save purchase')).toBeDisabled();

    await click('Retry');
    expect(await screen.findByRole('listitem', { name: 'Item 1' })).toBeInTheDocument();
    expect(button('Save purchase')).toBeEnabled();
  });

  it('offers a publication only once', async () => {
    await open();
    await select('Product type *', 'Publication');
    expect(screen.queryByLabelText('Quantity *')).not.toBeInTheDocument();
    await fireEvent.click(screen.getByLabelText('Product *'));
    await screen.findByRole('button', { name: 'Diesel' });
    expect(screen.queryByRole('button', { name: 'Bought' })).not.toBeInTheDocument();
    await fireEvent.click(screen.getByRole('button', { name: 'Steam' }));

    await click('Add another item');
    await select('Product type *', 'Publication');
    await fireEvent.click(screen.getByLabelText('Product *'));
    await screen.findByRole('button', { name: 'Diesel' });
    expect(screen.queryByRole('button', { name: 'Steam' })).not.toBeInTheDocument();
  });

  it('chooses the only inventory, and asks for scale and power method only with models', async () => {
    await open();
    expect(screen.getByLabelText('Default Scale *')).toBeInTheDocument();
    for (const kind of ['Track', 'Scenery']) {
      await select('Product type *', kind);
      expect(screen.queryByLabelText('Inventory *')).not.toBeInTheDocument();
      expect(screen.queryByLabelText('Default Scale *')).not.toBeInTheDocument();
    }
  });

  it.each([
    ['the only inventory', [{ id: 'layout', name: 'Layout' }], { inventoryId: 'layout' }],
    ['the first inventory to create', [], { inventoryId: null, newInventoryName: 'My track' }]
  ])('saves tracks in %s', async (_name, inventories, expected) => {
    commands.getRailwayTrackInventories.mockResolvedValue(inventories);
    await open();
    await select('Product type *', 'Track');
    await pick('Product *', /Straight/);
    await type('Unit Price *', '3');
    await click('Save purchase');
    await waitFor(() => expect(commands.recordPurchase).toHaveBeenCalledOnce());
    const [args] = commands.recordPurchase.mock.calls[0] as [RecordPurchaseArgs_Deserialize];
    expect(args.items).toEqual([
      expect.objectContaining({ type: 'TRACK', trackId: track.track_id, ...expected })
    ]);
  });

  it('chooses an inventory among several, or a new one', async () => {
    commands.getRailwayTrackInventories.mockResolvedValue(several);
    commands.createRailwayTrackInventory
      .mockRejectedValueOnce(new Error('Disk full'))
      .mockResolvedValue('trn:track-inventory:new');
    await open();
    await select('Product type *', 'Track');
    expect(screen.getByLabelText('Inventory *')).not.toHaveTextContent('Layout');
    await click('New inventory');
    const dialog = within(await screen.findByRole('dialog', { name: /Create track inventory/i }));
    await fireEvent.input(dialog.getAllByRole('textbox')[0], { target: { value: 'Attic' } });
    await fireEvent.click(dialog.getByRole('button', { name: /^Create/ }));
    expect(await dialog.findByText(/: An unexpected error occurred\.$/)).toBeInTheDocument();

    await fireEvent.click(dialog.getByRole('button', { name: /^Create/ }));
    await waitFor(() => expect(screen.getByLabelText('Inventory *')).toHaveTextContent('Attic'));
  });

  it('closes only the inventory dialog on Escape', async () => {
    commands.getRailwayTrackInventories.mockResolvedValue(several);
    await open();
    await select('Product type *', 'Track');
    await click('New inventory');
    const dialog = await screen.findByRole('dialog', { name: /Create track inventory/i });
    await fireEvent.keyDown(within(dialog).getAllByRole('textbox')[0], { key: 'Escape' });
    await waitFor(() => expect(dialog).not.toBeInTheDocument());
    expect(onClose).not.toHaveBeenCalled();
    expect(screen.queryByRole('alertdialog')).not.toBeInTheDocument();
  });

  it('chooses the product created for an item', async () => {
    commands.createSpareProduct.mockImplementation(() => {
      commands.getSpareProducts.mockResolvedValue([
        spareProduct,
        { ...spareProduct, id: 'trn:spare-product:new', name: 'Short couplers' }
      ]);
      return Promise.resolve('trn:spare-product:new');
    });
    await open();
    await select('Product type *', 'Spare part');
    await click('New product');
    const drawer = within(await screen.findByRole('dialog', { name: 'New product' }));
    await fireEvent.input(await drawer.findByLabelText('Name *'), {
      target: { value: 'Short couplers' }
    });
    await fireEvent.click(drawer.getByLabelText('Manufacturer *'));
    await fireEvent.click(await screen.findByRole('button', { name: 'Roco' }));
    await fireEvent.input(drawer.getByLabelText('Pieces per package *'), {
      target: { value: '10' }
    });
    await fireEvent.click(drawer.getByRole('button', { name: 'Save' }));
    await waitFor(() =>
      expect(screen.getByLabelText('Product *')).toHaveTextContent('Short couplers')
    );
  });

  it('adds a decoder that is not in the list', async () => {
    const created = {
      manufacturerId: 'trn:manufacturer:roco',
      productCode: 'MS 450',
      decoderType: 'PLAIN',
      protocol: 'DCC',
      decoderInterface: 'PLUX_22'
    };
    commands.createDecoder.mockImplementation(() => {
      commands.getDecoders.mockResolvedValue([{ id: 'trn:decoder:roco:ms-450', ...created }]);
      return Promise.resolve('trn:decoder:roco:ms-450');
    });
    await open();
    await select('Product type *', 'Decoder');
    await click('New product');
    const drawer = within(await screen.findByRole('dialog', { name: 'Add decoder' }));
    await fireEvent.click(await drawer.findByLabelText('Manufacturer *'));
    await fireEvent.click(await screen.findByRole('button', { name: 'Roco' }));
    await fireEvent.click(drawer.getByRole('button', { name: 'Save' }));
    expect(commands.createDecoder).not.toHaveBeenCalled();
    expect(drawer.getByText('Choose the interface of the decoder')).toBeInTheDocument();

    await fireEvent.input(drawer.getByLabelText('Product code *'), {
      target: { value: ' MS 450 ' }
    });
    await select('Interface *', 'PluX 22');
    await fireEvent.click(drawer.getByRole('button', { name: 'Save' }));

    await waitFor(() =>
      expect(screen.getByLabelText('Product *')).toHaveTextContent('Roco MS 450 · PluX 22')
    );
    expect(commands.createDecoder).toHaveBeenCalledWith(created);
  });

  it('tells when a created product cannot be listed', async () => {
    vi.spyOn(console, 'error').mockImplementation(() => {});
    commands.createSpareProduct.mockImplementation(() => {
      commands.getSpareProducts.mockRejectedValue(new Error('Database unavailable'));
      return Promise.resolve('trn:spare-product:new');
    });
    await open();
    await select('Product type *', 'Spare part');
    await click('New product');
    const drawer = within(await screen.findByRole('dialog', { name: 'New product' }));
    await fireEvent.input(await drawer.findByLabelText('Name *'), { target: { value: 'New' } });
    await fireEvent.click(drawer.getByLabelText('Manufacturer *'));
    await fireEvent.click(await screen.findByRole('button', { name: 'Roco' }));
    await fireEvent.input(drawer.getByLabelText('Pieces per package *'), {
      target: { value: '10' }
    });
    await fireEvent.click(drawer.getByRole('button', { name: 'Save' }));
    expect(await screen.findByText('Could not load the form')).toBeInTheDocument();
    // What was entered is still there
    expect(screen.getByLabelText('Product *')).toBeInTheDocument();
  });

  it('chooses the manufacturer and the seller that were just added', async () => {
    await open();
    await click('Add manufacturer');
    await click('quick-form-success');
    await waitFor(() => expect(toaster.success).toHaveBeenCalledOnce());
    await click('Add seller');
    await click('quick-form-success');
    await waitFor(() => expect(toaster.success).toHaveBeenCalledTimes(2));

    await type('Product Code *', '1');
    await type('Description *', 'Diesel');
    await select('Category *', 'Locomotives');
    await chooseEpoch();
    await click('Save purchase');
    await waitFor(() =>
      expect(commands.recordPurchase).toHaveBeenCalledExactlyOnceWith(
        expect.objectContaining({
          sellerId: 'trn:seller:new-party',
          items: [
            expect.objectContaining({
              railwayModel: expect.objectContaining({
                manufacturerId: 'trn:manufacturer:new-maker'
              }) as unknown
            })
          ]
        })
      )
    );
  });
});
