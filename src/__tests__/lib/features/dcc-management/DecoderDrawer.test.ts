import { cleanup, fireEvent, render, screen, waitFor, within } from '@testing-library/svelte';
import { beforeEach, describe, expect, it, vi } from 'vitest';
import { makeInstallable } from './fixtures';

const commands = vi.hoisted(() => ({
  addDecoderPurchase: vi.fn(),
  createDecoder: vi.fn(),
  getDecoderInventory: vi.fn(),
  getDecoderPurchases: vi.fn(),
  getDecoders: vi.fn(),
  getDigitalRollingStocks: vi.fn(),
  getDigitalSummary: vi.fn(),
  getInstallableRollingStocks: vi.fn(),
  getManufacturers: vi.fn(),
  getSellers: vi.fn(),
  newDigitalRollingStock: vi.fn()
}));
vi.mock('#lib/bindings.ts', () => ({ commands }));
vi.mock('#lib/toaster.ts', () => ({ toaster: { success: vi.fn() } }));

import type { Control } from '#lib/bindings.ts';
import { DccManagementState, DecoderDrawer } from '#lib/features/dcc-management/index.ts';

const decoder = {
  id: 'trn:decoder:zimo:ms450',
  manufacturerId: 'trn:manufacturer:zimo',
  productCode: 'MS450',
  decoderType: 'PLAIN',
  protocol: 'DCC',
  decoderInterface: 'PLUX_22'
};

/** Opens the form for a vehicle with a PluX 22 socket */
async function open(control: Control) {
  commands.getInstallableRollingStocks.mockResolvedValue([
    makeInstallable('1', { control, dcc_interface: 'PLUX_22' })
  ]);
  const roster = new DccManagementState();
  await roster.load();
  render(DecoderDrawer, {
    roster,
    vehicle: roster.vehicles[0],
    onClose: vi.fn(),
    onRecordPurchase: vi.fn()
  });
}

async function addDecoder() {
  await fireEvent.click(screen.getByRole('button', { name: 'Add decoder' }));
  const form = within(await screen.findByRole('dialog', { name: 'Add decoder' }));
  await fireEvent.click(await form.findByLabelText('Manufacturer *'));
  await fireEvent.click(await screen.findByRole('button', { name: 'ZIMO' }));
  await fireEvent.input(form.getByLabelText('Product code *'), { target: { value: 'MS450' } });
  await fireEvent.click(form.getByRole('button', { name: 'Save' }));
}

const chosen = () => screen.getByLabelText(/^Decoder( \*)?$/);

describe('DecoderDrawer', () => {
  beforeEach(() => {
    cleanup();
    vi.resetAllMocks();
    commands.getDecoders.mockResolvedValue([]);
    commands.getDecoderInventory.mockResolvedValue([]);
    commands.getDecoderPurchases.mockResolvedValue([]);
    commands.getDigitalRollingStocks.mockResolvedValue([]);
    commands.getDigitalSummary.mockResolvedValue({});
    commands.getManufacturers.mockResolvedValue([{ id: 'trn:manufacturer:zimo', name: 'ZIMO' }]);
    commands.getSellers.mockResolvedValue([]);
    commands.createDecoder.mockImplementation(() => {
      commands.getDecoders.mockResolvedValue([decoder]);
      return Promise.resolve(decoder.id);
    });
    commands.addDecoderPurchase.mockImplementation(() => {
      commands.getDecoderInventory.mockResolvedValue([
        { decoder: { id: decoder.id }, available: 1, installed: 0, total: 1 }
      ]);
      return Promise.resolve('trn:decoder-purchase:1');
    });
  });

  it('chooses a new decoder that came with the vehicle', async () => {
    await open('DCC_FITTED');
    await addDecoder();
    await waitFor(() => expect(chosen()).toHaveTextContent('ZIMO MS450'));
    // The socket of the vehicle is already filled in
    expect(commands.createDecoder).toHaveBeenCalledWith(
      expect.objectContaining({ decoderInterface: 'PLUX_22' })
    );
    expect(screen.getAllByRole('dialog')).toHaveLength(1);
  });

  it('asks for the purchase of a new decoder that is not in stock', async () => {
    await open('DCC_READY');
    await addDecoder();

    const purchase = within(await screen.findByRole('dialog', { name: 'Record purchase' }));
    const price = await purchase.findByLabelText(/^Unit price/i);
    await waitFor(() => expect(purchase.getByLabelText('Decoder *')).toHaveTextContent('MS450'));
    await fireEvent.input(price, { target: { value: '95' } });
    await fireEvent.blur(price);
    await fireEvent.click(purchase.getByRole('button', { name: 'Add purchase' }));

    await waitFor(() => expect(chosen()).toHaveTextContent('ZIMO MS450'));
    expect(commands.addDecoderPurchase).toHaveBeenCalledWith(
      expect.objectContaining({ decoderId: decoder.id, quantity: 1 })
    );
    expect(commands.newDigitalRollingStock).not.toHaveBeenCalled();
  });
});
