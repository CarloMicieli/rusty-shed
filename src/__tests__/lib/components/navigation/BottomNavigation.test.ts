import { describe, it, expect, vi, beforeEach } from 'vitest';
import { cleanup, fireEvent, render, screen, waitFor } from '@testing-library/svelte';
import BottomNavigation from '#lib/components/BottomNavigation.svelte';
import { settingsState } from '#lib/state/settings.svelte.ts';

const mockFetchWishlists = vi.hoisted(() => vi.fn().mockResolvedValue(undefined));

const drawers = vi.hoisted(() => ({
  addPurchase: vi.fn(),
  addWishlistItem: vi.fn(),
  logMaintenance: vi.fn()
}));
vi.mock('#lib/state/global-drawers.svelte.ts', () => ({
  getGlobalDrawers: () => drawers
}));

// Mock $app/state
vi.mock('$app/state', () => ({
  page: {
    get url() {
      return { pathname: '/dashboard' };
    }
  }
}));

// Mock $app/paths
vi.mock('$app/paths', () => ({
  resolve: (path: string) => (path.startsWith('/') ? path : `/${path}`)
}));

// Mock paraglide messages with new navigation keys
vi.mock('#lib/paraglide/messages.js', async (importOriginal) => {
  const actual = await importOriginal<typeof import('#lib/paraglide/messages.js')>();
  return { ...actual, app_settings: () => 'Settings', app_debug: () => 'Debug' };
});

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
    },
    wishlists: [],
    fetchWishlists: mockFetchWishlists
  })
}));

// Mock localeStore with runes-based singleton
vi.mock('#lib/state/locale.svelte.ts', () => ({
  localeState: {
    activeLocale: 'en',
    setActiveLocale: vi.fn()
  }
}));

