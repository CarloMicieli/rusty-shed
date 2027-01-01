import { beforeEach, describe, expect, it, vi } from 'vitest';
import { cleanup, fireEvent, render, screen } from '@testing-library/svelte';
import { SvelteSet } from 'svelte/reactivity';
import FilterSheet from '#lib/components/filters/FilterSheet.svelte';
import { buildFilterGroups } from '#lib/features/collecting/utils/filter-groups.ts';

function makeProps(hasActiveFilters = true) {
  return {
    open: true,
    title: 'Filters',
    groups: buildFilterGroups({
      filters: {
        query: '',
        scale: null,
        scales: new SvelteSet(['H0']),
        companies: new SvelteSet<string>(),
        categories: new SvelteSet<string>(),
        epochs: new SvelteSet<string>(),
        tags: new SvelteSet<string>(),
        statuses: new SvelteSet(['active' as const])
      },
      availableScales: [
        { id: 'H0', display: 'H0 (1:87)' },
        { id: 'N', display: 'N (1:160)' }
      ],
      availableCompanies: [],
      availableCategories: [],
      availableEpochs: []
    }),
    hasActiveFilters,
    resultCount: 12,
    onClear: vi.fn()
  };
}

describe('FilterSheet', () => {
  beforeEach(() => {
    cleanup();
  });

  it('shows the live result count', async () => {
    const { rerender } = render(FilterSheet, { props: makeProps() });
    expect(await screen.findByRole('button', { name: 'Show results (12)' })).toBeInTheDocument();

    await rerender({ resultCount: 3 });
    expect(screen.getByRole('button', { name: 'Show results (3)' })).toBeInTheDocument();
  });

  it('marks selected values and hides groups with no options', async () => {
    render(FilterSheet, { props: makeProps() });

    expect(await screen.findByRole('button', { name: 'H0 (1:87)' })).toHaveAttribute(
      'aria-pressed',
      'true'
    );
    expect(screen.getByRole('button', { name: 'N (1:160)' })).toHaveAttribute(
      'aria-pressed',
      'false'
    );
    expect(screen.queryByRole('group', { name: 'Companies' })).not.toBeInTheDocument();
  });

  it('clears the filters, and only when there are some', async () => {
    const props = makeProps();
    render(FilterSheet, { props });
    await fireEvent.click(await screen.findByRole('button', { name: 'Clear all' }));
    expect(props.onClear).toHaveBeenCalledOnce();

    cleanup();
    render(FilterSheet, { props: makeProps(false) });
    expect(await screen.findByRole('button', { name: 'Clear all' })).toBeDisabled();
  });
});
