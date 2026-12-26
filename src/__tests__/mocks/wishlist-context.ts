type Module = typeof import('#lib/features/wishlists/WishlistState.svelte.ts');

/**
 * For `vi.mock` of `WishlistState.svelte.ts`: components get a real state without a layout around
 * them, so a test only has to mock the commands.
 */
export async function withWishlistContext(importOriginal: () => Promise<Module>): Promise<Module> {
  const original = await importOriginal();
  const state = new original.WishlistState();
  return { ...original, getWishlistContext: () => state };
}
