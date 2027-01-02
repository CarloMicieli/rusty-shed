import type { WishlistPriority } from '#lib/bindings.ts';

export { CATEGORIES, SCALES, POWER_METHODS } from '#lib/utils/enum-options.ts';

/**
 * Static dropdown options for wishlist priorities
 */
export const PRIORITIES: WishlistPriority[] = ['LOW', 'NORMAL', 'HIGH'];
