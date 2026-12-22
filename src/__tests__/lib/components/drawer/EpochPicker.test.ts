import { render, screen } from '@testing-library/svelte';
import userEvent from '@testing-library/user-event';
import { describe, expect, it, vi } from 'vitest';
import Harness from './EpochPickerHarness.svelte';

/** The innermost button, as the base epochs are wrapped by the one of their tooltip. */
const button = (name: string) => screen.getAllByRole('button', { name }).at(-1)!;
const isSelected = (name: string) => button(name).classList.contains('bg-primary');

describe('EpochPicker', () => {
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

  it('picks a half epoch in place of the current one', async () => {
    const onchange = vi.fn();
    render(Harness, { value: 'IV', onchange });

    await userEvent.setup().click(button('Vb'));

    expect(onchange).toHaveBeenCalledWith('Vb');
  });
});
