import { beforeEach, expect, it, vi } from 'vitest';
const { invoke } = vi.hoisted(() => ({ invoke: vi.fn() }));
vi.mock('@tauri-apps/api/core', () => ({ invoke }));
vi.mock('#lib/toaster.ts', () => ({
  toaster: { success: vi.fn(), error: vi.fn(), loading: vi.fn() }
}));
import { createWishlistState } from '#lib/features/wishlists/WishlistState.svelte.ts';
import type { AddRailwayModelToWishListArgs } from '#lib/bindings.ts';

const item = (id: string) => ({
  id,
  railwayModelId: 'm-' + id,
  priority: 'NORMAL',
  status: 'WANTED',
  addedDate: '2026-01-01',
  trackedPrices: []
});
beforeEach(() => {
  const lists: Record<string, ReturnType<typeof item>[]> = {
    a: [item('a1')],
    b: [item('b1'), item('b2')]
  };
  invoke.mockReset();
  invoke.mockImplementation(
    async (cmd: string, args: { id: string; input: { itemId: string } }) => {
      if (cmd === 'get_wishlists')
        return [
          { id: 'a', name: 'A', isDefault: true, count: lists.a.length, openCount: lists.a.length },
          { id: 'b', name: 'B', isDefault: false, count: lists.b.length, openCount: lists.b.length }
        ];
      if (cmd === 'get_wishlist_by_id') return { id: args.id, items: lists[args.id] };
      if (cmd === 'move_item_to_list') {
        lists.b.push(...lists.a.splice(0, 1));
        return null;
      }
    }
  );
});
it('shows every item of a list opened after a model was moved to it', async () => {
  const s = createWishlistState();
  await s.fetchWishlists();
  await s.moveItemToList('a1', 'a', 'b');
  await s.selectWishlist('b');
  expect(s.wishlistItems.map((i) => i.id).sort()).toEqual(['a1', 'b1', 'b2']);
});

/** Holds back the reply to the next `cmd`; the backend has already answered it by then. */
function holdNext(cmd: string) {
  const backend = invoke.getMockImplementation()!;
  let release = () => {};
  const released = new Promise<void>((resolve) => (release = resolve));
  let held = false;
  invoke.mockImplementation(async (name: string, args: unknown) => {
    if (name !== cmd || held) return backend(name, args);
    held = true;
    const reply = structuredClone(await backend(name, args));
    await released;
    return reply;
  });
  return release;
}
const ids = (s: ReturnType<typeof createWishlistState>) => s.wishlistItems.map((i) => i.id).sort();
const counts = (s: ReturnType<typeof createWishlistState>) => s.wishlists.map((w) => w.openCount);

it('counts the moved model once on the tabs', async () => {
  const s = createWishlistState();
  await s.fetchWishlists();
  await s.moveItemToList('a1', 'a', 'b');
  expect(counts(s)).toEqual([0, 3]);
  await s.selectWishlist('b');
  expect(counts(s)).toEqual([0, 3]);
});

it('shows the moved model when the list was still loading during the move', async () => {
  const s = createWishlistState();
  await s.fetchWishlists();
  const releaseLoad = holdNext('get_wishlist_by_id');
  const opening = s.selectWishlist('b');
  await s.selectWishlist('a');
  const moving = s.moveItemToList('a1', 'a', 'b');
  await vi.waitFor(() => expect(counts(s)).toEqual([0, 3]));
  releaseLoad();
  await Promise.all([opening, moving]);
  await s.selectWishlist('b');
  expect(ids(s)).toEqual(['a1', 'b1', 'b2']);
});

it('shows the moved model when the list was opened before the move was saved', async () => {
  const s = createWishlistState();
  await s.fetchWishlists();
  const backend = invoke.getMockImplementation()!;
  let save = () => {};
  const saved = new Promise<void>((resolve) => (save = resolve));
  invoke.mockImplementation(async (cmd: string, args: unknown) => {
    if (cmd === 'move_item_to_list') await saved;
    return backend(cmd, args);
  });
  const moving = s.moveItemToList('a1', 'a', 'b');
  await s.selectWishlist('b');
  expect(ids(s)).toEqual(['b1', 'b2']);
  save();
  await moving;
  expect(ids(s)).toEqual(['a1', 'b1', 'b2']);
});

it('keeps both lists when a move to an unopened list fails', async () => {
  const s = createWishlistState();
  await s.fetchWishlists();
  invoke.mockRejectedValueOnce({ DatabaseError: 'cannot move' });
  await s.moveItemToList('a1', 'a', 'b');
  expect(ids(s)).toEqual(['a1']);
  expect(counts(s)).toEqual([1, 2]);
  await s.selectWishlist('b');
  expect(ids(s)).toEqual(['b1', 'b2']);
});

it('shows every item of a list opened after a model was added to it', async () => {
  const s = createWishlistState();
  await s.fetchWishlists();
  const backend = invoke.getMockImplementation()!;
  const saved = [item('b1'), item('b2'), item('b3')];
  invoke.mockImplementation(async (cmd: string, args: { id: string }) => {
    if (cmd === 'add_railway_model_to_wish_list')
      return { modelAlreadyExisted: false, filledDetails: [] };
    if (cmd === 'get_wishlist_by_id' && args.id === 'b') return { id: 'b', items: saved };
    return backend(cmd, args);
  });
  await s.addRailwayModelToWishlist({ wishlistId: 'b' } as AddRailwayModelToWishListArgs);
  await s.selectWishlist('b');
  expect(ids(s)).toEqual(['b1', 'b2', 'b3']);
});