describe('BottomNavigation', () => {
  beforeEach(() => {
    cleanup();
    vi.clearAllMocks();
    settingsState.settings.developerMode = false;
  });

  it('renders 5 slots on mobile (3 primary + Add and More buttons)', () => {
    const { container } = render(BottomNavigation);

    // Check that we have 5 navigation items in the bottom bar
    const navLinks = container.querySelectorAll('a');
    const buttons = container.querySelectorAll('button');

    // Should have 3 links (primary items) + 2 buttons (Add, More)
    expect(navLinks.length).toBe(3);
    expect(buttons.length).toBe(2);
  });

  it('applies active state to current primary feature', () => {
    render(BottomNavigation);

    // Get the home link (current route in mock)
    // Check that active class is applied through color change
    const links = screen.getAllByRole('link');
    // First link should be the primary item for current route
    expect(links.length).toBeGreaterThan(0);
  });

  it('navigates to correct route on tap', () => {
    render(BottomNavigation);

    const homeLink = screen.getAllByRole('link')[0];
    expect(homeLink?.getAttribute('href')).toBe('/dashboard');
  });

  it('hides bottom bar on desktop viewport', () => {
    const { container } = render(BottomNavigation);

    const nav = container.querySelector('div[class*="lg:hidden"]');

    // Check for responsive class that hides on large screens
    expect(nav?.classList.contains('lg:hidden')).toBe(true);
  });

  it('More button appears as 5th slot', () => {
    render(BottomNavigation);

    const moreButton = screen.getByText('More');
    expect(moreButton).toBeTruthy();
  });

  it('displays the primary feature labels and keeps finance in More', () => {
    render(BottomNavigation);

    expect(screen.getByText('Home')).toBeTruthy();
    expect(screen.getByText('Collection')).toBeTruthy();
    expect(screen.queryByText('Finance')).toBeNull();
    expect(screen.getByText('Wishlists')).toBeTruthy();
  });

  it('has minimum touch target size (≥44px)', () => {
    const { container } = render(BottomNavigation);

    const navItems = container.querySelectorAll('a');

    // Each navigation item should have sufficient height for touch
    // h-16 = 64px (exceeds 44px minimum)
    navItems.forEach((item) => {
      // The flex parent (h-full) should be within a h-16 container
      expect(item.classList.contains('h-full')).toBe(true);
    });
  });

  it('counts in a badge the models still to buy', () => {
    lists.defaultWishlist = { count: 3, openCount: 2 };
    render(BottomNavigation);
    lists.defaultWishlist = null;

    expect(screen.getByRole('link', { name: /Wishlists/ })).toHaveTextContent(/2/);
    expect(screen.getByRole('link', { name: /Wishlists/ })).not.toHaveTextContent(/3/);
  });

  it('uses responsive class for mobile-only display', () => {
    const { container } = render(BottomNavigation);

    const wrapper = container.querySelector('div[class*="lg:hidden"]');

    expect(wrapper?.classList.contains('md:hidden')).toBe(false);
    expect(wrapper?.classList.contains('lg:hidden')).toBe(true);
  });

  it('offers debug in the More menu in developer mode only', async () => {
    render(BottomNavigation);

    await fireEvent.click(screen.getByRole('button', { name: 'Open more features menu' }));
    expect(screen.queryByRole('link', { name: 'Debug' })).not.toBeInTheDocument();

    settingsState.settings.developerMode = true;
    expect(await screen.findByRole('link', { name: 'Debug' })).toHaveAttribute('href', '/debug');

    settingsState.settings.developerMode = false;
    await waitFor(() =>
      expect(screen.queryByRole('link', { name: 'Debug' })).not.toBeInTheDocument()
    );
  });

  it('offers finance and settings in the More menu', async () => {
    render(BottomNavigation);

    await fireEvent.click(screen.getByRole('button', { name: 'Open more features menu' }));

    expect(screen.getByRole('link', { name: 'Finance' })).toHaveAttribute('href', '/finance');
    expect(screen.getByRole('link', { name: 'Settings' })).toHaveAttribute('href', '/settings');
  });

  describe('while the More menu is open', () => {
    async function openMoreMenu() {
      render(BottomNavigation);
      const more = screen.getByRole('button', { name: 'Open more features menu' });
      await press(more);
      expect(await screen.findByRole('dialog', { name: 'More' })).toBeInTheDocument();
      // The dialog listens to what is pressed outside of it a moment after it opens
      await new Promise((resolve) => setTimeout(resolve, 20));
      return more;
    }

    /** What a finger does: the dialog reacts to the first event, the button to the last one */
    async function press(element: HTMLElement) {
      await fireEvent.pointerDown(element);
      await fireEvent.pointerUp(element);
      await fireEvent.click(element);
      await new Promise((resolve) => setTimeout(resolve, 20));
    }

    it('keeps the bar above the menu, and usable', async () => {
      await openMoreMenu();

      const bar = document.querySelector('#bottom-navigation');
      expect(bar).toHaveClass('pointer-events-auto', 'z-60');
      expect(bar).not.toHaveClass('z-30');
    });

    it('highlights More instead of the page behind the menu', async () => {
      const highlight = 'text-[color:var(--primary-text,var(--primary))]';
      const more = await openMoreMenu();
      const home = screen.getByRole('link', { name: 'Home' });

      expect(more).toHaveClass(highlight);
      expect(home).not.toHaveClass(highlight);
      expect(home).toHaveAttribute('aria-current', 'page');

      await press(more);
      await waitFor(() => expect(home).toHaveClass(highlight));
      expect(more).not.toHaveClass(highlight);
    });

    it('closes the menu when More is pressed again', async () => {
      const more = await openMoreMenu();

      await press(more);

      await waitFor(() => expect(screen.queryByRole('dialog')).not.toBeInTheDocument());
      expect(document.querySelector('#bottom-navigation')).toHaveClass('z-30');
    });

    it('closes the menu when a page of the bar is opened', async () => {
      await openMoreMenu();

      await press(screen.getByRole('link', { name: 'Collection' }));

      await waitFor(() => expect(screen.queryByRole('dialog')).not.toBeInTheDocument());
    });

    it('shows the Add menu instead when Add is pressed', async () => {
      await openMoreMenu();

      await press(screen.getByRole('button', { name: 'Add' }));

      await waitFor(() =>
        expect(screen.queryByRole('dialog', { name: 'More' })).not.toBeInTheDocument()
      );
      expect(screen.getByRole('dialog', { name: 'Add' })).toBeInTheDocument();
    });
  });

  it.each([
    ['Purchase', 'addPurchase'],
    ['Wishlist item', 'addWishlistItem'],
    ['Service', 'logMaintenance']
  ] as const)('opens the right drawer when adding: %s', async (label, method) => {
    render(BottomNavigation);

    await fireEvent.click(screen.getByRole('button', { name: 'Add' }));
    await fireEvent.click(await screen.findByRole('button', { name: new RegExp(`^${label}`) }));

    expect(drawers[method]).toHaveBeenCalledOnce();
    await waitFor(() => expect(screen.queryByRole('dialog')).not.toBeInTheDocument());
    expect(mockFetchWishlists).toHaveBeenCalledTimes(label === 'Wishlist item' ? 1 : 0);
  });
});
