import { describe, it, expect, vi, beforeEach } from 'vitest';
import { render, screen, fireEvent } from '@testing-library/svelte';
import type { NavigationItem } from '#lib/components/navigation/types.ts';
import MoreMenu from '#lib/components/navigation/MoreMenu.svelte';
import IconStub from '../../../stubs/IconStub.svelte';

const iconStub = IconStub;

let currentPathname = '/maintenance';

vi.mock('$app/state', () => ({
  page: {
    get url() {
      return { pathname: currentPathname };
    }
  }
}));

// Mock $app/paths
vi.mock('$app/paths', () => ({
  resolve: (path: string) => (path.startsWith('/') ? path : `/${path}`)
}));

const mockSecondaryItems: NavigationItem[] = [
  {
    id: 'maintenance',
    label: () => 'Maintenance',
    icon: iconStub,
    href: '/maintenance',
    isPrimary: false,
    usePrefixMatch: true
  },
  {
    id: 'depot',
    label: () => 'Depot',
    icon: iconStub,
    href: '/depot',
    isPrimary: false
  },
  {
    id: 'dcc-management',
    label: () => 'Digital (DCC)',
    icon: iconStub,
    href: '/dcc-management',
    isPrimary: false
  },
  {
    id: 'accessories',
    label: () => 'Accessories',
    icon: iconStub,
    href: '/accessories',
    isPrimary: false,
    usePrefixMatch: true
  }
];

const appItems: NavigationItem[] = [
  { id: 'settings', label: () => 'Settings', icon: iconStub, href: '/settings', isPrimary: false }
];

describe('MoreMenu', () => {
  beforeEach(() => {
    vi.clearAllMocks();
    currentPathname = '/maintenance';
  });

  it('marks active route link with aria-current', () => {
    const onClose = vi.fn();

    render(MoreMenu, {
      props: {
        open: true,
        onClose,
        groups: [mockSecondaryItems.slice(0, 3), mockSecondaryItems.slice(3)],
        appItems
      }
    });

    const maintenanceLink = screen.getByRole('link', { name: /Maintenance/i });
    const depotLink = screen.getByRole('link', { name: /Depot/i });

    expect(maintenanceLink).toHaveAttribute('aria-current', 'page');
    expect(depotLink).not.toHaveAttribute('aria-current');
  });

  it('uses prefix matching when pathname is nested under a section', () => {
    currentPathname = '/accessories/layout-a';
    const onClose = vi.fn();

    render(MoreMenu, {
      props: {
        open: true,
        onClose,
        groups: [mockSecondaryItems.slice(0, 3), mockSecondaryItems.slice(3)],
        appItems
      }
    });

    const accessoriesLink = screen.getByRole('link', { name: /Accessories/i });
    expect(accessoriesLink).toHaveAttribute('aria-current', 'page');
  });

  it('calls onClose when a menu item is clicked', async () => {
    const onClose = vi.fn();

    render(MoreMenu, {
      props: {
        open: true,
        onClose,
        groups: [mockSecondaryItems.slice(0, 3), mockSecondaryItems.slice(3)],
        appItems
      }
    });

    await fireEvent.click(screen.getByRole('link', { name: /Depot/i }));
    expect(onClose).toHaveBeenCalledTimes(1);
  });

  it('keeps the groups and the settings apart', () => {
    render(MoreMenu, {
      props: {
        open: true,
        onClose: vi.fn(),
        groups: [mockSecondaryItems.slice(0, 3), mockSecondaryItems.slice(3)],
        appItems
      }
    });

    const names = screen
      .getAllByRole('list')
      .map((list) => [...list.querySelectorAll('a')].map((link) => link.textContent?.trim()));
    expect(names).toEqual([
      ['Maintenance', 'Depot', 'Digital (DCC)'],
      ['Accessories'],
      ['Settings']
    ]);
  });

  it('has a title and a button that closes it', async () => {
    const onClose = vi.fn();

    render(MoreMenu, {
      props: {
        open: true,
        onClose,
        groups: [mockSecondaryItems.slice(0, 3), mockSecondaryItems.slice(3)],
        appItems
      }
    });

    expect(screen.getByRole('dialog', { name: 'More' })).toBeInTheDocument();
    expect(onClose).not.toHaveBeenCalled();

    await fireEvent.click(screen.getByRole('button', { name: 'Close' }));
    expect(onClose).toHaveBeenCalledTimes(1);
  });
});
