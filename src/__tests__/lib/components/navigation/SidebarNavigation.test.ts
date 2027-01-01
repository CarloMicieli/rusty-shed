import { afterEach, describe, it, expect, vi, beforeEach } from 'vitest';
import { render, screen, waitFor, within } from '@testing-library/svelte';
import userEvent from '@testing-library/user-event';
import SidebarNavigation from '#lib/components/SidebarNavigation.svelte';
import { settingsState } from '#lib/state/settings.svelte.ts';

// Mock $app/state
const route = vi.hoisted(() => ({ pathname: '/dashboard' }));
vi.mock('$app/state', () => ({
  page: {
    get url() {
      return { pathname: route.pathname };
    }
  }
}));

// Mock $app/paths
vi.mock('$app/paths', () => ({
  resolve: (path: string) => (path.startsWith('/') ? path : `/${path}`)
}));

// Mock paraglide messages with new navigation keys
vi.mock('#lib/paraglide/messages.js', async (importOriginal) => ({
  ...(await importOriginal<object>()),
  app_name: () => 'Rusty Shed',
  app_nav_main: () => 'Main navigation',
  app_nav_group_models: () => 'Your models',
  app_nav_group_workshop: () => 'Workshop',
  app_nav_group_layout: () => 'Layout',
  app_nav_group_library: () => 'Library',
  app_nav_group_money: () => 'Money',
  app_home: () => 'Home',
  app_collection: () => 'Collection',
  app_finance: () => 'Finance',
  app_wishlists: () => 'Wishlists',
  app_maintenance: () => 'Maintenance',
  app_depot: () => 'Depot',
  app_spare_parts: () => 'Spare parts',
  app_dcc_management: () => 'Digital (DCC)',
  app_accessories: () => 'Accessories',
  app_train_formations: () => 'Train Formations',
  app_publications: () => 'Publications',
  app_prototypes: () => 'Prototypes',
  app_settings: () => 'Settings',
  app_debug: () => 'Debug',
  app_more: () => 'More',
  app_version_prefix: () => 'v.',
  app_sidebar_expand: () => 'Expand sidebar',
  app_sidebar_collapse: () => 'Collapse sidebar'
}));

// Mock Badge component
vi.mock('#lib/components/index.ts', () => ({
  Badge: { name: 'Badge' }
}));

const lists = vi.hoisted(() => ({
  defaultWishlist: null as { count: number; openCount: number } | null
}));

// Mock WishlistState
vi.mock('#lib/features/wishlists/WishlistState.svelte.ts', () => ({
  getWishlistContext: () => ({
    get defaultWishlist() {
      return lists.defaultWishlist;
    }
  })
}));

// Mock locale store
vi.mock('#lib/state/locale.svelte.ts', () => ({
  localeState: {
    activeLocale: 'en',
    setActiveLocale: vi.fn()
  }
}));

// Mock app store
vi.mock('#lib/state/app.svelte.ts', () => ({
  appState: {
    version: '0.1.0',
    setVersion: vi.fn()
  }
}));

