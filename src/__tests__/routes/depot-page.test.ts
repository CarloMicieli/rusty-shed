import { beforeEach, describe, expect, it, vi } from 'vitest';
import { fireEvent, render, screen, waitFor, within } from '@testing-library/svelte';
import userEvent from '@testing-library/user-event';

const invoke = vi.hoisted(() => vi.fn());
const goto = vi.hoisted(() => vi.fn());

vi.mock('#lib/state/global-drawers.svelte.ts', async (importOriginal) =>
  (await import('../mocks/global-drawers')).withGlobalDrawers(importOriginal)
);
vi.mock('@tauri-apps/api/core', () => ({ invoke }));
vi.mock('$app/navigation', () => ({ goto }));
vi.mock('#lib/state/images.ts', () => ({ loadModelImage: vi.fn().mockResolvedValue(null) }));
vi.mock('#lib/features/collecting/CollectionState.svelte.ts', async (importOriginal) =>
  (await import('../mocks/collection-context')).withCollectionContext(importOriginal)
);
vi.mock('#lib/features/collecting/components/AddCollectionItemDrawer.svelte', () => ({
  default: vi.fn()
}));
vi.mock('#lib/features/depot/DepotState.svelte.ts', async (importOriginal) => {
  const actual = await importOriginal<typeof import('#lib/features/depot/DepotState.svelte.ts')>();
  return { ...actual, getDepotContext: () => actual.createDepotState() };
});

import type {
  CollectionItemView,
  DepotRollingStockView,
  FormationUsageView
} from '#lib/bindings.ts';
import {
  createCollectionState,
  setCollectionContext
} from '#lib/features/collecting/CollectionState.svelte.ts';
import DepotPage from '../../routes/depot/+page.svelte';
import { makeVehicle } from '../lib/features/depot/fixtures';

const usages = vi.fn<() => Promise<FormationUsageView[]>>();

let collectionItems: Partial<CollectionItemView>[] = [];

function answerWith(...rollingStocks: DepotRollingStockView[]) {
  invoke.mockImplementation((command: string) =>
    command === 'get_formation_usages'
      ? usages()
      : Promise.resolve(
          command === 'get_collection' ? { items: collectionItems } : { rollingStocks }
        )
  );
}

async function renderDepot(...rollingStocks: DepotRollingStockView[]) {
  answerWith(...rollingStocks);
  render(DepotPage);
  await waitFor(() => expect(screen.queryByRole('status')).not.toBeInTheDocument());
}

