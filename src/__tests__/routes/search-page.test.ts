import { beforeEach, describe, expect, it, vi } from 'vitest';
import { fireEvent, render, screen } from '@testing-library/svelte';
import type { GlobalSearchResultView } from '#lib/bindings.ts';

const invoke = vi.hoisted(() => vi.fn());
vi.mock('@tauri-apps/api/core', () => ({ invoke }));

import { page } from '$app/state';
import * as m from '#lib/paraglide/messages.js';
import SearchPage from '../../routes/search/+page.svelte';

function open(search: string) {
  Object.assign(page, { url: new URL(`http://localhost/search${search}`) });
  return render(SearchPage);
}

const result: GlobalSearchResultView = {
  railwayModelId: 'trn:railway-model:acme:1',
  source: 'collection',
  itemId: 'trn:collection-item:1',
  parentId: null,
  displayName: 'Test locomotive',
  manufacturerName: 'ACME',
  productCode: '60100'
};

describe('routes/search/+page.svelte', () => {
  beforeEach(() => {
    invoke.mockReset();
    invoke.mockResolvedValue({ results: [], total: 0 });
    vi.spyOn(console, 'error').mockImplementation(() => {});
  });

  it('tells how to search when there is no text', () => {
    open('');
    expect(screen.getByRole('heading', { name: m.search_page_title() })).toBeInTheDocument();
    expect(screen.getByText(m.search_min_length_hint())).toBeInTheDocument();
    expect(invoke).not.toHaveBeenCalled();
  });

  it.each(['?q=a', '?q=%20%20%20'])(
    'does not search for a text that is too short: %s',
    (search) => {
      open(search);
      expect(invoke).not.toHaveBeenCalled();
      expect(screen.queryByText(m.search_no_results_title())).not.toBeInTheDocument();
    }
  );

  it('searches for the text in the address', async () => {
    invoke.mockResolvedValue({ results: [result], total: 1 });
    const { container } = open('?q=steam');
    expect(container.querySelector('.animate-spin')).not.toBeNull();
    expect(
      screen.getByRole('heading', { name: m.search_results_for({ query: 'steam' }) })
    ).toBeInTheDocument();

    expect(await screen.findByRole('button', { name: /Test locomotive/ })).toBeInTheDocument();
    expect(screen.getByText(m.search_result_count({ count: 1 }))).toBeInTheDocument();
    expect(container.querySelector('.animate-spin')).toBeNull();
    expect(invoke.mock.calls.map((call) => call.slice(0, 2))).toEqual([
      ['global_search', { args: { query: 'steam', lang: 'en', offset: 0 } }]
    ]);
  });

  it('says when nothing was found', async () => {
    open('?q=steam');
    expect(await screen.findByText(m.search_no_results_title())).toBeInTheDocument();
  });

  it('shows a failure and tries again', async () => {
    invoke.mockRejectedValueOnce({ DatabaseError: { message: 'boom', error_id: 'e-1' } });
    open('?q=steam');
    expect(await screen.findByRole('alert')).toHaveTextContent(m.error_toast_database());

    invoke.mockResolvedValue({ results: [result], total: 1 });
    await fireEvent.click(screen.getByRole('button', { name: m.maintenance_error_retry() }));
    expect(await screen.findByRole('button', { name: /Test locomotive/ })).toBeInTheDocument();
  });
});
