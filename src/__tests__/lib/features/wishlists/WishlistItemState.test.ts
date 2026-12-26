import { beforeEach, describe, expect, it, vi } from 'vitest';

const commands = vi.hoisted(() => ({
  getWishlistById: vi.fn(),
  getRailwayModelById: vi.fn(),
  getImage: vi.fn()
}));
vi.mock('#lib/bindings.ts', () => ({ commands }));

import { WishlistItemState } from '#lib/features/wishlists/WishlistItemState.svelte.ts';

const wishlist = (notes: string | null = null) => ({
  id: 'w1',
  name: 'Main',
  items: [{ id: 'i1', railway_model_id: 'm1', status: 'WANTED', notes }]
});

describe('WishlistItemState', () => {
  let state: WishlistItemState;

  beforeEach(() => {
    vi.clearAllMocks();
    commands.getWishlistById.mockResolvedValue(wishlist());
    commands.getRailwayModelById.mockResolvedValue({ id: 'm1' });
    commands.getImage.mockResolvedValue('/m1.png');
    state = new WishlistItemState('w1', 'i1');
  });

  it('loads the item with its list, model and image', async () => {
    await state.load();
    expect(state.item).toMatchObject({ id: 'i1', railwayModelId: 'm1' });
    expect(state.wishlistName).toBe('Main');
    expect(state.model).toEqual({ id: 'm1' });
    expect(state.imagePath).toBe('/m1.png');
    expect(state.isMissing).toBe(false);
  });

  it.each([
    ['the list', null],
    ['the item', { ...wishlist(), items: [] }]
  ])('tells when %s is gone', async (_, answer) => {
    commands.getWishlistById.mockResolvedValue(answer);
    await state.load();
    expect(state.isMissing).toBe(true);
    expect(state.error).toBeNull();
  });

  it.each(['getWishlistById', 'getRailwayModelById', 'getImage'] as const)(
    'keeps the item when a new load fails at %s, until the next good one',
    async (command) => {
      await state.load();
      commands[command].mockRejectedValueOnce(new Error('locked'));
      await state.load();
      expect(state.error?.message).toContain('locked');
      expect(state.item?.id).toBe('i1');

      await state.load();
      expect(state.error).toBeNull();
    }
  );

  it('ignores an answer older than the one on screen', async () => {
    let answerFirst = (_: unknown) => {};
    commands.getWishlistById.mockReturnValueOnce(new Promise((resolve) => (answerFirst = resolve)));
    const first = state.load();
    commands.getWishlistById.mockResolvedValue(wishlist('new'));
    await state.load();
    answerFirst(wishlist('old'));
    await first;
    expect(state.item?.notes).toBe('new');
  });
});
