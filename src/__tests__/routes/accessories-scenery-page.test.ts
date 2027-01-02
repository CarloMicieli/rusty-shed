import { beforeAll, beforeEach, describe, expect, it, vi } from 'vitest';
import { fireEvent, render, screen, waitFor, within } from '@testing-library/svelte';

const commands = vi.hoisted(() => ({
  getSceneryKitInventories: vi.fn(),
  getSceneryKitInventory: vi.fn(),
  getSceneryKitProducts: vi.fn(),
  getSceneryKitProduct: vi.fn(),
  searchSceneryKitProducts: vi.fn(),
  createSceneryKitInventory: vi.fn(),
  deleteSceneryKitInventory: vi.fn(),
  setSceneryKitItemQuantity: vi.fn(),
  createSceneryKitProduct: vi.fn(),
  updateSceneryKitProduct: vi.fn(),
  addSceneryKitItem: vi.fn(),
  addSceneryKitPurchase: vi.fn(),
  updateSceneryKitPurchase: vi.fn(),
  deleteSceneryKitPurchase: vi.fn(),
  getImage: vi.fn(),
  uploadImageBytes: vi.fn(),
  deleteImage: vi.fn(),
  getManufacturers: vi.fn(),
  getSellers: vi.fn()
}));
const toaster = vi.hoisted(() => ({ success: vi.fn(), error: vi.fn() }));

vi.mock('#lib/bindings.ts', async (importOriginal) => ({
  ...(await importOriginal<typeof import('#lib/bindings.ts')>()),
  commands
}));
vi.mock('#lib/state/global-drawers.svelte.ts', async (importOriginal) =>
  (await import('../mocks/global-drawers')).withGlobalDrawers(importOriginal)
);
vi.mock('#lib/toaster.ts', () => ({ toaster }));
vi.mock('@tauri-apps/plugin-fs', () => ({
  // How a JPEG starts
  readFile: vi.fn(() => Promise.resolve(new Uint8Array([0xff, 0xd8, 0xff])))
}));
vi.mock('@tauri-apps/plugin-dialog', () => ({
  open: vi.fn(() => Promise.resolve('/a/photo.png'))
}));
vi.mock('@tauri-apps/api/path', () => ({ homeDir: vi.fn(() => Promise.resolve('/home')) }));
vi.mock('@tauri-apps/api/core', () => ({
  invoke: vi.fn(),
  convertFileSrc: (path: string) => path
}));
vi.mock('@tauri-apps/api/event', () => ({ listen: vi.fn(() => Promise.resolve(() => {})) }));
vi.mock('cropperjs', () => {
  const selection = {
    $center: () => {},
    $toCanvas: () =>
      Promise.resolve({ toBlob: (done: BlobCallback) => done(new Blob([new Uint8Array([7])])) })
  };
  const image = { $ready: () => Promise.resolve(), $center: () => {} };
  return {
    default: class {
      getCropperCanvas = () => null;
      getCropperSelection = () => selection;
      getCropperImage = () => image;
      destroy = () => {};
    }
  };
});
import { settingsState } from '#lib/state/settings.svelte.ts';
import SceneryPage from '../../routes/accessories/scenery/+page.svelte';
import {
  makeFullProduct,
  makeItem,
  makeProduct,
  makePurchase
} from '../lib/features/scenery-inventory/fixtures';

const KIT = 'trn:scenery:faller:110';
const listItem = (id: string, name: string) => ({
  id,
  name,
  description: null,
  totalItems: 2,
  totalQuantity: 7
});

/** Hides the columns of the wide table, as the styles are not loaded here */
function narrowTable() {
  const style = document.createElement('style');
  style.textContent = 'td.hidden, th.hidden { display: none; }';
  document.head.append(style);
}

/** The headers of the products, or those of their groups */
const rowHeaders = (scope: 'row' | 'rowgroup' = 'row') =>
  screen.queryAllByRole('rowheader').filter((header) => header.getAttribute('scope') === scope);

async function renderPage() {
  render(SceneryPage);
  await waitFor(() => expect(screen.queryByRole('status')).not.toBeInTheDocument());
}

