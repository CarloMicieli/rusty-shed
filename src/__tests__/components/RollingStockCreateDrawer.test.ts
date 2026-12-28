import { beforeEach, describe, expect, it, vi } from 'vitest';
import { fireEvent, render, screen, waitFor } from '@testing-library/svelte';
import * as m from '#lib/paraglide/messages.js';
import type { RailwayModelId } from '#lib/bindings.ts';

vi.mock('#lib/features/prototypes/PrototypeLibrary.svelte.ts', async (importOriginal) =>
  (await import('../mocks/prototype-library')).withPrototypeLibrary(importOriginal)
);
vi.mock('$app/forms', () => import('../mocks/submittable-forms'));
vi.mock('#lib/bindings.ts', () => ({
  commands: {
    addRollingStockToModel: vi.fn(),
    setRollingStockCoupler: vi.fn(),
    getCouplerTypes: vi.fn(),
    getPrototypes: vi.fn(),
    getLiveries: vi.fn()
  }
}));
vi.mock('#lib/toaster.ts', () => ({ toaster: { error: vi.fn(), success: vi.fn() } }));

import { commands } from '#lib/bindings.ts';
import { toaster } from '#lib/toaster.ts';
import RollingStockCreateDrawer from '#lib/features/catalog/components/RollingStockCreateDrawer.svelte';
import { e646, e656 } from '../lib/features/prototypes/fixtures';

const lengthLabel = `${m.rolling_stock_field_length()} (mm)`;
const technical = () => screen.getByRole('button', { name: m.specs_drawer_section_technical() });
const roadNumber = () => screen.getByLabelText(m.rolling_stock_field_road_number());
const save = () => fireEvent.click(screen.getByRole('button', { name: m.specs_drawer_save() }));

async function choose(field: string, option: RegExp) {
  const trigger = document.getElementById(field) as HTMLElement;
  await fireEvent.pointerDown(trigger, { button: 0, pointerType: 'mouse' });
  await fireEvent.click(trigger);
  const item = await screen.findByRole('option', { name: option });
  await fireEvent.pointerUp(item);
  await fireEvent.click(item);
}

async function renderFilledDrawer() {
  const props = { onCreated: vi.fn(), onClose: vi.fn() };
  render(RollingStockCreateDrawer, {
    open: true,
    railwayModelId: 'trn:railway-model:rivarossi:hr2906' as RailwayModelId,
    ...props
  });
  await waitFor(() => expect(commands.getPrototypes).toHaveBeenCalled());
  await fireEvent.click(document.getElementById('proto-prototype') as HTMLElement);
  await fireEvent.click(await screen.findByRole('button', { name: /E\.656/ }));
  await fireEvent.input(roadNumber(), { target: { value: '656 001' } });
  await screen.findByLabelText(lengthLabel);
  return props;
}

describe('RollingStockCreateDrawer', () => {
  beforeEach(() => {
    vi.spyOn(console, 'error').mockImplementation(() => {});
    vi.mocked(commands.getPrototypes).mockResolvedValue([e646, e656] as never);
    vi.mocked(commands.getLiveries).mockResolvedValue([]);
    vi.mocked(commands.getCouplerTypes).mockResolvedValue([
      { id: 'coupler-1', manufacturer: 'Roco', name: '40270', compatible_socket: 'NEM_362' }
    ] as never);
    vi.mocked(commands.addRollingStockToModel).mockResolvedValue({
      rollingStockId: 'rs-1',
      ownedRollingStockId: 'owned-1'
    } as never);
    vi.mocked(commands.setRollingStockCoupler).mockResolvedValue(null);
  });

  it('says next to the field that the length must be greater than zero', async () => {
    await renderFilledDrawer();
    await fireEvent.input(screen.getByLabelText(lengthLabel), { target: { value: '0' } });
    // The message must be seen even when the section is folded
    await fireEvent.click(technical());
    await waitFor(() => expect(screen.queryByLabelText(lengthLabel)).toBeNull());

    await save();

    expect(await screen.findByText(m.input_invalid_length())).toBeInTheDocument();
    expect(screen.getByLabelText(lengthLabel)).toBeInvalid();
    expect(screen.getByLabelText(lengthLabel)).toHaveValue(0);
    expect(roadNumber()).toHaveValue('656 001');
    expect(commands.addRollingStockToModel).not.toHaveBeenCalled();
  });

  it('says next to the field that the minimum radius must be greater than zero', async () => {
    await renderFilledDrawer();
    const radius = screen.getByLabelText(new RegExp(m.vehicle_minimum_radius()));
    // A message of the web view would come before this one, in the language of the system
    expect(radius.closest('form')).toHaveAttribute('novalidate');
    await fireEvent.input(radius, { target: { value: '-3' } });

    await save();

    expect(await screen.findByText(m.input_invalid_length())).toBeInTheDocument();
    expect(radius).toBeInvalid();
    expect(commands.addRollingStockToModel).not.toHaveBeenCalled();
  });

  it('keeps the values when the backend refuses them, so that they can be saved again', async () => {
    vi.mocked(commands.addRollingStockToModel).mockRejectedValueOnce(new Error('refused'));
    const { onCreated, onClose } = await renderFilledDrawer();
    await fireEvent.input(screen.getByLabelText(lengthLabel), { target: { value: '210' } });

    await save();

    expect(await screen.findByText(m.rolling_stock_create_error())).toBeInTheDocument();
    await vi.advanceTimersByTimeAsync(50);
    expect(roadNumber()).toHaveValue('656 001');
    expect(screen.getByLabelText(lengthLabel)).toHaveValue(210);
    expect(onClose).not.toHaveBeenCalled();

    await save();

    await waitFor(() => expect(onCreated).toHaveBeenCalledExactlyOnceWith('rs-1'));
    expect(onClose).toHaveBeenCalledOnce();
    expect(commands.addRollingStockToModel).toHaveBeenLastCalledWith({
      railwayModelId: 'trn:railway-model:rivarossi:hr2906',
      rollingStock: expect.objectContaining({
        prototype: { kind: 'existing', id: e656.id },
        roadNumber: '656 001',
        lengthOverBuffers: { millimeters: '210', inches: null }
      })
    });
  });

  it('closes when only the coupler fails, so that the vehicle is not added twice', async () => {
    vi.mocked(commands.setRollingStockCoupler).mockRejectedValueOnce(new Error('refused'));
    const { onCreated, onClose } = await renderFilledDrawer();
    await fireEvent.click(screen.getByRole('button', { name: m.specs_drawer_section_coupling() }));
    await choose('drawer-coupling-socket', /NEM 362/);
    await choose('drawer-coupler-type', /40270/);

    await save();

    await waitFor(() => expect(onClose).toHaveBeenCalledOnce());
    expect(onCreated).toHaveBeenCalledExactlyOnceWith('rs-1');
    expect(toaster.error).toHaveBeenCalledWith(m.rolling_stock_create_coupler_error());
    expect(toaster.success).not.toHaveBeenCalled();
  });
});