describe('SidebarNavigation', () => {
  beforeEach(() => {
    vi.clearAllMocks();
    settingsState.settings.developerMode = false;
  });

  it('renders all the desktop navigation entries including settings', () => {
    render(SidebarNavigation);

    // Check for all navigation entries rendered in the sidebar.
    expect(screen.getByText('Home')).toBeTruthy();
    expect(screen.getByText('Collection')).toBeTruthy();
    expect(screen.getByText('Finance')).toBeTruthy();
    expect(screen.getByText('Wishlists')).toBeTruthy();
    expect(screen.getByText('Maintenance')).toBeTruthy();
    expect(screen.getByText('Depot')).toBeTruthy();
    expect(screen.getByText('Digital (DCC)')).toBeTruthy();
    expect(screen.getByText('Accessories')).toBeTruthy();
    expect(screen.getByText('Train Formations')).toBeTruthy();
    expect(screen.getByText('Settings')).toBeTruthy();
  });

  it.each([false, true])(
    'shows debug in developer mode only (collapsed: %s)',
    async (collapsed) => {
      render(SidebarNavigation, { props: { collapsed } });
      expect(screen.queryByRole('link', { name: 'Debug' })).not.toBeInTheDocument();

      settingsState.settings.developerMode = true;
      expect(await screen.findByRole('link', { name: 'Debug' })).toHaveAttribute('href', '/debug');

      settingsState.settings.developerMode = false;
      await waitFor(() =>
        expect(screen.queryByRole('link', { name: 'Debug' })).not.toBeInTheDocument()
      );
    }
  );

  it('counts in a badge the models still to buy', () => {
    lists.defaultWishlist = { count: 3, openCount: 2 };
    render(SidebarNavigation);
    lists.defaultWishlist = null;

    expect(screen.getByRole('link', { name: /Wishlists/ })).toHaveTextContent(/2$/);
  });

  it('applies active state to current route', () => {
    render(SidebarNavigation);

    // Get the link for Home
    const homeLink = screen.getByText('Home').closest('a');

    // Check if active classes are applied (sidebar-primary text)
    expect(homeLink?.className).toContain('text-sidebar-primary');
  });

  it('does not apply active state to non-current routes', () => {
    render(SidebarNavigation);

    // Get the link for Collection (not current route)
    const collectionLink = screen.getByText('Collection').closest('a');

    // Check that active classes are NOT applied
    expect(collectionLink?.classList.contains('bg-primary')).toBe(false);
    expect(collectionLink?.classList.contains('text-sidebar-foreground')).toBe(true);
  });

  it('uses correct icons for each feature', () => {
    const { container } = render(SidebarNavigation);

    // Check that all navigation items have icons (lucide-svelte renders SVGs)
    const svgs = container.querySelectorAll('svg');

    // Should have multiple SVGs (icons for each nav item)
    expect(svgs.length).toBeGreaterThan(8);
  });

  it('uses Paraglide translations for labels', () => {
    render(SidebarNavigation);

    // All labels should be rendered from Paraglide message functions
    expect(screen.getByText('Home')).toBeTruthy();
    expect(screen.getByText('Finance')).toBeTruthy();
    expect(screen.getByText('Digital (DCC)')).toBeTruthy();
    expect(screen.getByText('Accessories')).toBeTruthy();
    expect(screen.getByText('Train Formations')).toBeTruthy();
  });

  it('renders nav with correct base classes', () => {
    const { container } = render(SidebarNavigation);

    const nav = container.querySelector('nav');

    expect(nav?.classList.contains('flex')).toBe(true);
    expect(nav?.classList.contains('flex-col')).toBe(true);
  });

  it('navigates to correct routes on click', () => {
    render(SidebarNavigation);

    const homeLink = screen.getByText('Home').closest('a');
    expect(homeLink?.getAttribute('href')).toBe('/dashboard');

    const collectionLink = screen.getByText('Collection').closest('a');
    expect(collectionLink?.getAttribute('href')).toBe('/collection');

    const financeLink = screen.getByText('Finance').closest('a');
    expect(financeLink?.getAttribute('href')).toBe('/finance');

    const accessoriesLink = screen.getByText('Accessories').closest('a');
    expect(accessoriesLink?.getAttribute('href')).toBe('/accessories');
  });

  it('displays app name and version info', () => {
    render(SidebarNavigation);

    expect(screen.getByRole('heading', { name: 'Rusty Shed' })).toBeTruthy();
    expect(screen.getByText(/v\./)).toBeTruthy();
  });

  it('has only the logo of the app when collapsed', () => {
    const { container } = render(SidebarNavigation, { collapsed: true });

    expect(screen.queryByRole('heading')).toBeNull();
    expect(container.querySelector('svg[viewBox="0 0 48 48"]')).toBeTruthy();
  });

  it('has keyboard-accessible navigation items', () => {
    const { container } = render(SidebarNavigation);

    const links = container.querySelectorAll('a');

    // All navigation items should be clickable links
    links.forEach((link) => {
      expect(link.tagName).toBe('A');
    });
  });

  it('labels each group of links', () => {
    render(SidebarNavigation);

    const workshop = screen.getByRole('list', { name: 'Workshop' });
    expect(within(workshop).getAllByRole('link')).toHaveLength(4);
    expect(within(workshop).getByText('Spare parts')).toBeInTheDocument();
    expect(within(workshop).getByText('Maintenance')).toBeInTheDocument();
  });

  it('keeps group names available to screen readers when collapsed', () => {
    render(SidebarNavigation, { props: { collapsed: true } });

    expect(screen.queryByText('Workshop')).not.toBeInTheDocument();
    expect(screen.getByRole('list', { name: 'Workshop' })).toBeInTheDocument();
  });

  it('scrolls to the item of the open page, also after collapsing', async () => {
    const scroll = vi.spyOn(Element.prototype, 'scrollIntoView').mockImplementation(() => {});
    const { rerender } = render(SidebarNavigation, { props: { collapsed: false } });
    const home = screen.getByRole('link', { name: 'Home' });
    expect(scroll.mock.contexts).toEqual([home]);

    await rerender({ collapsed: true });
    expect(scroll.mock.contexts).toEqual([home, home]);
    scroll.mockRestore();
  });

  describe('when the window is low', () => {
    const inMenu = [
      'Digital (DCC)',
      'Accessories',
      'Train Formations',
      'Publications',
      'Prototypes'
    ];

    /** There is no layout in these tests, so the heights are given */
    function setHeights(available: number, list: number) {
      vi.spyOn(HTMLElement.prototype, 'clientHeight', 'get').mockReturnValue(available);
      vi.spyOn(HTMLElement.prototype, 'offsetHeight', 'get').mockReturnValue(list);
    }

    afterEach(() => {
      route.pathname = '/dashboard';
    });

    it('has no More item when everything fits', () => {
      setHeights(700, 660);
      render(SidebarNavigation);
      expect(screen.queryByRole('button', { name: 'More' })).not.toBeInTheDocument();
      expect(screen.getByRole('link', { name: 'Prototypes' })).toBeInTheDocument();
    });

    it.each([false, true])(
      'moves the least used items to More (collapsed: %s)',
      async (collapsed) => {
        setHeights(520, 660);
        const user = userEvent.setup({ advanceTimers: vi.advanceTimersByTime });
        render(SidebarNavigation, { props: { collapsed } });
        const more = await screen.findByRole('button', { name: 'More' });
        expect(more).not.toHaveAttribute('aria-current');
        for (const name of inMenu) {
          expect(screen.queryByRole('link', { name })).not.toBeInTheDocument();
        }
        // A group with all its items in the menu is left out
        expect(screen.queryByRole('list', { name: 'Library' })).not.toBeInTheDocument();
        expect(screen.getByRole('link', { name: 'Finance' })).toBeInTheDocument();
        expect(screen.getByRole('link', { name: 'Settings' })).toBeInTheDocument();

        more.focus();
        await user.keyboard('{Enter}');
        const items = await screen.findAllByRole('menuitem');
        expect(items.map((item) => item.textContent?.trim())).toEqual(inMenu);
        expect(items[1]).toHaveAttribute('href', '/accessories');

        await user.keyboard('{Escape}');
        await waitFor(() => expect(screen.queryByRole('menu')).not.toBeInTheDocument());
        await waitFor(() => expect(more).toHaveFocus());
      }
    );

    it('shows More as active when the open page is in it', async () => {
      route.pathname = '/accessories/tracks';
      setHeights(520, 660);
      const user = userEvent.setup({ advanceTimers: vi.advanceTimersByTime });
      render(SidebarNavigation);
      const more = await screen.findByRole('button', { name: 'More' });
      expect(more).toHaveAttribute('aria-current', 'true');
      expect(more).toHaveClass('text-sidebar-primary');

      more.focus();
      await user.keyboard('{Enter}');
      expect(await screen.findByRole('menuitem', { name: 'Accessories' })).toHaveAttribute(
        'aria-current',
        'page'
      );
    });
  });
});
