import { beforeEach, describe, expect, it, vi } from 'vitest';

const invoke = vi.hoisted(() => vi.fn());
vi.mock('@tauri-apps/api/core', () => ({ invoke }));

import { DccManagementState } from '#lib/features/dcc-management/DccManagementState.svelte.ts';
import { makeDigital, makeInstallable } from '../lib/features/dcc-management/fixtures';

let answers: Record<string, unknown>;

const commandNames = () => invoke.mock.calls.map(([command]) => command);
const changes = () => commandNames().filter((command) => !command.startsWith('get_'));

describe('DccManagementState', () => {
  beforeEach(() => {
    vi.spyOn(console, 'error').mockImplementation(() => {});
    answers = {
      get_digital_summary: { total_non_dummy: 1, digital_count: 1, percentage: 100 },
      get_digital_rolling_stocks: [makeDigital('001', { dcc_address: 44 })],
      get_installable_rolling_stocks: [makeInstallable('001', { has_decoder: true })],
      get_decoder_inventory: [],
      get_decoder_purchases: []
    };
    invoke.mockReset();
    invoke.mockImplementation(async (command: string) => {
      const answer = answers[command] ?? null;
      if (answer instanceof Error) throw answer;
      return answer;
    });
  });

  it('waits for the newest load, and ignores an older answer', async () => {
    let answerFirst = (_value: unknown) => {};
    invoke.mockImplementationOnce(() => new Promise((resolve) => (answerFirst = resolve)));
    const roster = new DccManagementState();
    const first = roster.load();

    answers.get_digital_summary = { total_non_dummy: 9, digital_count: 3, percentage: 33 };
    await roster.load();
    answerFirst({ total_non_dummy: 1, digital_count: 1, percentage: 100 });
    await first;

    expect(roster.summary?.total_non_dummy).toBe(9);
    expect(roster.isLoading).toBe(false);
  });

  it('keeps the vehicles when loading again fails, until it works', async () => {
    const roster = new DccManagementState();
    await roster.load();
    const { get_decoder_inventory: inventory } = answers;

    answers.get_decoder_inventory = new Error('Database error');
    await roster.load();
    expect(roster.error).toMatchObject({ message: 'Database error' });
    expect(roster.vehicles).toHaveLength(1);

    answers.get_decoder_inventory = inventory;
    await roster.load();
    expect(roster.error).toBeNull();
  });

  it('shows the new address when only the decoder is refused', async () => {
    const roster = new DccManagementState();
    await roster.load();
    answers.change_decoder = new Error('Out of stock');
    answers.get_digital_rolling_stocks = [makeDigital('001', { dcc_address: 45 })];

    const result = await roster.save(roster.vehicles[0], { decoderId: 'other', address: 45 });
    expect(result).toMatchObject({ ok: false, error: { message: 'Out of stock' } });
    expect(changes()).toEqual(['change_dcc_address', 'change_decoder']);
    expect(roster.vehicles[0].address).toBe(45);
  });

  it('leaves the decoder alone when the address is refused', async () => {
    const roster = new DccManagementState();
    await roster.load();
    answers.change_dcc_address = new Error('Already in use');

    const result = await roster.save(roster.vehicles[0], { decoderId: 'other', address: 45 });
    expect(result).toMatchObject({ ok: false, error: { message: 'Already in use' } });
    expect(changes()).toEqual(['change_dcc_address']);
  });

  it('loads nothing again when a purchase is refused', async () => {
    const roster = new DccManagementState();
    answers.delete_decoder_purchase = new Error('In use');

    expect(await roster.deletePurchase('purchase-1')).toMatchObject({
      ok: false,
      error: { message: 'In use' }
    });
    expect(commandNames()).toEqual(['delete_decoder_purchase']);
  });
});
