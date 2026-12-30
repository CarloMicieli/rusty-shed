import { describe, it, expect, vi, beforeEach } from 'vitest';
import { cleanup, fireEvent, render, screen, waitFor } from '@testing-library/svelte';
import { createRawSnippet } from 'svelte';

// ── Mocks ────────────────────────────────────────────────────

const mockInvoke = vi.hoisted(() => vi.fn());
const LOGO_COMMANDS = ['get_manufacturer_logos', 'get_railway_company_logos'];
vi.mock('#lib/features/prototypes/PrototypeLibrary.svelte.ts', async (importOriginal) =>
  (await import('../mocks/prototype-library')).withPrototypeLibrary(importOriginal)
);
vi.mock('#lib/state/global-drawers.svelte.ts', async (importOriginal) =>
  (await import('../mocks/global-drawers')).withGlobalDrawers(importOriginal)
);
vi.mock('@tauri-apps/api/core', () => ({ invoke: mockInvoke }));
vi.mock('@tauri-apps/api/event', () => ({
  listen: vi.fn().mockResolvedValue(vi.fn())
}));

const mockAppWindow = vi.hoisted(() => ({ onCloseRequested: vi.fn() }));
vi.mock('@tauri-apps/api/window', () => ({ getCurrentWindow: () => mockAppWindow }));

// Use the same async importOriginal pattern as other test files.
// A plain Proxy returning a function for *every* key (including ES module
// symbols like Symbol.toStringTag) confuses Vitest's module introspection
// and can cause the worker to hang before any test runs.
vi.mock('#lib/paraglide/messages.js', async (importOriginal) => {
  const actual = (await importOriginal()) as Record<string, unknown>;
  return Object.fromEntries(
    Object.entries(actual).map(([k, v]) => [k, typeof v === 'function' ? () => k : v])
  );
});

// Mock tauri-logger to prevent it from attempting `await import('@tauri-apps/plugin-log')`.
// In the test environment __TAURI_INTERNALS__ is defined (set by setup.ts), so
// isTauri=true and every log call would trigger the dynamic plugin import, which
// hangs indefinitely in happy-dom.
vi.mock('#lib/tauri-logger.ts', () => ({
  log: {
    debug: vi.fn(),
    info: vi.fn(),
    warn: vi.fn(),
    error: vi.fn(),
    trace: vi.fn()
  }
}));

vi.mock('#lib/toaster.ts', () => ({
  toaster: {
    success: vi.fn(),
    error: vi.fn(),
    loading: vi.fn(),
    signal: vi.fn(),
    warning: vi.fn()
  }
}));

// ── Settings state ──

vi.mock('#lib/state/settings.svelte.ts', () => ({
  settingsState: {
    initialize: vi.fn().mockResolvedValue(undefined),
    markOnboardingCompleted: vi.fn().mockResolvedValue(undefined),
    settings: {
      currency: 'EUR',
      language: 'en',
      theme: 'steampunk-dark',
      measureUnit: 'Metric',
      favouriteScale: '',
      powerMethod: 'DC',
      has_completed_onboarding: true
    }
  }
}));

// ── Theme store ──

vi.mock('#lib/state/theme.svelte.ts', () => ({
  themeState: {
    apply: vi.fn()
  }
}));

// ── App state store ──

vi.mock('#lib/state/app.svelte.ts', () => ({
  appState: {
    version: '',
    setVersion: vi.fn()
  }
}));

// ── Feature contexts ──

const collectionState = vi.hoisted(() => ({
  error: null as object | null,
  fetchCollection: vi.fn().mockResolvedValue(undefined),
  forceRefresh: vi.fn().mockResolvedValue(undefined),
  invalidate: vi.fn()
}));
vi.mock('#lib/features/collecting/CollectionState.svelte.ts', () => ({
  createCollectionState: () => collectionState,
  setCollectionContext: vi.fn(),
  getCollectionContext: () => collectionState,
  availableScales: []
}));

vi.mock('#lib/features/wishlists/WishlistState.svelte.ts', () => ({
  createWishlistState: vi.fn(() => ({
    fetchWishlists: vi.fn().mockResolvedValue(undefined),
    wishlists: []
  })),
  setWishlistContext: vi.fn(),
  getWishlistContext: vi.fn(() => ({ wishlists: [], fetchWishlists: vi.fn() }))
}));

const loadBudget = vi.hoisted(() => vi.fn());
const loadDueMaintenance = vi.hoisted(() => vi.fn());
vi.mock('#lib/features/dashboard/DashboardState.svelte.ts', () => ({
  DashboardState: class {
    loadBudget = loadBudget;
    loadDueMaintenance = loadDueMaintenance;
  },
  setDashboardContext: vi.fn(),
  getDashboardContext: vi.fn(() => ({}))
}));

