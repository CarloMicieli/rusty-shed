import { beforeEach, describe, expect, it, vi } from 'vitest';

const safeInvoke = vi.hoisted(() => vi.fn());
vi.mock('#lib/services/index.ts', () => ({
  safeInvoke,
  getErrorMessage: String,
  isRetryableError: () => false
}));
vi.mock('#lib/toaster.ts', () => ({
  toaster: { loading: vi.fn(), success: vi.fn(), error: vi.fn(), info: vi.fn() }
}));

import { WishlistState } from '#lib/features/wishlists/WishlistState.svelte.ts';

const list = (id: string, name = id) => ({
  id,
  name,
  notes: null,
  isDefault: false,
  count: 0,
  items: []
});

/** A backend whose answers arrive when the test says so */
class Backend {
  stored = [list('old')];
  #waiting: { command: string; answer: () => void }[] = [];

  invoke = (command: string, args?: { input?: { name: string }; id?: string }) => {
    if (command === 'get_wishlist_by_id') return Promise.resolve({ ok: true, data: list('any') });
    return new Promise((resolve) => {
      // A read sees what is stored when it is asked, a change is stored when it is answered
      const read = this.stored.map((wishlist) => ({ ...wishlist }));
      const answer = () => {
        if (command === 'get_wishlists') return resolve({ ok: true, data: read });
        if (command === 'delete_wishlist') {
          this.stored = this.stored.filter(({ id }) => id !== args?.id);
          return resolve({ ok: true, data: null });
        }
        const created = list('new', args?.input?.name);
        this.stored = [...this.stored, created];
        resolve({ ok: true, data: created });
      };
      this.#waiting.push({ command, answer });
    });
  };

  async answer(command: string) {
    await vi.waitFor(() =>
      expect(this.#waiting.map((request) => request.command)).toContain(command)
    );
    const index = this.#waiting.findIndex((request) => request.command === command);
    this.#waiting.splice(index, 1)[0].answer();
  }

  /** Answers everything that is asked until the work is over */
  async finish(...work: Promise<unknown>[]) {
    let isOver = false;
    const all = Promise.all(work).finally(() => (isOver = true));
    while (!isOver) {
      this.#waiting.shift()?.answer();
      await new Promise((resolve) => setTimeout(resolve));
    }
    await all;
  }
}

describe('a load of the wishlists that overlaps a change', () => {
  let backend: Backend;
  let state: WishlistState;
  const ids = () => state.wishlists.map(({ id }) => id);

  beforeEach(() => {
    backend = new Backend();
    safeInvoke.mockReset().mockImplementation(backend.invoke);
    state = new WishlistState();
  });

  it('keeps a list created before the answer arrives', async () => {
    const load = state.fetchWishlists();
    const change = state.createWishlist('New');
    await backend.answer('create_wishlist');
    await backend.finish(load, change);

    expect(ids()).toEqual(['old', 'new']);
  });

  it('keeps a list that is still being created when the answer arrives', async () => {
    const load = state.fetchWishlists();
    const change = state.createWishlist('New');
    await backend.answer('get_wishlists');
    await backend.answer('create_wishlist');
    await backend.finish(load, change);

    expect(ids()).toEqual(['old', 'new']);
  });

  it('waits for a change that was already being saved', async () => {
    const change = state.createWishlist('New');
    const load = state.fetchWishlists();
    expect(safeInvoke).not.toHaveBeenCalledWith('get_wishlists');

    await backend.answer('create_wishlist');
    await backend.finish(load, change);

    expect(ids()).toEqual(['old', 'new']);
  });

  it('does not bring back a deleted list', async () => {
    const load = state.fetchWishlists();
    const change = state.deleteWishlist('old');
    await backend.answer('delete_wishlist');
    await backend.finish(load, change);

    expect(ids()).toEqual([]);
  });

  it('reads the lists once when nothing changes meanwhile', async () => {
    const load = state.fetchWishlists();
    await backend.answer('get_wishlists');
    await load;

    expect(ids()).toEqual(['old']);
    expect(safeInvoke.mock.calls.filter(([command]) => command === 'get_wishlists')).toHaveLength(
      1
    );
  });
});
