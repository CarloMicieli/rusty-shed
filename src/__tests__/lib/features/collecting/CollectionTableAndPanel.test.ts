import { beforeEach, describe, expect, it, vi } from 'vitest';
import { cleanup, fireEvent, render, screen, within } from '@testing-library/svelte';
import type { CollectionItemView } from '#lib/bindings.ts';
import CollectionTableView from '#lib/features/collecting/components/CollectionTableView.svelte';
import CollectionItemPanel from '#lib/features/collecting/components/CollectionItemPanel.svelte';

vi.mock('#lib/state/images.ts', () => ({
  loadModelImage: vi.fn().mockResolvedValue(null)
}));

function makeItem(id: string, overrides: Partial<CollectionItemView> = {}): CollectionItemView {
  return {
    id,
    railwayModel: {
      railwayModelId: `model-${id}`,
      manufacturer: 'ACME',
      productCode: '60100',
      scale: 'H0',
      epoch: 'IV',
      description: `Tartaruga ${id}`,
      category: 'LOCOMOTIVES',
      powerMethod: 'DC'
    },
    addedDate: '2025-12-26',
    removedDate: null,
    purchaseCondition: null,
    modelCondition: null,
    boxCondition: null,
    notes: null,
    purchaseInfo: null,
    rollingStocks: [
      {
        id: `owned-${id}`,
        rollingStockId: 'rs',
        roadNumber: 'E.444.005',
        railwayCompanyName: 'FS',
        control: 'DCC_READY'
      }
    ],
    ...overrides
  } as CollectionItemView;
}

describe('CollectionTableView', () => {
  beforeEach(() => {
    cleanup();
  });

  it('selects once per click and marks the selected row', async () => {
    const onRowClick = vi.fn();
    const items = [makeItem('1'), makeItem('2')];
    render(CollectionTableView, { props: { items, selectedId: '2', onRowClick } });

    const first = screen.getByRole('button', { name: /Tartaruga 1/ });
    expect(first).toHaveAttribute('aria-pressed', 'false');
    expect(screen.getByRole('button', { name: /Tartaruga 2/ })).toHaveAttribute(
      'aria-pressed',
      'true'
    );

    await fireEvent.click(first);
    expect(onRowClick).toHaveBeenCalledOnce();
    expect(onRowClick).toHaveBeenCalledWith(items[0]);
  });

  it('opens a model on double click', async () => {
    const onRowOpen = vi.fn();
    const items = [makeItem('1')];
    render(CollectionTableView, {
      props: { items, selectedId: '1', onRowClick: vi.fn(), onRowOpen }
    });

    await fireEvent.dblClick(screen.getByText('Tartaruga 1'));
    expect(onRowOpen).toHaveBeenCalledWith(items[0]);
  });

  it('breaks a long description without spaces, instead of widening the table', () => {
    render(CollectionTableView, { props: { items: [makeItem('1')], onRowClick: vi.fn() } });

    expect(screen.getByRole('rowheader')).toHaveClass('wrap-anywhere');
  });

  it('has no road number column', () => {
    render(CollectionTableView, { props: { items: [makeItem('1')], onRowClick: vi.fn() } });

    expect(screen.queryByText('Road number')).not.toBeInTheDocument();
    expect(screen.queryByText('E.444.005')).not.toBeInTheDocument();
  });
});

describe('CollectionItemPanel', () => {
  beforeEach(() => {
    cleanup();
  });

  it('shows the details it knows and starts a service for that vehicle', async () => {
    const onLogMaintenance = vi.fn();
    render(CollectionItemPanel, {
      props: { item: makeItem('1'), onOpen: vi.fn(), onDelete: vi.fn(), onLogMaintenance }
    });

    const panel = screen.getByRole('complementary', { name: 'Selected model' });
    expect(within(panel).getByText('E.444.005')).toBeInTheDocument();
    expect(within(panel).getByText('DCC Ready')).toBeInTheDocument();
    expect(within(panel).queryByText('Price')).not.toBeInTheDocument();

    await fireEvent.click(screen.getByRole('button', { name: 'Log service' }));
    expect(onLogMaintenance).toHaveBeenCalledWith('owned-1');
  });

  it('does not offer a service for a model that was removed', () => {
    render(CollectionItemPanel, {
      props: {
        item: makeItem('1', { removedDate: '2026-01-01' }),
        onOpen: vi.fn(),
        onDelete: vi.fn(),
        onLogMaintenance: vi.fn()
      }
    });

    expect(screen.queryByRole('button', { name: 'Log service' })).not.toBeInTheDocument();
    expect(screen.queryByRole('button', { name: 'Delete model' })).not.toBeInTheDocument();
  });

  it('deletes a model once the user has confirmed', async () => {
    const onDelete = vi.fn();
    const item = makeItem('1');
    render(CollectionItemPanel, { props: { item, onOpen: vi.fn(), onDelete } });

    await fireEvent.click(screen.getByRole('button', { name: 'Delete model' }));
    expect(await screen.findByRole('alertdialog')).toHaveTextContent('Tartaruga 1');
    await fireEvent.click(screen.getByRole('button', { name: 'Cancel' }));
    expect(onDelete).not.toHaveBeenCalled();

    await fireEvent.click(screen.getByRole('button', { name: 'Delete model' }));
    await fireEvent.click(await screen.findByRole('button', { name: 'Delete' }));
    expect(onDelete).toHaveBeenCalledExactlyOnceWith(item);
  });
});
