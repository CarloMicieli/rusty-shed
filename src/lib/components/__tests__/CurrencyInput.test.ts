import { cleanup, render, screen } from '@testing-library/svelte';
import userEvent from '@testing-library/user-event';
import { beforeEach, describe, expect, it, vi } from 'vitest';
import CurrencyInput from '../CurrencyInput.svelte';
import * as m from '$lib/paraglide/messages.js';

function setup(value: number | null = null) {
  const onchange = vi.fn();
  const view = render(CurrencyInput, { value, symbol: '€', label: 'Price', onchange });
  return { ...view, onchange, input: screen.getByRole<HTMLInputElement>('textbox') };
}

describe('CurrencyInput', () => {
  beforeEach(() => {
    cleanup();
  });

  it('keeps what is typed as it is, and formats it when leaving', async () => {
    const { input, onchange } = setup();
    const text = '1.234,56';
    for (let i = 0; i < text.length; i++) {
      await userEvent.type(input, text[i]);
      expect(input).toHaveValue(text.slice(0, i + 1));
    }
    await userEvent.tab();
    expect(onchange).toHaveBeenLastCalledWith(123456);
    expect(input).toHaveValue('1234.56');
  });

  it('reads the amount on Enter', async () => {
    const { input, onchange } = setup(1000);
    await userEvent.clear(input);
    await userEvent.type(input, '1.299,00{Enter}');
    expect(onchange).toHaveBeenLastCalledWith(129900);
  });

  it('reads a pasted price with its currency', async () => {
    const { input, onchange } = setup();
    await userEvent.click(input);
    await userEvent.paste('€ 1.299,00');
    await userEvent.tab();
    expect(onchange).toHaveBeenLastCalledWith(129900);
    expect(input).not.toHaveAttribute('aria-invalid');
  });

  it('keeps and marks a text that is not an amount until it is corrected', async () => {
    const { input, onchange } = setup(1000);
    await userEvent.clear(input);
    await userEvent.type(input, '1.23.45');
    await userEvent.tab();
    expect(onchange).toHaveBeenLastCalledWith(NaN);
    expect(input).toHaveValue('1.23.45');
    expect(input).toHaveAttribute('aria-invalid', 'true');
    expect(input).toHaveAccessibleDescription(m.input_invalid_amount());

    await userEvent.clear(input);
    await userEvent.type(input, '123,45');
    await userEvent.tab();
    expect(onchange).toHaveBeenLastCalledWith(12345);
    expect(input).toHaveValue('123.45');
    expect(screen.queryByRole('alert')).not.toBeInTheDocument();
  });

  it('forgets the wrong text when the parent clears the value', async () => {
    const { input, rerender } = setup();
    await userEvent.type(input, '1.23.45');
    await userEvent.tab();
    await rerender({ value: 500 });
    expect(input).toHaveValue('5.00');
    expect(screen.queryByRole('alert')).not.toBeInTheDocument();
  });
});
