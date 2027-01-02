import { beforeAll, beforeEach, describe, expect, it, vi } from 'vitest';
import { cleanup, fireEvent, render, screen, waitFor, within } from '@testing-library/svelte';

const commands = vi.hoisted(() => ({
  getRailwayTrackInventories: vi.fn(),
  getRailwayTrackInventory: vi.fn(),
  getRailwayTrackProducts: vi.fn(),
  getSellers: vi.fn(),
  getImage: vi.fn(),
  uploadImageBytes: vi.fn(),
  deleteImage: vi.fn(),
  getManufacturers: vi.fn(),
  createRailwayTrackProduct: vi.fn(),
  updateRailwayTrackProduct: vi.fn(),
  addRailwayTrackItem: vi.fn(),
  addRailwayTrackPurchase: vi.fn(),
  updateRailwayTrackPurchase: vi.fn(),
  deleteRailwayTrackPurchase: vi.fn(),
  setRailwayTrackItemQuantities: vi.fn(),
  deleteRailwayTrackInventory: vi.fn()
}));
const toaster = vi.hoisted(() => ({ success: vi.fn(), error: vi.fn() }));

vi.mock('#lib/bindings.ts', () => ({ commands }));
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

import RailwayTracksPage from '../../routes/accessories/tracks/+page.svelte';
import { makeTrackItem, makeTrackPurchase } from '../lib/features/track-inventory/fixtures';
import TrackDetailsDrawer from '#lib/features/track-inventory/components/TrackDetailsDrawer.svelte';

const listItem = (id: string, name: string) => ({
  id,
  name,
  description: null,
  total_items: 2,
  total_quantity: 7
});

/** Hides the columns of the wide table, as the styles are not loaded here */
function narrowTable() {
  const style = document.createElement('style');
  style.textContent = 'td.hidden, th.hidden { display: none; }';
  document.head.append(style);
}

