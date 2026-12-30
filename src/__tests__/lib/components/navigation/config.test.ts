import { describe, it, expect } from 'vitest';
import {
  MORE_MENU_GROUPS,
  NAVIGATION_GROUPS,
  NAVIGATION_ITEMS,
  PRIMARY_ITEMS,
  SECONDARY_ITEMS,
  SIDEBAR_MORE_ITEMS,
  SIDEBAR_SHORT_GROUPS
} from '#lib/components/navigation/config.ts';
import { isActive } from '#lib/components/navigation/utils.ts';

/**
 * Tests for navigation config changes introduced in feature 027-wishlist-item-detail.
 * Verifies that the wishlists nav item stays highlighted on /wishlists/* paths.
 */
describe('Navigation config - wishlists additionalPrefixes', () => {
  const wishlistsItem = NAVIGATION_ITEMS.find((item) => item.id === 'wishlists');

  it('wishlists nav item uses prefix match for /wishlists', () => {
    expect(wishlistsItem?.usePrefixMatch).toBe(true);
    expect(wishlistsItem?.href).toBe('/wishlists');
  });

  it('isActive returns true for /wishlists/abc/items/xyz', () => {
    expect(wishlistsItem).toBeDefined();
    expect(isActive(wishlistsItem!, '/wishlists/abc/items/xyz')).toBe(true);
  });

  it('isActive returns true for exact /wishlists match', () => {
    expect(wishlistsItem).toBeDefined();
    expect(isActive(wishlistsItem!, '/wishlists')).toBe(true);
  });

  it('isActive returns false for unrelated paths', () => {
    expect(wishlistsItem).toBeDefined();
    expect(isActive(wishlistsItem!, '/collection')).toBe(false);
    expect(isActive(wishlistsItem!, '/dashboard')).toBe(false);
    expect(isActive(wishlistsItem!, '/finance')).toBe(false);
  });
});

describe('Navigation config - groups', () => {
  it('groups the sections by what the user is doing', () => {
    expect(NAVIGATION_GROUPS.map((g) => [g.id, g.items.map((i) => i.id)])).toEqual([
      ['models', ['home', 'collection', 'wishlists']],
      ['workshop', ['spare-parts', 'maintenance', 'depot', 'dcc-management']],
      ['layout', ['accessories', 'train-formations']],
      ['library', ['publications', 'prototypes']],
      ['money', ['finance']]
    ]);
  });

  it('keeps home, collection and wishlists in the mobile bar', () => {
    expect(PRIMARY_ITEMS.map((i) => i.id)).toEqual(['home', 'collection', 'wishlists']);
  });

  it('has every item either in the short sidebar or in its More menu', () => {
    const short = SIDEBAR_SHORT_GROUPS.flatMap((g) => g.items.map((i) => i.id));
    const more = SIDEBAR_MORE_ITEMS.map((i) => i.id);
    expect(short).toEqual([
      'home',
      'collection',
      'wishlists',
      'spare-parts',
      'maintenance',
      'depot',
      'finance'
    ]);
    expect([...short, ...more].sort()).toEqual(NAVIGATION_ITEMS.map((i) => i.id).sort());
  });

  it('has every secondary item in the More menu of the phones, in full rows of three', () => {
    expect(MORE_MENU_GROUPS.flat()).toEqual(SECONDARY_ITEMS);
    expect(MORE_MENU_GROUPS.map((group) => group.length)).toEqual([3, 3, 3]);
  });
});
