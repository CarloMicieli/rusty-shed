/**
 * Wishlists Feature - Public API
 *
 * This module exports the public interface for the wishlists feature.
 */

// Components
export { default as WishlistsDashboard } from './WishlistsDashboard.svelte';
export { default as AddWishlistItemDrawer } from './AddWishlistItemDrawer.svelte';

// State
export {
  createWishlistState,
  getWishlistContext,
  setWishlistContext
} from './WishlistState.svelte';
