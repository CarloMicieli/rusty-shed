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
