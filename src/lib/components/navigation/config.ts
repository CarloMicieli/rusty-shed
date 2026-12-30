import LayoutDashboard from '@lucide/svelte/icons/layout-dashboard';
import TrainFront from '@lucide/svelte/icons/train-front';
import Wallet from '@lucide/svelte/icons/wallet';
import Heart from '@lucide/svelte/icons/heart';
import Wrench from '@lucide/svelte/icons/wrench';
import Warehouse from '@lucide/svelte/icons/warehouse';
import Bolt from '@lucide/svelte/icons/bolt';
import Cpu from '@lucide/svelte/icons/cpu';
import Blocks from '@lucide/svelte/icons/blocks';
import LibraryBig from '@lucide/svelte/icons/library-big';
import Combine from '@lucide/svelte/icons/combine';
import TramFront from '@lucide/svelte/icons/tram-front';
import * as m from '#lib/paraglide/messages.js';
import type { NavigationGroup, NavigationItem } from './types';

/**
 * Navigation grouped by what the user is doing.
 * Groups and items are ordered as they should appear in the UI
 */
export const NAVIGATION_GROUPS: NavigationGroup[] = [
  {
    id: 'models',
    label: () => m.app_nav_group_models(),
    items: [
      {
        id: 'home',
        label: () => m.app_home(),
        icon: LayoutDashboard,
        href: '/dashboard',
        isPrimary: true
      },
      {
        id: 'collection',
        label: () => m.app_collection(),
        icon: TrainFront,
        href: '/collection',
        isPrimary: true,
        usePrefixMatch: true
      },
      {
        id: 'wishlists',
        label: () => m.app_wishlists(),
        shortLabel: () => m.app_nav_wishlists_short(),
        icon: Heart,
        href: '/wishlists',
        isPrimary: true,
        usePrefixMatch: true
      }
    ]
  },
  {
    id: 'workshop',
    label: () => m.app_nav_group_workshop(),
    items: [
      {
        id: 'spare-parts',
        label: () => m.app_spare_parts(),
        icon: Bolt,
        href: '/spare-parts',
        isPrimary: false
      },
      {
        id: 'maintenance',
        label: () => m.app_maintenance(),
        icon: Wrench,
        href: '/maintenance',
        isPrimary: false,
        usePrefixMatch: true
      },
      {
        id: 'depot',
        label: () => m.app_depot(),
        icon: Warehouse,
        href: '/depot',
        isPrimary: false
      },
      {
        id: 'dcc-management',
        label: () => m.app_dcc_management(),
        icon: Cpu,
        href: '/dcc-management',
        isPrimary: false,
        inSidebarMore: true
      }
    ]
  },
  {
    id: 'layout',
    label: () => m.app_nav_group_layout(),
    items: [
      {
        id: 'accessories',
        label: () => m.app_accessories(),
        icon: Blocks,
        href: '/accessories',
        isPrimary: false,
        inSidebarMore: true,
        usePrefixMatch: true
      },
      {
        id: 'train-formations',
        label: () => m.app_train_formations(),
        icon: Combine,
        href: '/train-formations',
        isPrimary: false,
        inSidebarMore: true,
        usePrefixMatch: true
      }
    ]
  },
  {
    id: 'library',
    label: () => m.app_nav_group_library(),
    items: [
      {
        id: 'publications',
        label: () => m.app_publications(),
        icon: LibraryBig,
        href: '/publications',
        isPrimary: false,
        inSidebarMore: true
      },
      {
        id: 'prototypes',
        label: () => m.app_prototypes(),
        icon: TramFront,
        href: '/prototypes',
        isPrimary: false,
        inSidebarMore: true
      }
    ]
  },
  {
    id: 'money',
    label: () => m.app_nav_group_money(),
    items: [
      {
        id: 'finance',
        label: () => m.app_finance(),
        icon: Wallet,
        href: '/finance',
        isPrimary: false
      }
    ]
  }
];

/**
 * Every navigation item, in display order
 */
export const NAVIGATION_ITEMS: NavigationItem[] = NAVIGATION_GROUPS.flatMap((group) => group.items);

/**
 * Filter helper: Get the items that go in the More menu of the sidebar on low windows
 */
export const SIDEBAR_MORE_ITEMS = NAVIGATION_ITEMS.filter((item) => item.inSidebarMore);

/**
 * The groups of the sidebar without the items in its More menu
 */
export const SIDEBAR_SHORT_GROUPS: NavigationGroup[] = NAVIGATION_GROUPS.map((group) => ({
  ...group,
  items: group.items.filter((item) => !item.inSidebarMore)
})).filter((group) => group.items.length > 0);

/**
 * Filter helper: Get primary navigation items (mobile bottom bar)
 */
export const PRIMARY_ITEMS = NAVIGATION_ITEMS.filter((item) => item.isPrimary);

/**
 * Filter helper: Get secondary navigation items (More menu)
 */
export const SECONDARY_ITEMS = NAVIGATION_ITEMS.filter((item) => !item.isPrimary);

/**
 * The secondary items in the rows of the More menu, three by three in the order of the sidebar:
 * the workshop, the layout, and the library with the money
 */
export const MORE_MENU_GROUPS: NavigationItem[][] = [
  SECONDARY_ITEMS.slice(0, 3),
  SECONDARY_ITEMS.slice(3, 6),
  SECONDARY_ITEMS.slice(6)
];

// Development-only validation
if (import.meta.env.DEV) {
  const primaryCount = NAVIGATION_ITEMS.filter((i) => i.isPrimary).length;
  if (primaryCount !== 3) {
    console.warn(`Navigation config: Expected 3 primary items, got ${primaryCount}`);
  }
}