describe('routes/depot/+page.svelte', () => {
  beforeEach(() => {
    vi.clearAllMocks();
    collectionItems = [];
    setCollectionContext(createCollectionState());
    usages.mockResolvedValue([]);
    vi.spyOn(console, 'error').mockImplementation(() => {});
  });

  it('announces that the depot is loading', () => {
    invoke.mockReturnValue(new Promise(() => {}));
    render(DepotPage);
    expect(screen.getByRole('status', { name: 'Loading the depot...' })).toBeInTheDocument();
  });

  it('shows a failed load and tries again', async () => {
    invoke.mockRejectedValue(new Error('Database error'));
    render(DepotPage);
    expect(await screen.findByRole('alert')).toHaveTextContent('An unexpected error occurred.');

    answerWith(makeVehicle('1'));
    await fireEvent.click(screen.getByRole('button', { name: 'Retry' }));
    expect(await screen.findByRole('table')).toBeInTheDocument();
  });

  it('offers to add a model when the depot is empty', async () => {
    await renderDepot();
    expect(screen.getByText('Nothing in the depot yet')).toBeInTheDocument();
    expect(screen.queryByRole('searchbox')).not.toBeInTheDocument();
  });

  it('leads to the models when they have no vehicles', async () => {
    collectionItems = [{ id: 'item-1', removedDate: null, purchaseInfo: null }];
    await renderDepot();

    expect(await screen.findByText('Your models have no vehicles yet')).toBeInTheDocument();
    await fireEvent.click(screen.getByRole('button', { name: 'Go to the collection' }));
    expect(goto).toHaveBeenCalledWith('/collection');
  });

  it('opens the vehicle from its link and from the rest of the row', async () => {
    await renderDepot(makeVehicle('abc', { dccAddress: 44 }));
    const link = screen.getByRole('link', { name: 'E.444 001' });
    expect(link).toHaveAttribute('href', '/collection/abc');

    await fireEvent.click(screen.getByText('44'));
    expect(goto).toHaveBeenCalledOnce();
    expect(goto).toHaveBeenCalledWith('/collection/abc');
  });

  it('links each vehicle to the formations it is in', async () => {
    const [used, free] = [makeVehicle('used'), makeVehicle('free', { roadNumber: '002' })];
    usages.mockResolvedValue([
      { owned_rolling_stock_id: used.id, formation_id: 'rapido', formation_name: 'Rapido' },
      { owned_rolling_stock_id: used.id, formation_id: 'tee', formation_name: 'TEE' }
    ]);
    await renderDepot(used, free);

    const row = within(screen.getByRole('rowheader', { name: /E\.444 001/ }));
    expect(await row.findByRole('link', { name: 'Rapido' })).toHaveAttribute(
      'href',
      '/train-formations/rapido'
    );
    const link = row.getByRole('link', { name: 'TEE' });
    await fireEvent.click(link);
    expect(goto).not.toHaveBeenCalled();
    expect(screen.getByRole('rowheader', { name: /E\.444 002/ })).not.toHaveTextContent(
      'Formations'
    );
  });

  it('shows the depot, and says so, when the formations cannot be read', async () => {
    usages.mockRejectedValue(new Error('Usage unavailable'));
    await renderDepot(makeVehicle('1'));
    expect(await screen.findByText(/Couldn't check which formations/)).toBeInTheDocument();
    expect(screen.getByRole('table')).toBeInTheDocument();
  });

  it('searches and clears a search that finds nothing', async () => {
    await renderDepot(makeVehicle('1'));
    await fireEvent.input(screen.getByRole('searchbox'), { target: { value: 'nothing' } });
    expect(screen.getByText('No results found.')).toBeInTheDocument();

    await fireEvent.click(screen.getByRole('button', { name: 'Clear all filters' }));
    expect(screen.getByRole('link', { name: 'E.444 001' })).toBeInTheDocument();
    expect(screen.getByRole('searchbox')).toHaveValue('');
  });

  it('filters by kind', async () => {
    await renderDepot(
      makeVehicle('1'),
      makeVehicle('2', { category: 'FREIGHT_CAR', seriesCode: 'Eaos' })
    );
    const filters = screen.getByRole('group');
    const chip = within(filters).getByRole('button', { name: /Freight Cars/ });
    await fireEvent.click(chip);

    expect(chip).toHaveAttribute('aria-pressed', 'true');
    expect(screen.getAllByRole('link')).toHaveLength(1);
    expect(screen.getByText('Vehicles: 1')).toBeInTheDocument();
  });

  it('filters by prototype, scale, company and epoch, together with the search', async () => {
    const user = userEvent.setup();
    await renderDepot(
      makeVehicle('1', { seriesCode: 'E.444', epoch: 'IV' }),
      makeVehicle('2', { seriesCode: 'E.656', epoch: 'IV' }),
      makeVehicle('3', { seriesCode: '218', railwayCompanyName: 'DB', scale: 'N', epoch: 'V' })
    );
    const choose = async (menu: string, option: string) => {
      await user.click(screen.getByRole('button', { name: new RegExp(`^${menu}`) }));
      await user.click(await screen.findByRole('checkbox', { name: option }));
      await user.keyboard('{Escape}');
    };
    const titles = () => screen.queryAllByRole('link').map((link) => link.textContent?.trim());

    await choose('Epochs', 'IV');
    expect(titles()).toEqual(['E.444 001', 'E.656 001']);
    await choose('Prototypes', 'E.656');
    expect(titles()).toEqual(['E.656 001']);
    await choose('Scales', 'N (1:160)');
    expect(screen.getByText('No results found.')).toBeInTheDocument();

    await user.click(screen.getByRole('button', { name: 'Remove N (1:160) filter' }));
    await user.click(screen.getByRole('button', { name: 'Remove E.656 filter' }));
    await user.type(screen.getByRole('searchbox'), '444');
    expect(titles()).toEqual(['E.444 001']);

    await user.click(screen.getByRole('button', { name: 'Clear all' }));
    expect(titles()).toHaveLength(3);
    await choose('Companies', 'DB');
    expect(titles()).toEqual(['218 001']);
  });

  it('marks the column the table is sorted by', async () => {
    await renderDepot(makeVehicle('1'));
    const header = () => screen.getByRole('columnheader', { name: 'DCC' });
    expect(header()).not.toHaveAttribute('aria-sort');

    await fireEvent.click(within(header()).getByRole('button'));
    expect(header()).toHaveAttribute('aria-sort', 'ascending');
    await fireEvent.click(within(header()).getByRole('button'));
    expect(header()).toHaveAttribute('aria-sort', 'descending');
  });
});
