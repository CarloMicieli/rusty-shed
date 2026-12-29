import { describe, it, expect, vi, beforeEach } from 'vitest';

// Mock @tauri-apps/api/core
vi.mock('@tauri-apps/api/core', () => ({
  invoke: vi.fn()
}));

// Mock toaster
vi.mock('#lib/toaster.ts', () => ({
  toaster: {
    loading: vi.fn(),
    success: vi.fn(),
    error: vi.fn()
  }
}));

// Mock paraglide
vi.mock('#lib/paraglide/messages.js', () => ({
  collection_toast_loading: () => 'Loading...',
  collection_toast_success: () => 'Success',
  collection_toast_error: () => 'Error',
  collection_toast_retry: () => 'Retry'
}));

import { createWishlistState } from '#lib/features/wishlists/WishlistState.svelte.ts';
import { invoke, type InvokeArgs } from '@tauri-apps/api/core';

const mockInvoke = vi.mocked(invoke);
type InvokeArgType = InvokeArgs | undefined;
type Handler = (args?: InvokeArgType) => unknown;

const tauriMock = {
  handlers: new Map<string, Handler>(),
  delays: new Map<string, number>(),

  mockCommand<T>(command: string, response: T) {
    this.handlers.set(command, () => response);
  },

  mockCommandError(command: string, error: unknown) {
    this.handlers.set(command, () => {
      throw error;
    });
  },

  mockCommandWithDelay<T>(command: string, delay: number, response: T) {
    this.delays.set(command, delay);
    this.mockCommand(command, response);
  },

  mockCommandErrorWithDelay(command: string, delay: number, error: unknown) {
    this.delays.set(command, delay);
    this.mockCommandError(command, error);
  },

  reset() {
    this.handlers.clear();
    this.delays.clear();
    mockInvoke.mockReset();
    mockInvoke.mockImplementation(async (command, args) => {
      const handler = this.handlers.get(command);
      const delay = this.delays.get(command) || 0;
      if (!handler) throw new Error(`Unmocked command: ${command}`);
      if (delay > 0) await new Promise((r) => setTimeout(r, delay));
      return handler(args);
    });
  }
};

describe('WishlistState', () => {
  let wishlistService: ReturnType<typeof createWishlistState>;

  beforeEach(async () => {
    wishlistService = createWishlistState();
    tauriMock.reset();
    vi.clearAllMocks();
    tauriMock.mockCommand('get_wishlists', []);
    // Reset state by fetching empty list
    await wishlistService.fetchWishlists();
  });

  describe('fetchWishlists', () => {
    it('should load wishlists', async () => {
      const mockList = [
        {
          id: '1',
          name: 'Main',
          isDefault: true,
          count: 0,
          openCount: 0,
          updatedAt: '',
          totalValue: {}
        }
      ];
      tauriMock.mockCommand('get_wishlists', mockList);

      await wishlistService.fetchWishlists();

      expect(wishlistService.wishlists).toEqual(mockList);
      expect(wishlistService.activeWishlistId).toBe('1');
    });
  });

  describe('createWishlist', () => {
    it('should show the wishlist once it is saved', async () => {
      const inputName = 'New List';
      const result = {
        id: 'real-id',
        name: inputName,
        isDefault: false,
        count: 0,
        openCount: 0,
        updatedAt: '',
        totalValue: {}
      };

      tauriMock.mockCommandWithDelay('create_wishlist', 50, result);

      const promise = wishlistService.createWishlist(inputName);

      expect(wishlistService.wishlists).toEqual([]);

      tauriMock.mockCommand('get_wishlists', [result]);
      tauriMock.mockCommand('get_wishlist_by_id', { ...result, items: [] });
      await promise;

      expect(wishlistService.wishlists.length).toBe(1);
      expect(wishlistService.wishlists[0].id).toBe('real-id');
    });
  });
});
