import type { Component } from 'svelte';

/**
 * Represents a single navigation feature
 */
export interface NavigationItem {
  /**
   * Unique identifier for the navigation item
   * @example 'home', 'collection', 'finance'
   */
  id: string;

  /**
   * Paraglide message function that returns the localized label
   * @example () => m.app_home()
   */
  label: () => string;

  /**
   * Optional: Shorter label for the mobile bottom bar, where space is tight
   */
  shortLabel?: () => string;

  /**
   * Lucide icon component
   * @example LayoutDashboard, TrainFront, Wallet
   */
  icon: Component;

  /**
   * Route path for navigation
   * @example '/dashboard', '/collection'
   */
  href: string;

  /**
   * Determines if item appears in mobile bottom bar (true) or More menu (false)
   */
  isPrimary: boolean;

  /**
   * Optional: Moves to the More menu of the sidebar when the window is too low for every item
   * @default false
   */
  inSidebarMore?: boolean;

  /**
   * Optional: Badge count to display (e.g., wishlist count)
   */
  badgeCount?: number;

  /**
   * Optional: Use prefix matching for active state (for routes with subroutes)
   * @default false (uses exact match)
   * @example true for '/accessories' to match '/accessories/tracks', '/accessories/scenery', etc.
   */
  usePrefixMatch?: boolean;

  /**
   * Optional: Additional route prefixes that should mark this item as active.
   * Useful when a feature has sub-routes at a different path (e.g. /collection/{id}).
   * @example ['/collection'] for the 'collection' nav item to stay active on detail pages
   */
  additionalPrefixes?: string[];
}

/**
 * A labelled section of the desktop sidebar
 */
export interface NavigationGroup {
  id: string;
  label: () => string;
  items: NavigationItem[];
}

/**
 * Props for the AddMenu component
 */
export interface AddMenuProps {
  open: boolean;
  onClose: () => void;
  onAddPurchase: () => void;
  onAddWishlistItem: () => void;
  onLogMaintenance: () => void;
}

/**
 * Props for the MoreMenu component
 */
export interface MoreMenuProps {
  /**
   * Controls visibility of the bottom sheet
   */
  open: boolean;

  /**
   * Callback when sheet should close (backdrop tap, ESC key, or navigation)
   */
  onClose: () => void;

  /**
   * Sections of the app, one group for each row
   */
  groups: NavigationItem[][];

  /**
   * What is about the app itself, such as the settings
   */
  appItems: NavigationItem[];
}

/**
 * Props for SidebarNavigation component
 */
export interface SidebarNavigationProps {
  /**
   * Optional CSS class to apply to the sidebar root
   */
  class?: string;

  /**
   * Whether the sidebar is in collapsed (icon-only) mode
   */
  collapsed?: boolean;

  /**
   * Callback to toggle collapsed state
   */
  onToggle?: () => void;
}

/**
 * Props for BottomNavigation component
 */
export interface BottomNavigationProps {
  /**
   * Optional CSS class to apply to the navigation root
   */
  class?: string;
}
