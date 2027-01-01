import type { ComponentProps } from 'svelte';
import { beforeEach, describe, expect, it, vi } from 'vitest';
import { cleanup, fireEvent, render, screen } from '@testing-library/svelte';
import type { CollectionItemView } from '#lib/bindings.ts';
import CollectionTableView from '#lib/features/collecting/components/CollectionTableView.svelte';
import DeleteModelButton from '#lib/features/collecting/components/DeleteModelButton.svelte';

const goto = vi.hoisted(() => vi.fn());
vi.mock('$app/navigation', () => ({ goto }));
vi.mock('$app/paths', () => ({ resolve: (path: string) => `/${path.replace(/^\//, '')}` }));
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
    goto.mockClear();
  });

  const renderTable = (props: Partial<ComponentProps<typeof CollectionTableView>> = {}) =>
    render(CollectionTableView, {
      props: { items: [makeItem('1')], sort: null, onSort: vi.fn(), ...props }
    });

  it('opens a model from its name, and from the rest of the row', async () => {
    renderTable({ items: [makeItem('trn:collection-item:1')] });

    expect(screen.getByRole('link', { name: /Tartaruga/ })).toHaveAttribute(
      'href',
      '/collection/1'
    );
    await fireEvent.click(screen.getByText('Locomotives'));
    expect(goto).toHaveBeenCalledExactlyOnceWith('/collection/1');
  });

  it('keeps a description on one line', () => {
    renderTable();
    expect(screen.getByRole('link', { name: /Tartaruga/ })).toHaveClass('line-clamp-1');
  });

  it('shows the category and the date a model was added', () => {
    renderTable();

    expect(screen.getByRole('cell', { name: 'Locomotives' })).toBeInTheDocument();
    expect(screen.getByRole('cell', { name: 'Dec 26, 2025' })).toBeInTheDocument();
  });

  it('sorts by the column whose header is pressed', async () => {
    const onSort = vi.fn();
    renderTable({ onSort });

    for (const [name, key] of [
      ['Model', 'model'],
      ['Category', 'category'],
      ['Company', 'company'],
      ['Epoch', 'epoch'],
      ['Scale', 'scale'],
      ['Date added', 'addedDate'],
      ['Status', 'status']
    ]) {
      await fireEvent.click(screen.getByRole('button', { name }));
      expect(onSort).toHaveBeenLastCalledWith(key);
    }
    expect(screen.queryByRole('button', { name: 'Photo' })).not.toBeInTheDocument();
  });

  it('marks the column in use with its direction', async () => {
    const { rerender } = renderTable({ sort: { key: 'epoch', descending: false } });

    const header = screen.getByRole('columnheader', { name: 'Epoch' });
    expect(header).toHaveAttribute('aria-sort', 'ascending');
    expect(screen.getByRole('columnheader', { name: 'Scale' })).not.toHaveAttribute('aria-sort');

    await rerender({ sort: { key: 'epoch', descending: true } });
    expect(header).toHaveAttribute('aria-sort', 'descending');
  });

  it('breaks a long description without spaces, instead of widening the table', () => {
    renderTable();

    expect(screen.getByRole('rowheader')).toHaveClass('wrap-anywhere');
  });
});

describe('DeleteModelButton', () => {
  beforeEach(() => {
    cleanup();
  });

  it('deletes a model once the user has confirmed', async () => {
    const onDelete = vi.fn();
    const item = makeItem('1');
    render(DeleteModelButton, { props: { item, onDelete } });

    await fireEvent.click(screen.getByRole('button', { name: 'Delete model' }));
    expect(await screen.findByRole('alertdialog')).toHaveTextContent('Tartaruga 1');
    await fireEvent.click(screen.getByRole('button', { name: 'Cancel' }));
    expect(onDelete).not.toHaveBeenCalled();

    await fireEvent.click(screen.getByRole('button', { name: 'Delete model' }));
    await fireEvent.click(await screen.findByRole('button', { name: 'Delete' }));
    expect(onDelete).toHaveBeenCalledExactlyOnceWith(item);
  });
});
