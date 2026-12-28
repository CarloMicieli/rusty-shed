import { beforeEach, describe, expect, it, vi } from 'vitest';
import { fireEvent, render, screen, waitFor, within } from '@testing-library/svelte';

const commands = vi.hoisted(() => ({
  getSpareProducts: vi.fn(),
  getSpareProductHistory: vi.fn(),
  createSpareProduct: vi.fn(),
  updateSpareProduct: vi.fn(),
  deleteSpareProduct: vi.fn(),
  addSparePurchase: vi.fn(),
  updateSparePurchase: vi.fn(),
  deleteSparePurchase: vi.fn(),
  getManufacturers: vi.fn(),
  getSellers: vi.fn(),
  getBudgetDashboard: vi.fn()
}));
const toaster = vi.hoisted(() => ({ success: vi.fn(), error: vi.fn() }));

vi.mock('#lib/bindings.ts', () => ({ commands }));
vi.mock('#lib/state/global-drawers.svelte.ts', async (importOriginal) =>
  (await import('../mocks/global-drawers')).withGlobalDrawers(importOriginal)
);
vi.mock('#lib/toaster.ts', () => ({ toaster }));
vi.mock('@tauri-apps/api/core', () => ({ invoke: vi.fn() }));
vi.mock('#lib/features/dashboard/DashboardState.svelte.ts', async (importOriginal) => {
  const original =
    await importOriginal<typeof import('#lib/features/dashboard/DashboardState.svelte.ts')>();
  const dashboard = new original.DashboardState();
  return { ...original, getDashboardContext: () => dashboard };
});
import SparePartsPage from '../../routes/spare-parts/+page.svelte';
import { makeHistory, makeSpareProduct, stockError } from '../lib/features/spare-parts/fixtures';

const close = makeSpareProduct('close', { name: 'Close couplers' });
const loop = makeSpareProduct('loop', { name: 'Loop couplers', packageSize: 10, stock: 0 });

async function renderPage() {
  render(SparePartsPage);
  await waitFor(() => expect(screen.queryByRole('status')).not.toBeInTheDocument());
}

async function chooseAction(product: string, action: string) {
  const trigger = screen.getByRole('button', { name: `More actions: ${product}` });
  await fireEvent.pointerDown(trigger, { button: 0 });
  await fireEvent.click(trigger);
  const item = await screen.findByRole('menuitem', { name: action });
  await fireEvent.pointerUp(item);
  await fireEvent.click(item);
}

const dialog = async (name: string) => within(await screen.findByRole('dialog', { name }));

async function confirm(action: string) {
  const alert = within(await screen.findByRole('alertdialog'));
  await fireEvent.click(alert.getByRole('button', { name: action }));
}

