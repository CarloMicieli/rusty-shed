import { beforeEach, describe, expect, it, vi } from 'vitest';

const invoke = vi.hoisted(() => vi.fn());
vi.mock('@tauri-apps/api/core', () => ({ invoke }));

import { CollectionItemState } from '#lib/features/collection/CollectionItemState.svelte.ts';
import { createCollectionState } from '#lib/features/collection/CollectionState.svelte.ts';

const item = (notes = '') => ({
  id: 'item-1',
  notes,
  railwayModel: { railwayModelId: 'model-1' },
  purchaseInfo: { kind: 'purchased', data: { seller: 'seller-1' } },
  rollingStocks: []
});
const details = (id: string) => ({ model: { id }, image_path: null, seller: null });

let answers: Record<string, () => unknown>;
const count = (name: string) => invoke.mock.calls.filter(([command]) => command === name).length;

describe('CollectionItemState', () => {
  beforeEach(() => {
    invoke.mockReset();
    vi.spyOn(console, 'error').mockImplementation(() => {});
    answers = {
      get_collection: () => ({ items: [item()] }),
      get_collection_item_details: () => details('model-1'),
      get_collection_item_maintenance: () => [{ id: 'card-1' }]
    };
    invoke.mockImplementation(async (command: string) => answers[command]());
  });

  const create = (id = 'item-1') => new CollectionItemState(id, createCollectionState());

  it('loads the model with its details', async () => {
    const state = create();
    expect(state.isLoading).toBe(true);
    await state.load();

    expect(state.isLoading).toBe(false);
    expect(state.item?.id).toBe('item-1');
    expect(state.model?.id).toBe('model-1');
    const call = invoke.mock.calls.find(([command]) => command === 'get_collection_item_details');
    expect(call?.[1]).toEqual({ railwayModelId: 'model-1', sellerId: 'seller-1', lang: 'en' });
  });

  it('tells a missing model from a collection that cannot be read', async () => {
    const missing = create('gone');
    await missing.load();
    expect(missing.isMissing).toBe(true);
    expect(missing.error).toBeNull();

    answers.get_collection = () => {
      throw new Error('locked');
    };
    const unread = create();
    await unread.load();
    expect(unread.isMissing).toBe(false);
    expect(unread.error?.message).toBe('locked');
    expect(unread.isLoading).toBe(false);
  });

  it('reads the collection again only when it is asked to', async () => {
    const state = create();
    await state.load();
    await state.load();
    expect(count('get_collection')).toBe(1);

    answers.get_collection = () => ({ items: [item('changed')] });
    await state.load({ refresh: true });
    expect(count('get_collection')).toBe(2);
    expect(state.item?.notes).toBe('changed');
  });

  it('keeps the details that were asked for last', async () => {
    const state = create();
    await state.load();
    let answerFirst = (_value: unknown) => {};
    answers.get_collection_item_details = () => new Promise((resolve) => (answerFirst = resolve));
    const first = state.load();
    await vi.waitFor(() => expect(count('get_collection_item_details')).toBe(2));
    answers.get_collection_item_details = () => details('new');
    await state.load();

    answerFirst(details('old'));
    await first;
    expect(state.model?.id).toBe('new');
  });

  it('clears the error once the details can be read', async () => {
    const read = answers.get_collection_item_details;
    answers.get_collection_item_details = () => {
      throw new Error('locked');
    };
    const state = create();
    await state.load();
    expect(state.error?.message).toBe('locked');
    expect(state.isLoading).toBe(false);

    answers.get_collection_item_details = read;
    await state.load();
    expect(state.error).toBeNull();
  });

  it('keeps the past services when they cannot be read again', async () => {
    const state = create();
    await state.loadServices();
    expect(state.services).toHaveLength(1);

    answers.get_collection_item_maintenance = () => {
      throw new Error('locked');
    };
    await state.loadServices();
    expect(state.servicesFailed).toBe(true);
    expect(state.services).toHaveLength(1);
  });
});
