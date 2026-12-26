import { fireEvent, render, screen } from '@testing-library/svelte';
import { describe, expect, it } from 'vitest';
import { FormInput } from '#lib/components/drawer/index.ts';
import RollingStockTechnicalFields from '#lib/features/rolling-stock-edit/components/RollingStockTechnicalFields.svelte';
import * as m from '#lib/paraglide/messages.js';

const lengthLabel = `${m.rolling_stock_field_length()} (mm)`;
const radiusLabel = `${m.vehicle_minimum_radius()} (mm)`;

function renderFields(values: { lengthMm?: number; minimumRadius?: number } = {}) {
  render(RollingStockTechnicalFields, {
    bodyShell: '',
    chassis: '',
    interiorLights: null,
    lights: null,
    dccInterface: '',
    control: '',
    couplingSocket: '',
    bodyShellOptions: [],
    chassisOptions: [],
    controlOptions: [],
    dccInterfaceOptions: [],
    couplingSockeOptions: [],
    section: 'technical',
    ...values
  });
}

describe('RollingStockTechnicalFields', () => {
  it.each([lengthLabel, radiusLabel])('accepts decimals in %s', async (label) => {
    renderFields();
    const input = screen.getByLabelText<HTMLInputElement>(label);

    for (const value of ['172', '172.5', '172.25']) {
      await fireEvent.input(input, { target: { value } });
      expect(input.validity.valid).toBe(true);
      expect(input).toHaveValue(Number(value));
    }

    await fireEvent.input(input, { target: { value: '-0.5' } });
    expect(input.validity.rangeUnderflow).toBe(true);
  });

  it('shows the recorded decimals', () => {
    renderFields({ lengthMm: 172.5, minimumRadius: 357.5 });

    expect(screen.getByLabelText(lengthLabel)).toHaveValue(172.5);
    expect(screen.getByLabelText(radiusLabel)).toHaveValue(357.5);
  });
});

describe('FormInput', () => {
  it('refuses decimals in a number unless a step allows them', async () => {
    render(FormInput, { label: 'Quantity', type: 'number', min: 0 });
    const input = screen.getByLabelText<HTMLInputElement>('Quantity');

    await fireEvent.input(input, { target: { value: '1.5' } });

    expect(input.validity.stepMismatch).toBe(true);
  });
});