vi.mock('#lib/features/depot/DepotState.svelte.ts', () => ({
  createDepotState: vi.fn(() => ({})),
  setDepotContext: vi.fn(),
  getDepotContext: vi.fn(() => ({}))
}));

// ── Heavy UI children ──

vi.mock('#lib/services/error-id.ts', () => ({
  generateErrorId: vi.fn(() => 'test-error-id')
}));
vi.mock('#lib/components/SidebarNavigation.svelte', () => ({
  default: function SidebarNavigationStub() {}
}));
vi.mock('#lib/components/BottomNavigation.svelte', () => ({
  default: function BottomNavigationStub() {}
}));
vi.mock('#lib/features/search/components/SearchBar.svelte', () => ({
  default: function SearchBarStub() {}
}));
vi.mock('#lib/components/ui/sonner/index.ts', () => ({
  Toaster: function ToasterStub() {}
}));
const saveInDrawer = vi.hoisted(() => ({ purchase: () => {}, service: () => {} }));
vi.mock('#lib/features/purchases/PurchaseDrawer.svelte', () => ({
  default: function PurchaseDrawerStub(_: unknown, { onSaved }: { onSaved: () => void }) {
    saveInDrawer.purchase = onSaved;
  }
}));
vi.mock('#lib/features/maintenance/components/LogMaintenanceDrawer.svelte', () => ({
  default: function LogMaintenanceDrawerStub(_: unknown, props: { onSuccess: () => void }) {
    saveInDrawer.service = props.onSuccess;
  }
}));

// ── Test target ───────────────────────────────────────────────

import { getPrototypeLibrary } from '#lib/features/prototypes/index.ts';
import { getGlobalDrawers } from '#lib/state/global-drawers.svelte.ts';
import { toaster } from '#lib/toaster.ts';
import Layout from '../../routes/+layout.svelte';

// Helper to set up a startup where every command succeeds
function mockSuccessfulStartup() {
  mockInvoke.mockImplementation(async (command: string) => {
    if (command === 'show_main_window') return null;
    if (command === 'get_app_version') return '1.0.0';
    if (command === 'init_database') return null;
    if (LOGO_COMMANDS.includes(command)) return [];
    return null;
  });
}

// Helper to create an empty children snippet
function createChildrenSnippet() {
  return createRawSnippet(() => ({
    render: () => '<span data-testid="layout-slot"></span>',
    setup: () => {}
  }));
}

/** The commands that were called, in order */
const invoked = () => mockInvoke.mock.calls.map(([command]) => command);