async function renderPage() {
  render(RailwayTracksPage);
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

async function chooseManufacturer(dialog: ReturnType<typeof within>, name: string) {
  await fireEvent.click(dialog.getByLabelText(/Manufacturer/));
  await fireEvent.click(await screen.findByRole('button', { name }));
}

beforeAll(narrowTable);

describe('routes/accessories/tracks/+page.svelte', () => {
  beforeEach(() => {
    vi.clearAllMocks();
    commands.getImage.mockResolvedValue(null);
    commands.uploadImageBytes.mockResolvedValue(null);
    commands.deleteImage.mockResolvedValue(null);
    commands.getRailwayTrackInventories.mockResolvedValue([
      listItem('main', 'Main layout'),
      listItem('yard', 'Yard')
    ]);
    commands.getRailwayTrackInventory.mockImplementation((id: string) =>
      Promise.resolve({
        id,
        name: id,
        description: null,
        items: [makeTrackItem('42410', 5, 0), makeTrackItem('42425', 2, 10)],
        purchases: [
          makeTrackPurchase('42410', '2026-01-31', 1000),
          makeTrackPurchase('42425', '2026-03-01', 2500)
        ]
      })
    );
    commands.getRailwayTrackProducts.mockResolvedValue([
      makeTrackItem('42410', 0, 0).track_product
    ]);
    commands.getSellers.mockResolvedValue([]);
    commands.getManufacturers.mockResolvedValue([{ id: 'roco', name: 'Roco' }]);
    commands.setRailwayTrackItemQuantities.mockResolvedValue(null);
    commands.deleteRailwayTrackInventory.mockResolvedValue(null);
    commands.updateRailwayTrackPurchase.mockResolvedValue(null);
    commands.deleteRailwayTrackPurchase.mockResolvedValue(null);
  });

  it('opens the first inventory, with the pieces to buy first', async () => {
    await renderPage();
    expect(commands.getRailwayTrackInventory).toHaveBeenCalledExactlyOnceWith('main', 'en');
    expect(screen.getAllByRole('rowheader').map((cell) => cell.textContent)).toEqual([
      expect.stringMatching(/^\s*Straight track\s+2\s*$/),
      expect.stringContaining('42425'),
      expect.stringContaining('42410')
    ]);
    expect(
      screen.getByRole('button', { name: 'Edit quantities: Straight 42425' })
    ).toHaveTextContent(/^2\s*\/10\s*·\s*8 missing$/);
  });

  it('lists the newest purchase first, on the day it was made', async () => {
    await renderPage();
    const purchases = within(screen.getByRole('region', { name: 'Purchase History' }));
    expect(purchases.getAllByRole('time').map((time) => time.getAttribute('datetime'))).toEqual([
      '2026-03-01',
      '2026-01-31'
    ]);
    expect(purchases.getByText(/35[.,]00/)).toBeInTheDocument();
  });

  it('shows the empty state when no inventories exist', async () => {
    commands.getRailwayTrackInventories.mockResolvedValue([]);
    await renderPage();
    expect(screen.getByText('No track yet')).toBeInTheDocument();
  });

  it('creates the inventory with the first product, which can be a new one', async () => {
    commands.getRailwayTrackInventories.mockResolvedValueOnce([]);
    commands.getRailwayTrackInventories.mockResolvedValue([listItem('new', 'My track')]);
    commands.createRailwayTrackProduct.mockResolvedValue('trn:track:new');
    commands.addRailwayTrackItem.mockResolvedValue(null);
    await renderPage();
    await fireEvent.click(screen.getByRole('button', { name: 'Add first piece' }));
    const drawer = within(await screen.findByRole('dialog', { name: 'Add product' }));
    await fireEvent.click(await drawer.findByRole('button', { name: 'New product' }));

    const product = makeTrackItem('new', 0, 0, 'Brand new turnout').track_product;
    commands.getRailwayTrackProducts.mockResolvedValue([product]);
    const dialog = within(await screen.findByRole('dialog', { name: 'Create track product' }));
    await chooseManufacturer(dialog, 'Roco');
    await fireEvent.input(dialog.getByLabelText(/Product Code/), { target: { value: 'new' } });
    await fireEvent.input(dialog.getByLabelText(/Description/), { target: { value: 'Turnout' } });
    await fireEvent.click(dialog.getByRole('button', { name: 'Create product' }));
    await waitFor(() =>
      expect(drawer.getByLabelText(/Product/)).toHaveTextContent('Brand new turnout')
    );

    await fireEvent.input(drawer.getByLabelText(/Quantity/), { target: { value: '12' } });
    await fireEvent.click(drawer.getByRole('button', { name: 'Add product' }));
    await waitFor(() =>
      expect(commands.addRailwayTrackItem).toHaveBeenCalledExactlyOnceWith({
        inventoryId: null,
        newInventoryName: 'My track',
        trackId: product.track_id,
        quantity: 12
      })
    );
    await waitFor(() =>
      expect(commands.getRailwayTrackInventory).toHaveBeenCalledExactlyOnceWith('new', 'en')
    );
    expect(commands.addRailwayTrackPurchase).not.toHaveBeenCalled();
  });

  it('switches between inventories only when there are several', async () => {
    commands.getRailwayTrackInventories.mockResolvedValue([listItem('main', 'Main layout')]);
    await renderPage();
    expect(screen.queryByRole('button', { name: 'Main layout' })).not.toBeInTheDocument();
    await chooseAction('More actions', 'Create inventory');
    expect(await screen.findByRole('dialog')).toBeInTheDocument();
  });

  it.each(['getRailwayTrackInventories', 'getRailwayTrackInventory'] as const)(
    'shows a failed %s and tries again',
    async (command) => {
      commands[command].mockRejectedValueOnce(new Error('Track database unavailable'));
      render(RailwayTracksPage);
      expect(await screen.findByRole('alert')).toHaveTextContent('An unexpected error occurred.');

      await fireEvent.click(screen.getByRole('button', { name: 'Retry' }));
      expect(await screen.findByRole('table')).toBeInTheDocument();
    }
  );

  it.each(['getRailwayTrackInventories', 'getRailwayTrackInventory'] as const)(
    'explains the error without the text of the backend when %s is rejected by a command',
    async (command) => {
      commands[command].mockRejectedValueOnce({
        DatabaseError: { message: 'disk I/O error', error_id: 'ERR-1' }
      });
      render(RailwayTracksPage);

      const alert = await screen.findByRole('alert');
      expect(alert).toHaveTextContent("The database can't be read or changed.");
      expect(alert).not.toHaveTextContent('disk I/O error');
    }
  );

  it('ignores a late failure of an inventory no longer selected', async () => {
    await renderPage();
    const answer = commands.getRailwayTrackInventory.getMockImplementation()!;
    let failYard = () => {};
    commands.getRailwayTrackInventory.mockImplementation((id: string) =>
      id === 'yard'
        ? new Promise((_, reject) => (failYard = () => reject(new Error('Yard is broken'))))
        : answer(id)
    );
    await fireEvent.click(screen.getByRole('button', { name: /Yard/ }));
    await fireEvent.click(screen.getByRole('button', { name: /Main layout/ }));
    expect(await screen.findByRole('table')).toBeInTheDocument();
    failYard();
    await new Promise((resolve) => setTimeout(resolve, 0));
    expect(screen.queryByRole('alert')).not.toBeInTheDocument();
    expect(screen.getByRole('table')).toBeInTheDocument();
  });

  it('keeps the inventory selected last when an earlier one loads late', async () => {
    await renderPage();
    const answer = commands.getRailwayTrackInventory.getMockImplementation()!;
    let finishYard = () => {};
    commands.getRailwayTrackInventory.mockImplementation((id: string) =>
      id === 'yard'
        ? new Promise((resolve) => (finishYard = () => resolve({ ...answer(id), items: [] })))
        : answer(id)
    );
    await fireEvent.click(screen.getByRole('button', { name: /Yard/ }));
    await fireEvent.click(screen.getByRole('button', { name: /Main layout/ }));
    expect(await screen.findByRole('table')).toBeInTheDocument();
    finishYard();
    await Promise.resolve();
    expect(screen.getByRole('table')).toBeInTheDocument();
  });

  it('shows the last answer when an inventory is selected again before its first one', async () => {
    await renderPage();
    const answer = commands.getRailwayTrackInventory.getMockImplementation()!;
    const answers: (() => void)[] = [];
    commands.getRailwayTrackInventory.mockImplementation(async (id: string) => {
      const view = await answer(id);
      const description = `${id} answer ${answers.length + 1}`;
      return new Promise((resolve) => answers.push(() => resolve({ ...view, description })));
    });
    for (const name of [/Yard/, /Main layout/, /Yard/]) {
      await fireEvent.click(screen.getByRole('button', { name }));
      await vi.advanceTimersByTimeAsync(0);
    }
    answers[2]();
    expect(await screen.findByText('yard answer 3')).toBeInTheDocument();
    answers[0]();
    answers[1]();
    await vi.advanceTimersByTimeAsync(0);
    expect(screen.getByText('yard answer 3')).toBeInTheDocument();
  });

  it('searches and clears a search that finds nothing', async () => {
    await renderPage();
    await fireEvent.input(screen.getByRole('searchbox'), { target: { value: 'nothing' } });
    expect(screen.queryByRole('table')).not.toBeInTheDocument();
    await fireEvent.click(screen.getByRole('button', { name: 'Clear all filters' }));
    expect(screen.getByRole('table')).toBeInTheDocument();
  });

  it('saves only the quantity that changed', async () => {
    await renderPage();
    await fireEvent.click(screen.getByRole('button', { name: 'Edit quantities: Straight 42425' }));
    await fireEvent.input(screen.getByLabelText('Have'), { target: { value: '9' } });
    await fireEvent.click(screen.getByRole('button', { name: 'Save' }));
    await waitFor(() => expect(screen.queryByRole('dialog')).not.toBeInTheDocument());
    expect(commands.setRailwayTrackItemQuantities).toHaveBeenCalledExactlyOnceWith({
      inventoryId: 'main',
      trackId: 'trn:track:42425',
      quantity: 9
    });
  });

  it.each([
    ['Have', '0'],
    ['Have', ''],
    ['Need', '-1'],
    ['Need', '1.5']
  ])('refuses %s = "%s"', async (field, value) => {
    await renderPage();
    await fireEvent.click(screen.getByRole('button', { name: 'Edit quantities: Straight 42425' }));
    await fireEvent.input(screen.getByLabelText(field), { target: { value } });
    await fireEvent.click(screen.getByRole('button', { name: 'Save' }));
    expect(screen.getByRole('alert')).toHaveTextContent('Use whole numbers');
    expect(commands.setRailwayTrackItemQuantities).not.toHaveBeenCalled();
  });

  it.each([
    ['Have', '1000001'],
    ['Have', '99999999999999999999'],
    ['Need', '88888888888']
  ])('refuses %s = "%s", above the maximum', async (field, value) => {
    await renderPage();
    await fireEvent.click(screen.getByRole('button', { name: 'Edit quantities: Straight 42425' }));
    await fireEvent.input(screen.getByLabelText(field), { target: { value } });
    await fireEvent.click(screen.getByRole('button', { name: 'Save' }));
    expect(screen.getByRole('alert')).toHaveTextContent('from 1 to 1,000,000');
    expect(commands.setRailwayTrackItemQuantities).not.toHaveBeenCalled();
  });

  it('accepts the maximum in stock and no need', async () => {
    await renderPage();
    await fireEvent.click(screen.getByRole('button', { name: 'Edit quantities: Straight 42425' }));
    await fireEvent.input(screen.getByLabelText('Have'), { target: { value: '1000000' } });
    await fireEvent.input(screen.getByLabelText('Need'), { target: { value: '0' } });
    await fireEvent.click(screen.getByRole('button', { name: 'Save' }));
    await waitFor(() => expect(screen.queryByRole('dialog')).not.toBeInTheDocument());
    expect(commands.setRailwayTrackItemQuantities).toHaveBeenCalledExactlyOnceWith(
      expect.objectContaining({ quantity: 1_000_000 })
    );
  });

  it('asks before it removes a piece', async () => {
    await renderPage();
    await chooseAction('More actions: Straight 42410', 'Remove from inventory');
    const dialog = await screen.findByRole('alertdialog');
    expect(commands.setRailwayTrackItemQuantities).not.toHaveBeenCalled();
    await fireEvent.click(within(dialog).getByRole('button', { name: 'Remove from inventory' }));
    await waitFor(() =>
      expect(commands.setRailwayTrackItemQuantities).toHaveBeenCalledWith(
        expect.objectContaining({ trackId: 'trn:track:42410', quantity: 0 })
      )
    );
  });

  it('asks before it deletes an inventory, then opens the next one', async () => {
    await renderPage();
    await chooseAction('More actions', 'Delete inventory');
    const dialog = await screen.findByRole('alertdialog');
    expect(commands.deleteRailwayTrackInventory).not.toHaveBeenCalled();
    commands.getRailwayTrackInventories.mockResolvedValue([listItem('yard', 'Yard')]);
    await fireEvent.click(within(dialog).getByRole('button', { name: 'Delete' }));
    await waitFor(() =>
      expect(commands.getRailwayTrackInventory).toHaveBeenLastCalledWith('yard', 'en')
    );
    expect(commands.deleteRailwayTrackInventory).toHaveBeenCalledWith('main');
  });

  it('selects a product right after it was created in the purchase drawer', async () => {
    await renderPage();
    await fireEvent.click(screen.getByRole('button', { name: 'Add purchase' }));
    await fireEvent.click(await screen.findByRole('button', { name: 'Create new product' }));

    commands.createRailwayTrackProduct.mockResolvedValue('trn:track:new');
    commands.getRailwayTrackProducts.mockResolvedValue([
      makeTrackItem('new', 0, 0, 'Brand new turnout').track_product
    ]);
    const dialog = within(await screen.findByRole('dialog', { name: 'Create track product' }));
    await chooseManufacturer(dialog, 'Roco');
    await fireEvent.input(dialog.getByLabelText(/Product Code/), { target: { value: 'new' } });
    await fireEvent.input(dialog.getByLabelText(/Description/), { target: { value: 'Turnout' } });
    await fireEvent.input(dialog.getByLabelText('Length (mm)'), { target: { value: '111.06' } });
    await fireEvent.click(dialog.getByRole('button', { name: 'Create product' }));
    await waitFor(() =>
      expect(commands.createRailwayTrackProduct).toHaveBeenCalledExactlyOnceWith(
        expect.objectContaining({
          manufacturerId: 'roco',
          productCode: 'new',
          description: 'Turnout',
          length: { Millimeters: '111.06' },
          radius: null
        })
      )
    );
    await waitFor(() =>
      expect(screen.getByLabelText('Track Product *')).toHaveTextContent('Brand new turnout')
    );
  });

  it('names every wrong field of a new product, next to it', async () => {
    await renderPage();
    await fireEvent.click(screen.getByRole('button', { name: 'Add purchase' }));
    await fireEvent.click(await screen.findByRole('button', { name: 'Create new product' }));
    const dialog = within(await screen.findByRole('dialog', { name: 'Create track product' }));
    // Not even the only manufacturer is chosen for the user
    expect(dialog.getByLabelText(/Manufacturer/)).not.toHaveTextContent('Roco');

    await fireEvent.input(dialog.getByLabelText(/Product Code/), { target: { value: 'new' } });
    await fireEvent.input(dialog.getByLabelText('Length (mm)'), { target: { value: '-5' } });
    await fireEvent.input(dialog.getByLabelText('Radius (mm)'), { target: { value: '0' } });
    await fireEvent.click(dialog.getByRole('button', { name: 'Create product' }));

    await waitFor(() => expect(dialog.getByLabelText(/Manufacturer/)).toHaveFocus());
    for (const [label, message] of [
      [/Manufacturer/, 'Please select a manufacturer'],
      [/Description/, 'Description is required'],
      ['Length (mm)', 'Enter a number greater than zero.'],
      ['Radius (mm)', 'Enter a number greater than zero.']
    ] as const) {
      expect(dialog.getByLabelText(label)).toHaveAccessibleDescription(message);
    }
    expect(dialog.getByLabelText(/Product Code/)).toBeValid();
    expect(commands.createRailwayTrackProduct).not.toHaveBeenCalled();
  });

  it('closes only the product dialog on Escape', async () => {
    await renderPage();
    await fireEvent.click(screen.getByRole('button', { name: 'Add purchase' }));
    await fireEvent.click(await screen.findByRole('button', { name: 'Create new product' }));
    const dialog = await screen.findByRole('dialog', { name: 'Create track product' });

    await fireEvent.keyDown(dialog, { key: 'Escape' });
    await waitFor(() => expect(dialog).not.toBeInTheDocument());
    expect(screen.getByRole('dialog', { name: 'Add track purchase' })).toBeInTheDocument();
  });

  it('opens a purchase for editing with its values filled in', async () => {
    await renderPage();
    await chooseAction(/^More actions: Straight 42410,/, 'Edit purchase');
    const drawer = within(await screen.findByRole('dialog', { name: 'Edit track purchase' }));

    expect(await drawer.findByLabelText('Quantity *')).toHaveValue(4);
    expect(drawer.getByRole('textbox', { name: /^Unit Price/ })).toHaveValue('2.50');
    expect(drawer.getByLabelText('Track Product *')).toHaveTextContent('Straight 42410');
  });

  it('adds a purchase of the track whose details are shown', async () => {
    commands.getRailwayTrackProducts.mockResolvedValue([
      makeTrackItem('42410', 0, 0).track_product,
      makeTrackItem('42425', 0, 0).track_product
    ]);
    await renderPage();
    await chooseAction('More actions: Straight 42425', 'Show details');
    const details = within(await screen.findByRole('dialog', { name: 'Straight 42425' }));
    await fireEvent.click(details.getByRole('button', { name: 'Add purchase' }));

    const drawer = within(await screen.findByRole('dialog', { name: 'Add track purchase' }));
    expect(await drawer.findByLabelText('Track Product *')).toHaveTextContent('Straight 42425');
  });

  it('asks before it deletes a purchase', async () => {
    await renderPage();
    await chooseAction(/^More actions: Straight 42410,/, 'Delete purchase');
    const dialog = await screen.findByRole('alertdialog');
    expect(commands.deleteRailwayTrackPurchase).not.toHaveBeenCalled();
    await fireEvent.click(within(dialog).getByRole('button', { name: 'Delete purchase' }));

    await waitFor(() =>
      expect(commands.deleteRailwayTrackPurchase).toHaveBeenCalledExactlyOnceWith({
        inventoryId: 'main',
        purchaseId: 'trn:track-purchase:42410'
      })
    );
    await waitFor(() => expect(commands.getRailwayTrackInventory).toHaveBeenCalledTimes(2));
  });

  it('keeps the purchase when the deletion is cancelled', async () => {
    await renderPage();
    await chooseAction(/^More actions: Straight 42410,/, 'Delete purchase');
    const dialog = await screen.findByRole('alertdialog');
    await fireEvent.click(within(dialog).getByRole('button', { name: 'Cancel' }));
    expect(commands.deleteRailwayTrackPurchase).not.toHaveBeenCalled();
  });

  it('reports a purchase that could not be deleted', async () => {
    commands.deleteRailwayTrackPurchase.mockRejectedValue(new Error('locked'));
    await renderPage();
    await chooseAction(/^More actions: Straight 42410,/, 'Delete purchase');
    const dialog = await screen.findByRole('alertdialog');
    await fireEvent.click(within(dialog).getByRole('button', { name: 'Delete purchase' }));
    await waitFor(() =>
      expect(toaster.error).toHaveBeenCalledWith({ title: 'Failed to delete purchase' })
    );
  });

  describe('the image in the details', () => {
    async function openDetails() {
      await renderPage();
      await fireEvent.click(screen.getByRole('button', { name: 'Straight 42410' }));
      return within(await screen.findByRole('dialog', { name: 'Straight 42410' }));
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
        image: { kind: 'track', id: 'trn:track:42410' },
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
        kind: 'track',
        id: 'trn:track:42410'
      });
    });

    it('closes only the crop dialog on Escape', async () => {
      const details = await openDetails();
      await fireEvent.click(details.getByRole('button', { name: 'Upload image' }));
      const crop = await screen.findByRole('dialog', { name: 'Crop Image' });
      await fireEvent.keyDown(crop, { key: 'Escape' });
      await waitFor(() => expect(crop).not.toBeInTheDocument());
      expect(screen.getByRole('dialog', { name: 'Straight 42410' })).toBeInTheDocument();
    });
  });

  it('shows the facts and the purchases of one track in its details', async () => {
    await renderPage();
    await chooseAction('More actions: Straight 42425', 'Show details');
    const details = within(await screen.findByRole('dialog', { name: 'Straight 42425' }));
    expect(details.getByRole('button', { name: 'Need: 10' })).toBeInTheDocument();
    expect(details.getAllByRole('time').map((time) => time.getAttribute('datetime'))).toEqual([
      '2026-03-01'
    ]);
    expect(details.queryByRole('button', { name: 'Edit quantities' })).not.toBeInTheDocument();
  });

  describe('the quantities in the details', () => {
    async function openDetails() {
      await renderPage();
      await chooseAction('More actions: Straight 42425', 'Show details');
      return within(await screen.findByRole('dialog', { name: 'Straight 42425' }));
    }

    async function write(details: ReturnType<typeof within>, name: string, value: string) {
      await fireEvent.click(details.getByRole('button', { name }));
      const field = details.getByRole('textbox', { name: name.split(':')[0] });
      await fireEvent.input(field, { target: { value } });
      await fireEvent.keyDown(field, { key: 'Enter' });
      return field;
    }

    it.each([
      ['Have: 2', '9', { quantity: 9 }],
      ['Need: 10', '0', { required: 0 }]
    ])('saves "%s" alone', async (name, value, saved: { quantity?: number; required?: number }) => {
      const details = await openDetails();
      const changed = makeTrackItem('42425', saved.quantity ?? 2, saved.required ?? 10);
      commands.getRailwayTrackInventory.mockResolvedValue({
        id: 'main',
        name: 'main',
        description: null,
        items: [changed],
        purchases: []
      });
      await write(details, name, value);

      const label = name.split(':')[0];
      expect(
        await details.findByRole('button', { name: `${label}: ${value}` })
      ).toBeInTheDocument();
      expect(commands.setRailwayTrackItemQuantities).toHaveBeenCalledExactlyOnceWith({
        inventoryId: 'main',
        trackId: 'trn:track:42425',
        ...saved
      });
    });

    it.each([
      ['Have: 2', '0', 'from 1 to 1,000,000'],
      ['Have: 2', '1000001', 'from 1 to 1,000,000'],
      ['Need: 10', '-1', 'from 0 to 1,000,000'],
      ['Need: 10', '1.5', 'from 0 to 1,000,000'],
      ['Need: 10', '', 'from 0 to 1,000,000']
    ])('refuses "%s" changed to "%s"', async (name, value, message) => {
      const details = await openDetails();
      const field = await write(details, name, value);
      expect(await details.findByRole('alert')).toHaveTextContent(message);
      await fireEvent.keyDown(field, { key: 'Escape' });
      expect(details.getByRole('button', { name })).toBeInTheDocument();
      expect(commands.setRailwayTrackItemQuantities).not.toHaveBeenCalled();
    });

    it('reports a failed save and keeps the saved value', async () => {
      vi.spyOn(console, 'error').mockImplementation(() => {});
      commands.setRailwayTrackItemQuantities.mockRejectedValueOnce({
        DatabaseError: { message: 'locked', error_id: 'e-1' }
      });
      const details = await openDetails();
      const field = await write(details, 'Have: 2', '9');
      expect(await details.findByRole('alert')).toBeInTheDocument();
      expect(field).toHaveValue('9');
      await fireEvent.keyDown(field, { key: 'Escape' });
      expect(details.getByRole('button', { name: 'Have: 2' })).toBeInTheDocument();
    });

    it('are fixed for a track that is only known from its purchases', async () => {
      const purchase = makeTrackPurchase('42425', '2026-03-01', 2500);
      render(TrackDetailsDrawer, {
        product: purchase.track_product,
        purchases: [],
        onClose: vi.fn(),
        onEditProduct: vi.fn(),
        onSaveQuantities: vi.fn(),
        onAddPurchase: vi.fn(),
        onEditPurchase: vi.fn(),
        onDeletePurchase: vi.fn()
      });
      expect(screen.getByText('Have').nextElementSibling).toHaveTextContent('0');
      expect(screen.queryByRole('button', { name: /^(Have|Need)/ })).not.toBeInTheDocument();
    });
  });

  describe('editing a product', () => {
    const inventoryWith = (product: object) => {
      const item = makeTrackItem('42425', 2, 10);
      const purchase = makeTrackPurchase('42425', '2026-03-01', 2500);
      Object.assign(item.track_product, product);
      Object.assign(purchase.track_product, product);
      return {
        id: 'main',
        name: 'main',
        description: null,
        items: [item],
        purchases: [purchase]
      };
    };

    async function openForm() {
      await renderPage();
      await chooseAction('More actions: Straight 42425', 'Show details');
      const details = await screen.findByRole('dialog', { name: 'Straight 42425' });
      await fireEvent.click(within(details).getByRole('button', { name: 'Edit product' }));
      const dialog = await screen.findByRole('dialog', { name: 'Edit track product' });
      return { details, dialog, form: within(dialog) };
    }

    beforeEach(() => {
      commands.getRailwayTrackInventory.mockResolvedValue(
        inventoryWith({ length: { Millimeters: '111' } })
      );
      commands.updateRailwayTrackProduct.mockResolvedValue(null);
    });

    it('starts from the product and shows the corrected length', async () => {
      const { details, dialog, form } = await openForm();
      expect(form.getByLabelText(/Manufacturer/)).toHaveTextContent('Roco');
      expect(form.getByLabelText(/Product Code/)).toHaveValue('42425');
      expect(form.getByLabelText('Length (mm)')).toHaveValue(111);

      commands.getRailwayTrackInventory.mockResolvedValue(
        inventoryWith({ length: { Millimeters: '111.06' } })
      );
      await fireEvent.input(form.getByLabelText('Length (mm)'), { target: { value: '111.06' } });
      await fireEvent.click(form.getByRole('button', { name: 'Save' }));

      await waitFor(() => expect(dialog).not.toBeInTheDocument());
      expect(commands.updateRailwayTrackProduct).toHaveBeenCalledExactlyOnceWith({
        trackId: 'trn:track:42425',
        lang: 'en',
        manufacturerId: 'roco',
        productCode: '42425',
        description: null,
        details: null,
        trackType: 'STRAIGHT',
        trackCode: 'CODE_83',
        withRoadbed: false,
        length: { Millimeters: '111.06' },
        radius: null,
        scale: null,
        powerMethod: null
      });
      expect(within(details).getByRole('group', { name: 'Length' })).toHaveTextContent('111.06');
    });

    it('shows the details, and nothing without any', async () => {
      const { details } = await openForm();
      expect(within(details).queryByText(/Line 1/)).not.toBeInTheDocument();
      cleanup();

      commands.getRailwayTrackInventory.mockResolvedValue(
        inventoryWith({ details: 'Line 1\nLine 2', details_language: 'en' })
      );
      const shown = (await openForm()).details;
      const text = within(shown).getByText(/Line 1/);
      expect(text.textContent).toBe('Line 1\nLine 2');
      expect(text).toHaveClass('whitespace-pre-line');
    });

    it('names a wrong field next to it', async () => {
      const { form } = await openForm();
      await fireEvent.input(form.getByLabelText('Length (mm)'), { target: { value: '-5' } });
      await fireEvent.input(form.getByLabelText(/Product Code/), { target: { value: ' ' } });
      await fireEvent.click(form.getByRole('button', { name: 'Save' }));

      expect(form.getByLabelText('Length (mm)')).toHaveAccessibleDescription(
        'Enter a number greater than zero.'
      );
      expect(form.getByLabelText(/Product Code/)).toHaveAccessibleDescription(
        'Product code is required'
      );
      expect(commands.updateRailwayTrackProduct).not.toHaveBeenCalled();
    });

    it('keeps the form open when the code is already in use', async () => {
      commands.updateRailwayTrackProduct.mockRejectedValue({
        Conflict: { message: 'in use', error_id: 'e-1', reason: { code: 'DUPLICATE_CODE' } }
      });
      const { form } = await openForm();
      await fireEvent.input(form.getByLabelText(/Product Code/), { target: { value: '42410' } });
      await fireEvent.click(form.getByRole('button', { name: 'Save' }));

      expect(
        await form.findByText(/The manufacturer already has a product with this code/)
      ).toBeInTheDocument();
      expect(form.getByLabelText(/Product Code/)).toHaveValue('42410');
    });

    it('closes only the form on Escape', async () => {
      const { details, dialog } = await openForm();
      await fireEvent.keyDown(dialog, { key: 'Escape' });
      await waitFor(() => expect(dialog).not.toBeInTheDocument());
      expect(details).toBeInTheDocument();
    });

    it('reports manufacturers that could not be loaded', async () => {
      commands.getManufacturers.mockRejectedValue(new Error('offline'));
      await renderPage();
      await chooseAction('More actions: Straight 42425', 'Show details');
      await fireEvent.click(await screen.findByRole('button', { name: 'Edit product' }));
      await waitFor(() => expect(toaster.error).toHaveBeenCalledOnce());
      expect(screen.queryByRole('dialog', { name: 'Edit track product' })).not.toBeInTheDocument();
    });
  });
});
