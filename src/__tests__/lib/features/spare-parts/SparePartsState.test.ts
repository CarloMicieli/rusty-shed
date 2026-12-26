import { beforeEach, describe, expect, it, vi } from 'vitest';

const service = vi.hoisted(() => ({
  getSpareProducts: vi.fn(),
  getSpareProductHistory: vi.fn(),
  deleteSpareProduct: vi.fn(),
  saveSparePurchase: vi.fn(),
  deleteSparePurchase: vi.fn()
}));
vi.mock('#lib/features/spare-parts/services/SparePartsService.ts', () => service);

import { SparePartsState } from '#lib/features/spare-parts/SparePartsState.svelte.ts';
import { makeHistory, makeSpareProduct } from './fixtures';

const ok = <T>(data: T) => ({ ok: true, data });
const failure = { ok: false, error: { kind: 'database', message: 'locked', retryable: true } };
const close = makeSpareProduct('close', { name: 'Close couplers' });
const loop = makeSpareProduct('loop', { name: 'Loop couplers' });

/** Holds back one answer until the test gives it */
function later() {
  let give = (_: unknown) => {};
  const answer = new Promise((resolve) => (give = resolve));
  return { answer, give };
}

describe('SparePartsState', () => {
  let state: SparePartsState;

  beforeEach(() => {
    vi.resetAllMocks();
    service.getSpareProducts.mockResolvedValue(ok([close, loop]));
    service.getSpareProductHistory.mockImplementation(async (id: string) =>
      ok(makeHistory(id === 'close' ? close : loop))
    );
    state = new SparePartsState();
  });

  it('finds products by their name', async () => {
    expect(state.products).toBeNull();
    await state.load();
    expect(state.found).toEqual([close, loop]);
    state.query = 'loop';
    expect(state.found).toEqual([loop]);
  });

  it('ignores a list that answers after a newer one', async () => {
    const { answer, give } = later();
    service.getSpareProducts.mockReturnValueOnce(answer);
    const old = state.load();
    await state.load();
    give(failure);
    await old;
    expect(state.products).toHaveLength(2);
    expect(state.error).toBeNull();
  });

  it('keeps the products when a load fails, and tells why until the next one', async () => {
    await state.load();
    service.getSpareProducts.mockResolvedValueOnce(failure);
    await state.load();
    expect(state.error).toEqual(failure.error);
    expect(state.products).toHaveLength(2);
    await state.load();
    expect(state.error).toBeNull();
  });

  it('shows the last answer when details are opened again before their first one', async () => {
    const answers = [later(), later(), later()];
    for (const { answer } of answers) service.getSpareProductHistory.mockReturnValueOnce(answer);
    const shown = ['close', 'loop', 'close'].map((id) => state.show(id));
    answers[2].give(ok(makeHistory({ ...close, stock: 7 })));
    answers[0].give(ok(makeHistory({ ...close, stock: 1 })));
    answers[1].give(failure);
    await Promise.all(shown);
    expect(state.history?.product.stock).toBe(7);
    expect(state.historyError).toBeNull();
  });

  it('leaves the details closed when their answer comes too late', async () => {
    const { answer, give } = later();
    service.getSpareProductHistory.mockReturnValueOnce(answer);
    const shown = state.show('close');
    state.closeDetails();
    give(ok(makeHistory(close)));
    await shown;
    expect(state.history).toBeNull();

    await state.load();
    expect(service.getSpareProductHistory).toHaveBeenCalledOnce();
  });

  it('tells when the details could not be read, apart from the list', async () => {
    service.getSpareProductHistory.mockResolvedValueOnce(failure);
    await state.show('close');
    expect(state.historyError).toEqual(failure.error);
    expect(state.error).toBeNull();
  });

  const purchase = {
    sellerId: 'shop',
    quantity: 2,
    unitPrice: { amount: 800, currency: 'EUR' as const },
    purchaseDate: '2026-01-10'
  };
  const changes: [keyof typeof service, () => Promise<{ ok: boolean }>][] = [
    ['deleteSpareProduct', () => state.deleteProduct('loop')],
    ['saveSparePurchase', () => state.savePurchase('close', null, purchase)],
    ['deleteSparePurchase', () => state.deletePurchase('close', 'purchase')]
  ];

  it.each(changes)(
    '%s loads the list and the open details once saved, and returns a failure',
    async (name, change) => {
      await state.show('close');
      service[name].mockResolvedValueOnce(ok(null));
      expect((await change()).ok).toBe(true);
      expect(service.getSpareProducts).toHaveBeenCalledOnce();
      expect(service.getSpareProductHistory).toHaveBeenCalledTimes(2);

      service[name].mockResolvedValueOnce(failure);
      expect(await change()).toEqual(failure);
      expect(service.getSpareProducts).toHaveBeenCalledOnce();
      expect(state.error).toBeNull();
    }
  );
});