async function chooseAction(menu: string | RegExp, action: string) {
  const trigger = screen.getByRole('button', { name: menu });
  await fireEvent.pointerDown(trigger, { button: 0 });
  await fireEvent.click(trigger);
  const item = await screen.findByRole('menuitem', { name: action });
  await fireEvent.pointerUp(item);
  await fireEvent.click(item);
}

async function openPurchase() {
  await fireEvent.click(screen.getByRole('button', { name: 'Add purchase' }));
  const drawer = await screen.findByRole('dialog', { name: 'Add scenery purchase' });
  await within(drawer).findByLabelText(/Quantity/);
  return within(drawer);
}

async function openNewProduct() {
  const purchase = await openPurchase();
  await fireEvent.click(purchase.getByRole('button', { name: 'New product' }));
  const drawer = await screen.findByRole('dialog', { name: 'New product' });
  await within(drawer).findByLabelText(/Product code/);
  return within(drawer);
}

beforeAll(narrowTable);

describe('routes/accessories/scenery/+page.svelte', () => {
  beforeEach(() => {
    vi.clearAllMocks();
    settingsState.settings.favouriteScale = '';
    commands.getImage.mockResolvedValue(null);
    commands.uploadImageBytes.mockResolvedValue(null);
    commands.deleteImage.mockResolvedValue(null);
    commands.getSceneryKitInventories.mockResolvedValue([
      listItem('main', 'Main layout'),
      listItem('box', 'Paint box')
    ]);
    commands.getSceneryKitInventory.mockImplementation((id: string) =>
      Promise.resolve({
        id,
        name: id,
        description: null,
        items: [makeItem('110', 5), makeItem('paint', 2, { scale: 'NEUTRAL' })],
        purchases: [
          makePurchase('first', '110', '2026-01-31'),
          makePurchase('second', '110', '2026-03-01'),
          makePurchase('other', 'paint', '2026-02-01')
        ]
      })
    );
    commands.getSceneryKitProducts.mockResolvedValue([makeProduct('110'), makeProduct('paint')]);
    commands.getSceneryKitProduct.mockResolvedValue(makeFullProduct());
    commands.getManufacturers.mockResolvedValue([{ id: 'faller', name: 'Faller' }]);
    commands.getSellers.mockResolvedValue([]);
    commands.searchSceneryKitProducts.mockResolvedValue([]);
    for (const command of [
      'setSceneryKitItemQuantity',
      'deleteSceneryKitInventory',
      'updateSceneryKitProduct',
      'addSceneryKitItem',
      'addSceneryKitPurchase',
      'updateSceneryKitPurchase',
      'deleteSceneryKitPurchase'
    ] as const) {
      commands[command].mockResolvedValue(null);
    }
  });

  it('lists the products of the first inventory with their scale and stock', async () => {
    await renderPage();
    expect(commands.getSceneryKitInventory).toHaveBeenCalledExactlyOnceWith('main', 'en');
    expect(rowHeaders()).toHaveLength(2);
    expect(rowHeaders()[1]).toHaveTextContent('Neutral (no scale)');
    expect(screen.getByRole('button', { name: 'Change stock: Station 110, 5' })).toBeVisible();
  });

  it('invites to create the first inventory', async () => {
    commands.getSceneryKitInventories.mockResolvedValue([]);
    await renderPage();
    expect(screen.getByText('No scenery yet')).toBeInTheDocument();
  });

  it('shows a failure and tries again', async () => {
    commands.getSceneryKitInventory.mockRejectedValueOnce(new Error('Database unavailable'));
    render(SceneryPage);
    expect(await screen.findByRole('alert')).toHaveTextContent('An unexpected error occurred.');
    await fireEvent.click(screen.getByRole('button', { name: 'Retry' }));
    expect(await screen.findByRole('table')).toBeInTheDocument();
  });

  it('shows what the last search found, even when an earlier answer comes later', async () => {
    let finishFirst = (_ids: string[]) => {};
    commands.searchSceneryKitProducts.mockImplementation((query: string) =>
      query === 'sta'
        ? new Promise((resolve) => (finishFirst = resolve))
        : Promise.resolve(['trn:scenery:faller:paint'])
    );
    await renderPage();
    const box = screen.getByRole('searchbox');
    await fireEvent.input(box, { target: { value: 'sta' } });
    await waitFor(() =>
      expect(commands.searchSceneryKitProducts).toHaveBeenCalledWith('sta', 'en')
    );
    await fireEvent.input(box, { target: { value: 'paint' } });
    await waitFor(() => expect(rowHeaders()).toHaveLength(1));

    finishFirst([KIT]);
    await Promise.resolve();
    expect(rowHeaders()[0]).toHaveTextContent('Station paint');
  });

  it('clears a search that finds nothing', async () => {
    await renderPage();
    await fireEvent.input(screen.getByRole('searchbox'), { target: { value: 'nothing' } });
    await fireEvent.click(await screen.findByRole('button', { name: 'Clear all filters' }));
    expect(screen.getByRole('table')).toBeInTheDocument();
  });

  it('filters by group and by category, together with the search', async () => {
    commands.getSceneryKitInventory.mockResolvedValue({
      id: 'main',
      name: 'main',
      description: null,
      items: [
        makeItem('oak', 1, { category: 'TREES' }),
        makeItem('fern', 1, { category: 'PLANTS' }),
        makeItem('bus', 1, { category: 'BUSES' }),
        makeItem('paint', 1)
      ],
      purchases: []
    });
    commands.searchSceneryKitProducts.mockResolvedValue([
      'trn:scenery:faller:oak',
      'trn:scenery:faller:bus'
    ]);
    const codes = () => rowHeaders().map((row) => row.querySelector('.font-mono')?.textContent);
    const groups = () => rowHeaders('rowgroup').map((group) => group.textContent.trim());
    const choose = async (menu: string, option: string) => {
      const trigger = screen.getByRole('button', { name: new RegExp(`^${menu}`) });
      await fireEvent.click(trigger);
      await fireEvent.click(await screen.findByRole('checkbox', { name: option }));
      await fireEvent.click(trigger);
      await waitFor(() => expect(screen.queryByRole('checkbox')).not.toBeInTheDocument());
    };
    await renderPage();
    expect(groups()).toEqual(['Flora 2', 'Road vehicles 1', 'No category 1']);
    expect(rowHeaders()[0]).toHaveTextContent('Trees');

    await choose('Group', 'Flora');
    expect(codes()).toEqual(['oak', 'fern']);
    expect(groups()).toEqual(['Flora 2']);
    await fireEvent.input(screen.getByRole('searchbox'), { target: { value: 'o' } });
    await waitFor(() => expect(codes()).toEqual(['oak']));
    await fireEvent.click(screen.getByRole('button', { name: 'Clear all' }));
    await waitFor(() => expect(codes()).toHaveLength(4));

    await choose('Category', 'Buses');
    expect(codes()).toEqual(['bus']);
    await choose('Category', 'No category');
    expect(codes()).toEqual(['bus', 'paint']);
  });

  it('removes the category of a product', async () => {
    commands.getSceneryKitProduct.mockResolvedValue(makeFullProduct({ category: 'STATIONS' }));
    await renderPage();
    await chooseAction('More actions: Station 110', 'Edit product');
    const drawer = within(await screen.findByRole('dialog', { name: 'Edit product' }));
    const category = await drawer.findByLabelText('Category');
    expect(category).toHaveTextContent('Stations');
    await fireEvent.click(category);
    expect(await screen.findByText('Railway structures')).toBeInTheDocument();
    await fireEvent.click(screen.getByRole('button', { name: 'No category' }));
    await fireEvent.click(drawer.getByRole('button', { name: 'Save' }));
    await waitFor(() =>
      expect(commands.updateSceneryKitProduct).toHaveBeenCalledExactlyOnceWith(
        KIT,
        expect.objectContaining({ category: null })
      )
    );
  });

  it('tells each time a search fails', async () => {
    commands.searchSceneryKitProducts.mockRejectedValue(new Error('locked'));
    await renderPage();
    for (const [index, value] of ['sta', 'stat'].entries()) {
      await fireEvent.input(screen.getByRole('searchbox'), { target: { value } });
      await waitFor(() => expect(toaster.error).toHaveBeenCalledTimes(index + 1));
    }
    expect(toaster.error).toHaveBeenCalledWith({ title: 'The search failed' });
    expect(rowHeaders()).toHaveLength(2);
  });

  it('keeps the purchase open with the reason when it could not be saved', async () => {
    commands.updateSceneryKitPurchase.mockRejectedValue(new Error('locked'));
    await renderPage();
    await fireEvent.click(screen.getByRole('button', { name: /^Edit purchase: Station paint/ }));
    const drawer = within(await screen.findByRole('dialog', { name: 'Edit scenery purchase' }));
    await drawer.findByLabelText(/Quantity/);
    await fireEvent.click(drawer.getByRole('button', { name: 'Save' }));
    expect(await drawer.findByText(/: An unexpected error occurred\.$/)).toBeInTheDocument();
    expect(drawer.getByRole('button', { name: 'Save' })).toBeEnabled();
  });

  it('shows the purchases of one product in its details', async () => {
    await renderPage();
    await fireEvent.click(screen.getByRole('button', { name: 'Station 110' }));
    const drawer = within(await screen.findByRole('dialog', { name: 'Station 110' }));
    expect(drawer.getAllByRole('time').map((time) => time.getAttribute('datetime'))).toEqual([
      '2026-03-01',
      '2026-01-31'
    ]);
  });

  it.each(['0', '', '1.5'])('refuses a stock of "%s"', async (value) => {
    await renderPage();
    await fireEvent.click(screen.getByRole('button', { name: /^Change stock: Station 110/ }));
    await fireEvent.input(screen.getByLabelText('In stock'), { target: { value } });
    await fireEvent.click(screen.getByRole('button', { name: 'Save' }));
    expect(screen.getByRole('alert')).toHaveTextContent('greater than zero');
    expect(commands.setSceneryKitItemQuantity).not.toHaveBeenCalled();
  });

  it('refuses a stock above the maximum', async () => {
    await renderPage();
    await fireEvent.click(screen.getByRole('button', { name: /^Change stock: Station 110/ }));
    await fireEvent.input(screen.getByLabelText('In stock'), { target: { value: '1000001' } });
    await fireEvent.click(screen.getByRole('button', { name: 'Save' }));
    expect(screen.getByRole('alert')).toHaveTextContent('from 1 to 1,000,000');
    expect(commands.setSceneryKitItemQuantity).not.toHaveBeenCalled();
  });

  it('asks before it removes a product', async () => {
    await renderPage();
    await chooseAction('More actions: Station 110', 'Remove from inventory');
    const dialog = await screen.findByRole('alertdialog');
    expect(commands.setSceneryKitItemQuantity).not.toHaveBeenCalled();
    await fireEvent.click(within(dialog).getByRole('button', { name: 'Remove from inventory' }));
    await waitFor(() =>
      expect(commands.setSceneryKitItemQuantity).toHaveBeenCalledExactlyOnceWith({
        inventoryId: 'main',
        sceneryId: KIT,
        quantity: 0
      })
    );
  });

  it('adds a purchase with the price of all its units', async () => {
    await renderPage();
    await fireEvent.click(screen.getByRole('button', { name: 'Station 110' }));
    const details = within(await screen.findByRole('dialog', { name: 'Station 110' }));
    await fireEvent.click(details.getByRole('button', { name: 'Add purchase' }));
    const drawer = within(await screen.findByRole('dialog', { name: 'Add scenery purchase' }));
    await fireEvent.input(await drawer.findByLabelText(/Quantity/), { target: { value: '3' } });
    const price = drawer.getByLabelText(/Price/);
    await fireEvent.input(price, { target: { value: '19.99' } });
    await fireEvent.blur(price);
    await fireEvent.click(drawer.getByRole('button', { name: 'Add purchase' }));

    await waitFor(() =>
      expect(commands.addSceneryKitPurchase).toHaveBeenCalledExactlyOnceWith({
        inventoryId: 'main',
        sceneryId: KIT,
        quantity: 3,
        price: { amount: 5997, currency: 'EUR' },
        sellerId: null,
        purchaseDate: expect.stringMatching(/^\d{4}-\d{2}-\d{2}$/)
      })
    );
  });

  it('adds what the user already has, without a purchase', async () => {
    await renderPage();
    await fireEvent.click(screen.getByRole('button', { name: 'Add product' }));
    const drawer = within(await screen.findByRole('dialog', { name: 'Add product' }));
    await drawer.findByLabelText(/Product/);
    expect(drawer.queryByLabelText(/Price|Seller|Date/)).not.toBeInTheDocument();

    await fireEvent.input(drawer.getByLabelText(/Quantity/), { target: { value: '0' } });
    await fireEvent.click(drawer.getByRole('button', { name: 'Add product' }));
    await waitFor(() => expect(drawer.getByLabelText(/Product/)).toBeInvalid());
    expect(drawer.getByLabelText(/Quantity/)).toBeInvalid();
    expect(commands.addSceneryKitItem).not.toHaveBeenCalled();

    await fireEvent.click(drawer.getByLabelText(/Product/));
    await fireEvent.click(await screen.findByRole('button', { name: /^Station 110 · / }));
    await fireEvent.input(drawer.getByLabelText(/Quantity/), { target: { value: '3' } });
    commands.addSceneryKitItem.mockRejectedValueOnce(new Error('locked'));
    await fireEvent.click(drawer.getByRole('button', { name: 'Add product' }));
    expect(await drawer.findByText(/^Could not add the product/)).toBeInTheDocument();

    await fireEvent.click(drawer.getByRole('button', { name: 'Add product' }));
    await waitFor(() =>
      expect(commands.addSceneryKitItem).toHaveBeenLastCalledWith({
        inventoryId: 'main',
        sceneryId: KIT,
        quantity: 3
      })
    );
    await waitFor(() =>
      expect(screen.queryByRole('dialog', { name: 'Add product' })).not.toBeInTheDocument()
    );
    expect(commands.getSceneryKitInventory).toHaveBeenCalledTimes(2);
    expect(commands.addSceneryKitPurchase).not.toHaveBeenCalled();
  });

  it('opens the inventory created with the first purchase', async () => {
    commands.getSceneryKitInventories.mockResolvedValueOnce([]);
    commands.getSceneryKitInventories.mockResolvedValue([listItem('new', 'My scenery')]);
    await renderPage();
    const drawer = await openPurchase();
    await fireEvent.click(drawer.getByLabelText(/Product/));
    await fireEvent.click(await screen.findByRole('button', { name: /^Station 110 · / }));
    const price = drawer.getByLabelText(/Price/);
    await fireEvent.input(price, { target: { value: '10' } });
    await fireEvent.blur(price);
    await fireEvent.click(drawer.getByRole('button', { name: 'Add purchase' }));

    await waitFor(() =>
      expect(commands.addSceneryKitPurchase).toHaveBeenCalledExactlyOnceWith(
        expect.objectContaining({ inventoryId: null, newInventoryName: 'My scenery' })
      )
    );
    await waitFor(() =>
      expect(commands.getSceneryKitInventory).toHaveBeenCalledExactlyOnceWith('new', 'en')
    );
    // There is nothing to switch to
    expect(screen.queryByRole('button', { name: 'My scenery' })).not.toBeInTheDocument();
    expect(await screen.findByRole('button', { name: 'More actions' })).toBeInTheDocument();
  });

  it('keeps the total of an edited purchase', async () => {
    await renderPage();
    await fireEvent.click(
      screen.getAllByRole('button', { name: /^Edit purchase: Station 110/ })[1]
    );
    const drawer = within(await screen.findByRole('dialog', { name: 'Edit scenery purchase' }));
    await drawer.findByLabelText(/Quantity/);
    await fireEvent.click(drawer.getByRole('button', { name: 'Save' }));
    await waitFor(() =>
      expect(commands.updateSceneryKitPurchase).toHaveBeenCalledExactlyOnceWith(
        'first',
        expect.objectContaining({ quantity: 2, price: { amount: 5001, currency: 'EUR' } })
      )
    );
  });

  it('asks before it deletes a purchase', async () => {
    await renderPage();
    await fireEvent.click(screen.getByRole('button', { name: /^Delete purchase: Station paint/ }));
    const dialog = await screen.findByRole('alertdialog');
    expect(commands.deleteSceneryKitPurchase).not.toHaveBeenCalled();
    await fireEvent.click(within(dialog).getByRole('button', { name: 'Delete purchase' }));
    await waitFor(() =>
      expect(commands.deleteSceneryKitPurchase).toHaveBeenCalledExactlyOnceWith({
        inventoryId: 'main',
        purchaseId: 'other'
      })
    );
  });

  it('does not create a product before a scale is chosen', async () => {
    await renderPage();
    const drawer = await openNewProduct();
    await fireEvent.input(drawer.getByLabelText(/Product code/), { target: { value: '120' } });
    await fireEvent.click(drawer.getByRole('button', { name: 'Save' }));
    expect(
      await drawer.findByText('Choose a scale, or Neutral when there is none')
    ).toBeInTheDocument();
    expect(drawer.getByText('Description is required')).toBeInTheDocument();
    expect(commands.createSceneryKitProduct).not.toHaveBeenCalled();
  });

  it('starts a new product with the favourite scale', async () => {
    settingsState.settings.favouriteScale = 'N';
    await renderPage();
    const drawer = await openNewProduct();
    expect(drawer.getByLabelText(/Scale/)).toHaveTextContent('N (1:160)');
    expect(drawer.getByText(/^Choose Neutral for/)).toBeInTheDocument();
  });

  it('goes to the first wrong field of a purchase', async () => {
    await renderPage();
    const drawer = await openPurchase();
    await fireEvent.click(drawer.getByRole('button', { name: 'Add purchase' }));
    await waitFor(() => expect(drawer.getByLabelText('Product *')).toHaveFocus());
    expect(commands.addSceneryKitPurchase).not.toHaveBeenCalled();
  });

  it('goes to the missing description of the language in sight', async () => {
    await renderPage();
    const drawer = await openNewProduct();
    const write = (id: string, value: string) =>
      fireEvent.input(document.getElementById(id)!, { target: { value } });
    await fireEvent.click(drawer.getByRole('button', { name: 'Save' }));
    await waitFor(() => expect(drawer.getByLabelText(/Manufacturer/)).toBeInvalid());
    await waitFor(() => expect(drawer.getByLabelText(/Manufacturer/)).toHaveFocus());

    await fireEvent.click(drawer.getByLabelText(/Manufacturer/));
    await fireEvent.click(await screen.findByRole('button', { name: 'Faller' }));
    const scale = drawer.getByLabelText(/Scale/);
    await fireEvent.pointerDown(scale, { button: 0, pointerType: 'mouse' });
    await fireEvent.pointerUp(await screen.findByRole('option', { name: 'Neutral (no scale)' }));
    await write('scenery-product-code', '120');
    // English is wrong too, but Italian is the one on screen
    await write('scenery-details-en', 'Details');
    await write('scenery-details-it', 'Dettagli');
    const italian = drawer.getByRole('tab', { name: 'Italiano' });
    await fireEvent.click(italian);
    await waitFor(() => expect(italian).toHaveAttribute('aria-selected', 'true'));
    await fireEvent.click(drawer.getByRole('button', { name: 'Save' }));
    await waitFor(() => expect(document.getElementById('scenery-description-it')).toHaveFocus());

    // Once Italian is right, the form shows the language that is not
    await write('scenery-description-it', 'Acqua');
    await fireEvent.click(drawer.getByRole('button', { name: 'Save' }));
    await waitFor(() => expect(document.getElementById('scenery-description-en')).toHaveFocus());
  });

  it('creates a product after its missing fields are filled in', async () => {
    commands.createSceneryKitProduct.mockResolvedValue('trn:scenery:faller:120');
    await renderPage();
    const drawer = await openNewProduct();
    await fireEvent.click(drawer.getByRole('button', { name: 'Save' }));
    await drawer.findByText('Description is required');

    await fireEvent.click(drawer.getByLabelText(/Manufacturer/));
    await fireEvent.click(await screen.findByRole('button', { name: 'Faller' }));
    const scale = drawer.getByLabelText(/Scale/);
    await fireEvent.pointerDown(scale, { button: 0, pointerType: 'mouse' });
    await fireEvent.pointerUp(await screen.findByRole('option', { name: 'Neutral (no scale)' }));
    await fireEvent.input(drawer.getByLabelText(/Product code/), { target: { value: '120' } });
    await fireEvent.input(document.getElementById('scenery-description-en')!, {
      target: { value: 'Water' }
    });
    await fireEvent.input(document.getElementById('scenery-description-it')!, {
      target: { value: 'Acqua' }
    });
    await waitFor(() =>
      expect(drawer.queryByText('Description is required')).not.toBeInTheDocument()
    );
    await fireEvent.click(drawer.getByRole('button', { name: 'Save' }));

    await waitFor(() =>
      expect(commands.createSceneryKitProduct).toHaveBeenCalledExactlyOnceWith({
        manufacturerId: 'faller',
        productCode: '120',
        category: null,
        scale: 'NEUTRAL',
        lengthMm: null,
        widthMm: null,
        heightMm: null,
        deliveryDate: null,
        translations: [
          { lang: 'en', description: 'Water', details: null },
          { lang: 'it', description: 'Acqua', details: null }
        ]
      })
    );
  });

  it('saves an edited product and explains a code already in use', async () => {
    commands.updateSceneryKitProduct.mockRejectedValueOnce({
      Conflict: { message: 'duplicate', error_id: 'x' }
    });
    await renderPage();
    await chooseAction('More actions: Station 110', 'Edit product');
    const drawer = within(await screen.findByRole('dialog', { name: 'Edit product' }));
    const code = await drawer.findByLabelText(/Product code/);
    await fireEvent.input(code, { target: { value: '111' } });
    await fireEvent.click(drawer.getByRole('button', { name: 'Save' }));
    expect(
      await drawer.findByText('This manufacturer already has a product with this code')
    ).toBeInTheDocument();

    await fireEvent.click(drawer.getByRole('button', { name: 'Save' }));
    await waitFor(() => expect(commands.updateSceneryKitProduct).toHaveBeenCalledTimes(2));
    const { id, ...product } = makeFullProduct({ productCode: '111' });
    expect(commands.updateSceneryKitProduct).toHaveBeenLastCalledWith(id, product);
    await waitFor(() => expect(screen.queryByRole('dialog')).not.toBeInTheDocument());
  });

  it('closes only the product drawer on Escape', async () => {
    await renderPage();
    await openNewProduct();
    await fireEvent.keyDown(window, { key: 'Escape' });
    await waitFor(() =>
      expect(screen.queryByRole('dialog', { name: 'New product' })).not.toBeInTheDocument()
    );
    expect(screen.getByRole('dialog', { name: 'Add scenery purchase' })).toBeInTheDocument();
  });

  describe('the image in the details', () => {
    async function openDetails() {
      await renderPage();
      await fireEvent.click(screen.getByRole('button', { name: 'Station 110' }));
      return within(await screen.findByRole('dialog', { name: 'Station 110' }));
    }

    it('adds a cropped image and shows it', async () => {
      const details = await openDetails();
      commands.getImage.mockResolvedValue('/models/image.jpg');
      await fireEvent.click(details.getByRole('button', { name: 'Upload image' }));
      const confirm = await screen.findByRole('button', { name: 'Apply crop' });
      await waitFor(() => expect(confirm).toBeEnabled());
      await fireEvent.click(confirm);

      expect(await details.findByRole('button', { name: 'Change Image' })).toBeInTheDocument();
      expect(commands.uploadImageBytes).toHaveBeenCalledExactlyOnceWith({
        image: { kind: 'accessory', id: 'trn:scenery:faller:110' },
        fileName: 'photo.jpg',
        fileData: [7]
      });
      expect(screen.queryByRole('dialog', { name: 'Crop Image' })).not.toBeInTheDocument();
    });

    it('asks before it deletes the image', async () => {
      commands.getImage.mockResolvedValue('/models/image.jpg');
      const details = await openDetails();
      await fireEvent.click(await details.findByRole('button', { name: 'Delete image' }));
      const dialog = within(await screen.findByRole('alertdialog'));
      expect(commands.deleteImage).not.toHaveBeenCalled();
      await fireEvent.click(dialog.getByRole('button', { name: 'Delete image' }));

      expect(await details.findByRole('button', { name: 'Upload image' })).toBeInTheDocument();
      expect(commands.deleteImage).toHaveBeenCalledExactlyOnceWith({
        kind: 'accessory',
        id: 'trn:scenery:faller:110'
      });
    });

    it('closes only the crop dialog on Escape', async () => {
      const details = await openDetails();
      await fireEvent.click(details.getByRole('button', { name: 'Upload image' }));
      const crop = await screen.findByRole('dialog', { name: 'Crop Image' });
      await fireEvent.keyDown(crop, { key: 'Escape' });
      await waitFor(() => expect(crop).not.toBeInTheDocument());
      expect(screen.getByRole('dialog', { name: 'Station 110' })).toBeInTheDocument();
    });
  });
});