describe('routes/+layout.svelte', () => {
  beforeEach(async () => {
    cleanup(); // Force unmount from previous test before clearing mocks
    vi.clearAllMocks();
    // Remove any leftover #app-loading nodes
    document.getElementById('app-loading')?.remove();

    mockAppWindow.onCloseRequested.mockResolvedValue(() => {});
    loadBudget.mockResolvedValue(undefined);

    const { settingsState } = await import('#lib/state/settings.svelte.ts');
    settingsState.initialize = vi.fn().mockResolvedValue(undefined);
    settingsState.settings.has_completed_onboarding = true;
  });

  // A deferred promise that never resolves within the test lifetime, used to
  // keep the component in the "loading" state without flooding the microtask queue.
  const pendingPromise = () => new Promise<never>((resolve) => setTimeout(resolve, 60_000));

  it('renders without throwing', () => {
    mockInvoke.mockImplementation(pendingPromise);
    expect(() => render(Layout, { children: createChildrenSnippet() })).not.toThrow();
  });

  it('listens to the requests to close the window until it is removed', async () => {
    const stop = vi.fn();
    mockAppWindow.onCloseRequested.mockResolvedValue(stop);
    mockInvoke.mockImplementation(pendingPromise);

    const { unmount } = render(Layout, { children: createChildrenSnippet() });
    expect(mockAppWindow.onCloseRequested).toHaveBeenCalledOnce();
    await vi.advanceTimersByTimeAsync(0);
    expect(stop).not.toHaveBeenCalled();

    unmount();
    expect(stop).toHaveBeenCalledOnce();
  });

  it('shows a loading spinner during application initialisation', () => {
    mockInvoke.mockImplementation(pendingPromise);
    const { container } = render(Layout, { children: createChildrenSnippet() });
    const spinner = container.querySelector('.animate-spin');
    expect(spinner).not.toBeNull();
  });

  it('shows app brand during loading', () => {
    mockInvoke.mockImplementation(pendingPromise);
    render(Layout, { children: createChildrenSnippet() });
    expect(screen.getByText('app_name')).toBeInTheDocument();
  });

  it('shows a "Startup Failed" error when init_database fails', async () => {
    mockInvoke.mockImplementation(async (command: string) => {
      if (command === 'show_main_window') return null;
      if (LOGO_COMMANDS.includes(command)) return [];
      if (command === 'get_app_version') return '1.0.0';
      if (command === 'init_database') {
        throw { DatabaseError: { message: 'DB init error', error_id: 'e-1' } };
      }
      return null;
    });

    render(Layout, { children: createChildrenSnippet() });

    // Advance fake timers so the onMount async chain completes before waitFor starts polling the DOM.
    await vi.advanceTimersByTimeAsync(100);

    await waitFor(() => expect(screen.getByText('signal_failure_headline')).toBeInTheDocument(), {
      timeout: 2000
    });
  });

  it('renders the main application shell after successful startup', async () => {
    mockSuccessfulStartup();
    const { container } = render(Layout, { children: createChildrenSnippet() });
    await waitFor(
      () => {
        expect(container.querySelector('.animate-spin')).toBeNull();
        expect(screen.getByTestId('layout-slot')).toBeInTheDocument();
      },
      { timeout: 2000 }
    );
  });

  it('raises the header while the page is scrolled', async () => {
    mockSuccessfulStartup();
    const { container } = render(Layout, { children: createChildrenSnippet() });
    await screen.findByTestId('layout-slot');
    const isRaised = () => container.querySelector('[data-scrolled] > header') !== null;
    const page = container.querySelector('main > div')!;
    expect(isRaised()).toBe(false);

    page.scrollTop = 40;
    await fireEvent.scroll(page);
    expect(isRaised()).toBe(true);

    page.scrollTop = 0;
    await fireEvent.scroll(page);
    expect(isRaised()).toBe(false);
  });

  it('tells why the collection could not be loaded', async () => {
    collectionState.error = { kind: 'database', message: 'locked', retryable: true };
    mockSuccessfulStartup();
    render(Layout, { children: createChildrenSnippet() });
    await screen.findByTestId('layout-slot');
    expect(toaster.error).toHaveBeenCalledExactlyOnceWith('error_toast_database', {
      duration: 5000
    });
    collectionState.error = null;
  });

  it('marks the collection as out of date when a prototype or a livery changes', async () => {
    mockSuccessfulStartup();
    render(Layout, { children: createChildrenSnippet() });
    await screen.findByTestId('layout-slot');
    expect(collectionState.invalidate).not.toHaveBeenCalled();

    // The library that the layout gives to the pages
    await getPrototypeLibrary().deleteLivery('livery-1');
    expect(collectionState.invalidate).toHaveBeenCalledOnce();
  });

  it('loads what a purchase or a service changes once, and tells the page behind', async () => {
    mockSuccessfulStartup();
    render(Layout, { children: createChildrenSnippet() });
    await screen.findByTestId('layout-slot');
    const drawers = getGlobalDrawers();
    const reload = { purchase: vi.fn(), service: vi.fn() };
    drawers.onSaved('purchase', reload.purchase);
    drawers.onSaved('service', reload.service);
    const publicationLoads = () => invoked().filter((name) => name === 'get_publications').length;
    loadBudget.mockClear();

    drawers.addPurchase();
    await vi.advanceTimersByTimeAsync(0);
    saveInDrawer.purchase();
    expect(collectionState.forceRefresh).toHaveBeenCalledOnce();
    expect(loadBudget).toHaveBeenCalledOnce();
    expect(publicationLoads()).toBe(1);
    expect(reload.purchase).toHaveBeenCalledOnce();
    expect(reload.service).not.toHaveBeenCalled();
    expect(loadDueMaintenance).not.toHaveBeenCalled();

    drawers.logMaintenance();
    await vi.advanceTimersByTimeAsync(0);
    saveInDrawer.service();
    expect(loadDueMaintenance).toHaveBeenCalledOnce();
    expect(reload.service).toHaveBeenCalledOnce();
    expect(reload.purchase).toHaveBeenCalledOnce();
  });

  it('opens a drawer with a shortcut, but not before the app is ready', async () => {
    const pressShortcut = () => fireEvent.keyDown(window, { key: 'n', ctrlKey: true });
    mockSuccessfulStartup();
    render(Layout, { children: createChildrenSnippet() });
    await pressShortcut();
    expect(getGlobalDrawers().isPurchaseOpen).toBe(false);

    await screen.findByTestId('layout-slot');
    await pressShortcut();
    expect(getGlobalDrawers().isPurchaseOpen).toBe(true);
  });

  it('leaves nothing of the loading screen above the application shell', async () => {
    // Animations that never end, to see what is on the page while they run
    const animate = vi
      .spyOn(Element.prototype, 'animate')
      .mockImplementation(
        () => ({ cancel: vi.fn(), currentTime: 0, onfinish: null }) as unknown as Animation
      );
    mockSuccessfulStartup();
    render(Layout, { children: createChildrenSnippet() });
    await screen.findByTestId('layout-slot');
    expect(screen.queryByText('app_loading_message')).toBeNull();
    animate.mockRestore();
  });

  it('calls init_database during startup', async () => {
    mockSuccessfulStartup();
    render(Layout, { children: createChildrenSnippet() });
    await waitFor(() => expect(invoked()).toContain('init_database'), {
      timeout: 2000
    });
  });

  it('keeps the page unmounted until init_database completes', async () => {
    let finishInit: (result: null) => void = () => {};
    mockInvoke.mockImplementation((command: string) =>
      command === 'init_database'
        ? new Promise((resolve) => (finishInit = resolve))
        : Promise.resolve(LOGO_COMMANDS.includes(command) ? [] : null)
    );

    render(Layout, { children: createChildrenSnippet() });
    await waitFor(() => expect(invoked()).toContain('init_database'), {
      timeout: 2000
    });

    // The page queries the database on mount, so it must wait for the migrations.
    expect(screen.queryByTestId('layout-slot')).not.toBeInTheDocument();
    expect(screen.getByText('app_loading_message')).toBeInTheDocument();

    finishInit(null);
    await waitFor(() => expect(screen.getByTestId('layout-slot')).toBeInTheDocument(), {
      timeout: 2000
    });
  });

  it('never mounts the page before the onboarding wizard on a first launch', async () => {
    const { settingsState } = await import('#lib/state/settings.svelte.ts');
    settingsState.settings.has_completed_onboarding = false;
    let finishSettings: () => void = () => {};
    settingsState.initialize = vi.fn(
      () => new Promise<void>((resolve) => (finishSettings = resolve))
    );

    mockSuccessfulStartup();
    render(Layout, { children: createChildrenSnippet() });
    await waitFor(() => expect(settingsState.initialize).toHaveBeenCalled(), { timeout: 2000 });

    expect(screen.queryByTestId('layout-slot')).not.toBeInTheDocument();
    expect(screen.getByText('app_loading_message')).toBeInTheDocument();

    finishSettings();
    await waitFor(() => expect(screen.getByText('onboarding_title')).toBeInTheDocument(), {
      timeout: 2000
    });
    expect(screen.queryByTestId('layout-slot')).not.toBeInTheDocument();
  });

  it('removes the #app-loading spinner element on mount', async () => {
    const loader = document.createElement('div');
    loader.id = 'app-loading';
    document.body.appendChild(loader);
    mockSuccessfulStartup();
    render(Layout, { children: createChildrenSnippet() });
    await waitFor(() => expect(document.getElementById('app-loading')).toBeNull(), {
      timeout: 2000
    });
  });

  it('calls settingsState.initialize on mount', async () => {
    const { settingsState } = await import('#lib/state/settings.svelte.ts');
    mockSuccessfulStartup();
    render(Layout, { children: createChildrenSnippet() });
    await waitFor(() => expect(settingsState.initialize).toHaveBeenCalled(), { timeout: 2000 });
  });

  it('loads the budget of the home page during startup', async () => {
    mockSuccessfulStartup();
    render(Layout, { children: createChildrenSnippet() });

    await waitFor(() => {
      expect(loadBudget).toHaveBeenCalledTimes(1);
    });
  });

  it('mounts initialization surface within 100ms in test environment', () => {
    mockInvoke.mockImplementation(pendingPromise);
    const start = performance.now();
    const { container } = render(Layout, { children: createChildrenSnippet() });
    const elapsed = performance.now() - start;

    expect(container.querySelector('.animate-spin')).not.toBeNull();
    expect(elapsed).toBeLessThan(100);
  });

  it('keeps dashboard shell unmounted while onboarding status is unresolved', async () => {
    const { settingsState } = await import('#lib/state/settings.svelte.ts');
    settingsState.initialize = vi.fn(
      () => new Promise<void>((resolve) => setTimeout(() => resolve(), 60_000))
    );

    mockInvoke.mockImplementation(pendingPromise);
    render(Layout, { children: createChildrenSnippet() });

    expect(screen.queryByTestId('layout-slot')).not.toBeInTheDocument();
    expect(screen.getByText('app_loading_message')).toBeInTheDocument();
  });

  it('defaults to onboarding wizard when has_completed_onboarding is false', async () => {
    const { settingsState } = await import('#lib/state/settings.svelte.ts');
    settingsState.settings.has_completed_onboarding = false;

    mockSuccessfulStartup();
    render(Layout, { children: createChildrenSnippet() });

    await waitFor(() => expect(screen.getByText('onboarding_title')).toBeInTheDocument(), {
      timeout: 2000
    });

    expect(invoked()).not.toContain('init_database');

    settingsState.settings.has_completed_onboarding = true;
  });
});
