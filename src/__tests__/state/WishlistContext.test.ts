import { render } from '@testing-library/svelte';
import { describe, expect, it, vi } from 'vitest';

vi.mock('@tauri-apps/api/core', () => ({ invoke: vi.fn() }));

import { createWishlistState } from '#lib/features/wishlists/WishlistState.svelte.ts';
import WishlistContextReader from './WishlistContextReader.svelte';

describe('Wishlist context helpers', () => {
  it('registers and retrieves wishlist state from context', () => {
    const provided = createWishlistState();
    const onRead = vi.fn();
    render(WishlistContextReader, { provided, onRead });
    expect(onRead.mock.calls[0][0]).toBe(provided);
  });

  it('throws when context is requested before initialization', () => {
    const onRead = vi.fn();
    expect(() => render(WishlistContextReader, { onRead })).toThrow('missing_context');
    expect(onRead).not.toHaveBeenCalled();
  });
});
