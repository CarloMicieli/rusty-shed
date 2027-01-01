import { render, screen } from '@testing-library/svelte';
import userEvent from '@testing-library/user-event';
import { afterEach, describe, expect, it, vi } from 'vitest';
import { overwriteGetLocale } from '#lib/paraglide/runtime.js';
import Harness from './EpochPickerHarness.svelte';

const button = (name: string) => screen.getByRole('button', { name });
const isSelected = (name: string) => button(name).getAttribute('aria-pressed') === 'true';

describe('EpochPicker', () => {
  afterEach(() => overwriteGetLocale(() => 'en'));

  it('describes an epoch in the language of the app', async () => {
    overwriteGetLocale(() => 'it');
    render(Harness, { value: null, onchange: vi.fn() });

    await userEvent.setup().tab();

    const tooltip = await screen.findByRole('tooltip');
    expect(tooltip).toHaveTextContent('Epoca I');
    expect(tooltip).toHaveTextContent('Ferrovie di Stato');
  });

  it.each(['Va', 'Vb', 'IVb'])('shows %s as selected', (epoch) => {
    render(Harness, { value: epoch, onchange: vi.fn() });

    expect(isSelected(epoch)).toBe(true);
    expect(isSelected('V')).toBe(false);
  });

  it('shows both ends of a range with a half epoch, and removes one', async () => {
    const onchange = vi.fn();
    render(Harness, { value: 'IVb/V', onchange });
    expect(isSelected('IVb')).toBe(true);
    expect(isSelected('V')).toBe(true);

    await userEvent.setup().click(button('IVb'));

    expect(onchange).toHaveBeenCalledWith('V');
  });

  it('shows an uncommon epoch, which can be removed', async () => {
    const onchange = vi.fn();
    render(Harness, { value: 'IIIc', onchange });
    expect(isSelected('IIIc')).toBe(true);

    await userEvent.setup().click(button('IIIc'));

    expect(onchange).toHaveBeenCalledWith(null);
  });

  it('has one tab stop for each epoch', async () => {
    render(Harness, { value: null, onchange: vi.fn() });
    const user = userEvent.setup();

    const stops: string[] = [];
    for (let i = 0; i < 8; i++) {
      await user.tab();
      stops.push(document.activeElement?.textContent.trim() ?? '');
    }

    expect(stops).toEqual(['I', 'II', 'III', 'IV', 'V', 'Vm', 'VI', 'IIa']);
  });

  it('picks an epoch with the mouse and with the keyboard', async () => {
    const onchange = vi.fn();
    render(Harness, { value: null, onchange });
    const user = userEvent.setup();

    await user.click(button('III'));
    expect(onchange).toHaveBeenLastCalledWith('III');

    button('IV').focus();
    await user.keyboard('{Enter}');
    expect(onchange).toHaveBeenLastCalledWith('III/IV');
  });

  it('picks a half epoch in place of the current one', async () => {
    const onchange = vi.fn();
    render(Harness, { value: 'IV', onchange });

    await userEvent.setup().click(button('Vb'));

    expect(onchange).toHaveBeenCalledWith('Vb');
  });
});
