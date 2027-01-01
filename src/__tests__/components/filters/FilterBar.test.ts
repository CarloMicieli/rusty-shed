import { describe, expect, it, vi } from 'vitest';
import { render, screen, within } from '@testing-library/svelte';
import userEvent from '@testing-library/user-event';
import FilterBar from '#lib/components/filters/FilterBar.svelte';
import type { FilterGroup, FilterOption } from '#lib/utils/filter-groups.ts';

function makeOption(value: string, overrides: Partial<FilterOption> = {}): FilterOption {
  return { value, label: value, selected: false, onSelect: vi.fn(), ...overrides };
}

function renderBar(groups: FilterGroup[], hasActiveFilters = true) {
  const onClear = vi.fn();
  render(FilterBar, {
    props: { query: '', searchLabel: 'Search', groups, hasActiveFilters, resultCount: 7, onClear }
  });
  return { user: userEvent.setup(), onClear };
}

describe('FilterBar', () => {
  it('selects an option from its menu', async () => {
    const fs = makeOption('FS');
    const { user } = renderBar([{ id: 'companies', title: 'Companies', options: [fs] }]);

    await user.click(screen.getByRole('button', { name: /Companies/ }));
    await user.click(await screen.findByRole('checkbox', { name: 'FS' }));

    expect(fs.onSelect).toHaveBeenCalledOnce();
  });

  it('removes each selected option from its chip', async () => {
    const fourth = makeOption('IV', { selected: true, chip: 'Era IV' });
    const { user } = renderBar([
      { id: 'epochs', title: 'Epochs', options: [makeOption('III'), fourth] }
    ]);

    expect(screen.getAllByRole('button', { name: /^Remove/ })).toHaveLength(1);
    await user.click(screen.getByRole('button', { name: 'Remove Era IV filter' }));

    expect(fourth.onSelect).toHaveBeenCalledOnce();
  });

  it('offers to clear only when there is something to clear', async () => {
    const { user, onClear } = renderBar([]);
    await user.click(screen.getByRole('button', { name: 'Clear all' }));
    expect(onClear).toHaveBeenCalledOnce();
  });

  it('does not offer to clear nothing', () => {
    renderBar([], false);
    expect(screen.queryByRole('button', { name: 'Clear all' })).not.toBeInTheDocument();
  });

  it('searches in a long list of options, and not in a short one', async () => {
    const classes = Array.from({ length: 20 }, (_, index) => makeOption(`E.${400 + index}`));
    const { user } = renderBar([
      { id: 'prototypes', title: 'Prototypes', options: classes },
      { id: 'scales', title: 'Scales', options: [makeOption('H0')] }
    ]);

    await user.click(screen.getByRole('button', { name: /Prototypes/ }));
    const search = await screen.findByRole('textbox', { name: 'Prototypes: Search…' });
    await user.type(search, 'e.41');
    expect(screen.getAllByRole('checkbox')).toHaveLength(10);
    await user.type(search, 'x');
    expect(screen.getByRole('status')).toHaveTextContent('No results found');

    await user.keyboard('{Escape}');
    await user.click(screen.getByRole('button', { name: /Scales/ }));
    expect(await screen.findByRole('checkbox', { name: 'H0' })).toBeInTheDocument();
    expect(screen.queryByRole('textbox')).not.toBeInTheDocument();
  });

  it('has the badges before the categories, which have none themselves', async () => {
    const fs = makeOption('FS', { selected: true });
    const locomotives = makeOption('Locomotives', { selected: true, count: 3 });
    const user = userEvent.setup();
    render(FilterBar, {
      props: {
        query: '',
        searchLabel: 'Search',
        groups: [{ id: 'companies', title: 'Companies', options: [fs] }],
        categories: { id: 'categories', title: 'Category', options: [locomotives] },
        countLabel: 'Models: 3',
        hasActiveFilters: true,
        resultCount: 3,
        onClear: vi.fn()
      }
    });

    const badge = screen.getByRole('button', { name: /^Remove/ });
    const chip = within(screen.getByRole('group', { name: 'Category' })).getByRole('button');
    const inOrder = [screen.getByRole('searchbox'), badge, chip, screen.getByText('Models: 3')];
    for (const [index, element] of inOrder.slice(1).entries()) {
      expect(inOrder[index].compareDocumentPosition(element)).toBe(
        Node.DOCUMENT_POSITION_FOLLOWING
      );
    }
    expect(screen.getByRole('button', { name: 'Filters, 1 active' })).toBeInTheDocument();

    await user.click(chip);
    expect(locomotives.onSelect).toHaveBeenCalledOnce();
  });

  it('has every filter in a sheet, for phones', async () => {
    const fs = makeOption('FS', { selected: true });
    const { user } = renderBar([{ id: 'companies', title: 'Companies', options: [fs] }]);

    await user.click(screen.getByRole('button', { name: 'Filters, 1 active' }));
    const sheet = within(await screen.findByRole('dialog', { name: 'Filters' }));
    await user.click(sheet.getByRole('button', { name: 'FS' }));

    expect(fs.onSelect).toHaveBeenCalledOnce();
    expect(sheet.getByRole('button', { name: 'Show results (7)' })).toBeInTheDocument();
  });
});
