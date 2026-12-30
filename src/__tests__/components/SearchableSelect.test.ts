import { afterEach, beforeEach, describe, it, expect } from 'vitest';
import { render, fireEvent, screen } from '@testing-library/svelte';
import { baseLocale, overwriteGetLocale } from '#lib/paraglide/runtime.js';
import SearchableSelect from '#lib/components/SearchableSelect.svelte';
import SearchableSelectTest from './SearchableSelectTest.svelte';

describe('SearchableSelect with Snippets', () => {
  it('renders a custom trigger using the trigger snippet', () => {
    const { getByTestId } = render(SearchableSelectTest);
    const trigger = getByTestId('custom-trigger');
    expect(trigger).toBeDefined();
    expect(trigger.textContent).toBe('Italy');
  });

  it('renders custom items using the item snippet when opened', async () => {
    const { getByRole, getByTestId } = render(SearchableSelectTest);
    const triggerBtn = getByRole('button');
    await fireEvent.click(triggerBtn);

    const itItem = getByTestId('custom-item-IT');
    const deItem = getByTestId('custom-item-DE');

    expect(itItem.textContent).toBe('Italy (IT)');
    expect(deItem.textContent).toBe('Germany (DE)');
  });
});

describe('SearchableSelect in Italian', () => {
  beforeEach(() => overwriteGetLocale(() => 'it'));
  afterEach(() => overwriteGetLocale(() => baseLocale));

  it('translates its own texts', async () => {
    render(SearchableSelect, { options: [{ value: 'IT', label: 'Italia' }] });
    const trigger = screen.getByRole('button');
    expect(trigger).toHaveTextContent('-- Seleziona --');

    await fireEvent.click(trigger);
    const search = screen.getByPlaceholderText('Cerca…');
    await fireEvent.input(search, { target: { value: 'zzzz' } });
    expect(screen.getByText('Nessun risultato trovato')).toBeInTheDocument();
  });
});

describe('SearchableSelect without options', () => {
  it('says that there is nothing yet, instead of a search without results', async () => {
    const { rerender } = render(SearchableSelect, { options: [] });
    await fireEvent.click(screen.getByRole('button'));
    expect(screen.getByText('Nothing here yet')).toBeInTheDocument();
    expect(screen.queryByText('No results found')).not.toBeInTheDocument();

    await rerender({ addLabel: 'New product' });
    expect(
      screen.getByText('Nothing here yet. Use the + button next to the list: “New product”.')
    ).toBeInTheDocument();
  });
});

describe('SearchableSelect with groups', () => {
  const options = [
    { value: 'a', label: 'Zeta Models', isFavourite: true, group: 'Favourites' },
    { value: 'b', label: 'Alpha Models', group: 'Others' },
    { value: 'c', label: 'Beta Trains', group: 'Others' }
  ];

  it('shows a heading above each group and marks the favourites', async () => {
    render(SearchableSelect, { options });
    await fireEvent.click(screen.getByRole('button'));

    expect(screen.getAllByText('Favourites')).toHaveLength(1);
    expect(screen.getAllByText('Others')).toHaveLength(1);
    expect(screen.getAllByText('(favourite)')).toHaveLength(1);
    expect(screen.getByRole('button', { name: /Zeta Models/ })).toHaveTextContent('(favourite)');
  });

  it('keeps only the headings of the options found', async () => {
    render(SearchableSelect, { options });
    await fireEvent.click(screen.getByRole('button'));
    const search = screen.getByPlaceholderText('Search…');

    await fireEvent.input(search, { target: { value: 'models' } });
    expect(screen.getByText('Favourites')).toBeInTheDocument();
    expect(screen.getByText('Others')).toBeInTheDocument();
    expect(screen.queryByText('Beta Trains')).not.toBeInTheDocument();

    await fireEvent.input(search, { target: { value: 'beta' } });
    expect(screen.queryByText('Favourites')).not.toBeInTheDocument();
    expect(screen.getByText('Beta Trains')).toBeInTheDocument();
  });
});
