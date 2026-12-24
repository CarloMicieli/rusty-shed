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
import * as m from '$lib/paraglide/messages.js';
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
        isPrimary: false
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
        usePrefixMatch: true
      },
      {
        id: 'train-formations',
        label: () => m.app_train_formations(),
        icon: Combine,
        href: '/train-formations',
        isPrimary: false,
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
        isPrimary: false
      },
      {
        id: 'prototypes',
        label: () => m.app_prototypes(),
        icon: TramFront,
        href: '/prototypes',
        isPrimary: false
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
 * Filter helper: Get primary navigation items (mobile bottom bar)
 */
export const PRIMARY_ITEMS = NAVIGATION_ITEMS.filter((item) => item.isPrimary);

/**
 * Filter helper: Get secondary navigation items (More menu)
 */
export const SECONDARY_ITEMS = NAVIGATION_ITEMS.filter((item) => !item.isPrimary);

// Development-only validation
if (import.meta.env.DEV) {
  const primaryCount = NAVIGATION_ITEMS.filter((i) => i.isPrimary).length;
  if (primaryCount !== 3) {
    console.warn(`Navigation config: Expected 3 primary items, got ${primaryCount}`);
  }
}