describe('routes/spare-parts/+page.svelte', () => {
  beforeEach(() => {
    vi.clearAllMocks();
    for (const command of Object.values(commands)) command.mockReset().mockResolvedValue(null);
    commands.getSpareProducts.mockResolvedValue([close, loop]);
    commands.getSpareProductHistory.mockResolvedValue(makeHistory(close));
    commands.getManufacturers.mockResolvedValue([{ id: 'roco', name: 'Roco' }]);
    commands.getSellers.mockResolvedValue([{ id: 'shop', name: 'Shop' }]);
  });

  it('lists the products with the pieces in stock', async () => {
    await renderPage();
    const rows = screen.getAllByRole('row').slice(1);
    expect(rows).toHaveLength(2);
    expect(rows[0]).toHaveTextContent(/Close couplers.*Roco.*Couplers.*50.*96/);

    await fireEvent.input(screen.getByRole('searchbox'), { target: { value: 'loop' } });
    expect(screen.getAllByRole('rowheader')).toHaveLength(1);
  });

  it('creates the first product', async () => {
    commands.getSpareProducts.mockResolvedValue([]);
    commands.createSpareProduct.mockResolvedValue('new');
    await renderPage();
    await fireEvent.click(screen.getByRole('button', { name: 'New product' }));
    const drawer = await dialog('New product');
    await fireEvent.input(await drawer.findByLabelText(/Name/), { target: { value: 'NEM 362' } });
    await fireEvent.click(drawer.getByRole('button', { name: 'Save' }));
    expect(await drawer.findByText('Use a whole number from 1 to 1,000,000')).toBeInTheDocument();
    expect(commands.createSpareProduct).not.toHaveBeenCalled();

    await fireEvent.click(drawer.getByLabelText(/Manufacturer/));
    await fireEvent.click(await screen.findByRole('button', { name: 'Roco' }));
    await fireEvent.input(drawer.getByLabelText(/Pieces per package/), { target: { value: '50' } });
    await fireEvent.click(drawer.getByRole('button', { name: 'Save' }));
    await waitFor(() =>
      expect(commands.createSpareProduct).toHaveBeenCalledExactlyOnceWith({
        name: 'NEM 362',
        manufacturerId: 'roco',
        description: null,
        partType: 'COUPLERS',
        packageSize: 50
      })
    );
  });

  it('goes to the first wrong field of a product, up to the last one', async () => {
    commands.getSpareProducts.mockResolvedValue([]);
    await renderPage();
    await fireEvent.click(screen.getByRole('button', { name: 'New product' }));
    const drawer = await dialog('New product');
    const save = () => fireEvent.click(drawer.getByRole('button', { name: 'Save' }));
    const name = await drawer.findByLabelText(/Name/);
    const description = drawer.getByLabelText(/Description/);
    await fireEvent.input(description, { target: { value: 'x'.repeat(2001) } });
    await save();
    await waitFor(() => expect(name).toHaveFocus());

    await fireEvent.input(name, { target: { value: 'NEM 362' } });
    await fireEvent.click(drawer.getByLabelText(/Manufacturer/));
    await fireEvent.click(await screen.findByRole('button', { name: 'Roco' }));
    await fireEvent.input(drawer.getByLabelText(/Pieces per package/), { target: { value: '50' } });
    await save();
    await waitFor(() => expect(description).toHaveFocus());
    expect(description).toBeInvalid();
    expect(commands.createSpareProduct).not.toHaveBeenCalled();
  });

  it('explains a name already in use', async () => {
    commands.updateSpareProduct.mockRejectedValue({ Conflict: { message: 'x', error_id: 'x' } });
    await renderPage();
    await chooseAction('Close couplers', 'Edit product');
    const drawer = await dialog('Edit product');
    await drawer.findByLabelText(/Name/);
    await fireEvent.click(drawer.getByRole('button', { name: 'Save' }));
    expect(
      await drawer.findByText('This manufacturer already has a product with this name')
    ).toBeInTheDocument();
  });

  it('shows the total and the pieces of a purchase before saving it', async () => {
    await renderPage();
    await chooseAction('Close couplers', 'Add Purchase');
    const drawer = await dialog('Add spare parts purchase');
    await fireEvent.input(await drawer.findByLabelText(/Packages/), { target: { value: '2' } });
    const price = drawer.getByLabelText(/Price per package/);
    await fireEvent.input(price, { target: { value: '8.00' } });
    await fireEvent.blur(price);
    expect(await drawer.findByText('Total: €16.00 · Pieces added: 100')).toBeInTheDocument();

    // Without a seller it is not saved
    await fireEvent.click(drawer.getByRole('button', { name: 'Add Purchase' }));
    expect(await drawer.findByText('Choose a seller')).toBeInTheDocument();
    await waitFor(() => expect(drawer.getByLabelText('Seller *')).toHaveFocus());
    expect(commands.addSparePurchase).not.toHaveBeenCalled();

    await fireEvent.click(drawer.getByLabelText('Seller *'));
    await fireEvent.click(await screen.findByRole('button', { name: 'Shop' }));
    await fireEvent.click(drawer.getByRole('button', { name: 'Add Purchase' }));
    await waitFor(() =>
      expect(commands.addSparePurchase).toHaveBeenCalledExactlyOnceWith({
        spareProductId: 'close',
        purchase: {
          sellerId: 'shop',
          quantity: 2,
          unitPrice: { amount: 800, currency: 'EUR' },
          purchaseDate: expect.stringMatching(/^\d{4}-\d{2}-\d{2}$/)
        }
      })
    );
    // The spending changed too
    await waitFor(() => expect(commands.getBudgetDashboard).toHaveBeenCalled());
  });

  it('shows what was bought and used', async () => {
    await renderPage();
    await fireEvent.click(screen.getByRole('button', { name: 'Close couplers' }));
    const details = await dialog('Close couplers');
    expect(details.getByText('2 × Close couplers')).toBeInTheDocument();
    expect(details.getAllByText('€16.00').length).toBeGreaterThan(0);
    expect(details.getByText('−4')).toBeInTheDocument();
    expect(details.getByText('+100')).toBeInTheDocument();
    expect(details.getByRole('link', { name: 'Maintenance' })).toHaveAttribute(
      'href',
      '/maintenance/card'
    );
  });

  it('keeps the package size of an edited purchase and explains pieces already used', async () => {
    commands.getSpareProducts.mockResolvedValue([{ ...close, packageSize: 10 }]);
    commands.updateSparePurchase.mockRejectedValue(stockError('error_pieces_already_used', 0, 4));
    await renderPage();
    await fireEvent.click(screen.getByRole('button', { name: 'Close couplers' }));
    const details = await dialog('Close couplers');
    await fireEvent.click(details.getByRole('button', { name: /^Edit purchase/ }));
    const drawer = await dialog('Edit spare parts purchase');
    expect(await drawer.findByText('Total: €16.00 · Pieces added: 100')).toBeInTheDocument();
    expect(drawer.getByLabelText(/Product/)).toBeDisabled();

    await fireEvent.click(drawer.getByRole('button', { name: 'Save' }));
    expect(
      await drawer.findByText('These pieces were already used by a service: 4 would be missing')
    ).toBeInTheDocument();
  });

  it('asks before it deletes a purchase', async () => {
    await renderPage();
    await fireEvent.click(screen.getByRole('button', { name: 'Close couplers' }));
    const details = await dialog('Close couplers');
    await fireEvent.click(details.getByRole('button', { name: /^Delete purchase/ }));
    expect(await screen.findByRole('alertdialog')).toHaveTextContent('100');
    expect(commands.deleteSparePurchase).not.toHaveBeenCalled();
    await confirm('Delete purchase');
    await waitFor(() =>
      expect(commands.deleteSparePurchase).toHaveBeenCalledExactlyOnceWith({
        spareProductId: 'close',
        purchaseId: 'purchase'
      })
    );
  });

  it('reads the spending again only after a purchase was deleted', async () => {
    commands.deleteSparePurchase.mockRejectedValueOnce(new Error('locked'));
    await renderPage();
    await fireEvent.click(screen.getByRole('button', { name: 'Close couplers' }));
    const details = await dialog('Close couplers');
    await fireEvent.click(details.getByRole('button', { name: /^Delete purchase/ }));
    await confirm('Delete purchase');
    await waitFor(() => expect(toaster.error).toHaveBeenCalled());
    expect(commands.getBudgetDashboard).not.toHaveBeenCalled();

    await fireEvent.click(details.getByRole('button', { name: /^Delete purchase/ }));
    await confirm('Delete purchase');
    await waitFor(() => expect(commands.getBudgetDashboard).toHaveBeenCalled());
  });

  it('says when the details of a product could not be read', async () => {
    commands.getSpareProductHistory.mockRejectedValue(new Error('locked'));
    await renderPage();
    await fireEvent.click(screen.getByRole('button', { name: 'Close couplers' }));
    await waitFor(() => expect(toaster.error).toHaveBeenCalledOnce());
    expect(screen.getByRole('table')).toBeInTheDocument();
  });

  it('says why a product in use is not deleted', async () => {
    commands.deleteSpareProduct.mockRejectedValue({ Conflict: { message: 'x', error_id: 'x' } });
    await renderPage();
    await chooseAction('Close couplers', 'Delete product');
    await confirm('Delete product');
    await waitFor(() =>
      expect(toaster.error).toHaveBeenCalledExactlyOnceWith({
        title: expect.stringContaining('bought or used')
      })
    );
  });

  it('shows a failure and tries again', async () => {
    commands.getSpareProducts.mockRejectedValueOnce(new Error('Database unavailable'));
    render(SparePartsPage);
    expect(await screen.findByRole('alert')).toHaveTextContent('An unexpected error occurred.');
    await fireEvent.click(screen.getByRole('button', { name: 'Retry' }));
    expect(await screen.findByRole('table')).toBeInTheDocument();
  });
});
