import { describe, it, expect, vi, beforeEach } from 'vitest';
import { cleanup, render, screen, waitFor } from '@testing-library/svelte';
import { createRawSnippet } from 'svelte';

// ── Mocks ────────────────────────────────────────────────────

vi.mock('@tauri-apps/api/core', () => ({ invoke: vi.fn() }));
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

vi.mock('#lib/features/settings/SettingsState.svelte.ts', () => ({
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

vi.mock('#lib/stores/themeStore.svelte.ts', () => ({
  themeState: {
    initializeFromSettings: vi.fn().mockResolvedValue(undefined),
    setTheme: vi.fn().mockResolvedValue(undefined)
  }
}));

// ── App state store ──

vi.mock('#lib/stores/app.svelte.ts', () => ({
  appState: {
    version: '',
    setVersion: vi.fn()
  }
}));

// ── safeInvoke from #lib/services ──

const mockSafeInvoke = vi.hoisted(() => vi.fn());
vi.mock('#lib/services/index.ts', () => ({
  safeInvoke: mockSafeInvoke,
  getErrorMessage: vi.fn((e: unknown) => String(e))
}));

// ── Feature contexts ──

vi.mock('#lib/features/collection/CollectionState.svelte.ts', () => ({
  collectionState: {
    fetchCollection: vi.fn().mockResolvedValue(undefined),
    forceRefresh: vi.fn().mockResolvedValue(undefined)
  },
  createCollectionState: vi.fn(() => ({})),
  setCollectionContext: vi.fn(),
  getCollectionContext: vi.fn(() => ({})),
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

vi.mock('#lib/features/dashboard/DashboardState.svelte.ts', () => ({
  createDashboardState: vi.fn(() => ({
    load: vi.fn().mockResolvedValue(undefined),
    loadBudget: vi.fn().mockResolvedValue(undefined),
    retry: vi.fn().mockResolvedValue(undefined),
    data: null,
    isLoading: false,
    error: null
  })),
  setDashboardContext: vi.fn(),
  getDashboardContext: vi.fn(() => ({}))
}));

const { mockFinanceState } = vi.hoisted(() => ({
  mockFinanceState: {
    ensureLoaded: vi.fn().mockResolvedValue(undefined),
    startListening: vi.fn().mockResolvedValue(undefined),
    stopListening: vi.fn()
  }
}));

vi.mock('#lib/state/finance.svelte.ts', () => ({
  financeState: mockFinanceState
}));

vi.mock('#lib/features/depot/DepotState.svelte.ts', () => ({
  createDepotState: vi.fn(() => ({})),
  setDepotContext: vi.fn(),
  getDepotContext: vi.fn(() => ({}))
}));

vi.mock('#lib/features/track-inventory/index.ts', () => ({
  TrackInventoryService: class TrackInventoryService {},
  setTrackInventoryContext: vi.fn(),
  getTrackInventoryContext: vi.fn(() => ({}))
}));

vi.mock('#lib/features/backup/export/export.controller.svelte.ts', () => ({
  exportController: {},
  createExportController: vi.fn(() => ({})),
  setExportContext: vi.fn(),
  getExportContext: vi.fn(() => ({}))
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
vi.mock('#lib/components/SearchBar.svelte', () => ({
  default: function SearchBarStub() {}
}));
vi.mock('#lib/components/ui/sonner/index.ts', () => ({
  Toaster: function ToasterStub() {}
}));
vi.mock('#lib/features/purchases/PurchaseDrawer.svelte', () => ({
  default: function PurchaseDrawerStub() {}
}));

// ── Test target ───────────────────────────────────────────────

import Layout from '../../routes/+layout.svelte';

// Helper to set up default successful safeInvoke responses
function mockSuccessfulStartup() {
  mockSafeInvoke.mockImplementation(async (command: string) => {
    if (command === 'show_main_window') return { ok: true, data: undefined };
    if (command === 'get_app_version') return { ok: true, data: '1.0.0' };
    if (command === 'init_database') return { ok: true, data: undefined };
    return { ok: true, data: undefined };
  });
}

// Helper to create an empty children snippet
function createChildrenSnippet() {
  return createRawSnippet(() => ({
    render: () => '<span data-testid="layout-slot"></span>',
    setup: () => {}
  }));
}

describe('routes/+layout.svelte', () => {
  beforeEach(async () => {
    cleanup(); // Force unmount from previous test before clearing mocks
    vi.clearAllMocks();
    // Remove any leftover #app-loading nodes
    document.getElementById('app-loading')?.remove();

    mockAppWindow.onCloseRequested.mockResolvedValue(() => {});
    mockFinanceState.ensureLoaded = vi.fn().mockResolvedValue(undefined);
    mockFinanceState.startListening = vi.fn().mockResolvedValue(undefined);
    mockFinanceState.stopListening = vi.fn();

    const { settingsState } = await import('#lib/features/settings/SettingsState.svelte.ts');
    settingsState.initialize = vi.fn().mockResolvedValue(undefined);
    settingsState.settings.has_completed_onboarding = true;
  });

  // A deferred promise that never resolves within the test lifetime, used to
  // keep the component in the "loading" state without flooding the microtask queue.
  const pendingPromise = () => new Promise<never>((resolve) => setTimeout(resolve, 60_000));

  it('renders without throwing', () => {
    mockSafeInvoke.mockImplementation(pendingPromise);
    expect(() => render(Layout, { children: createChildrenSnippet() })).not.toThrow();
  });

  it('listens to the requests to close the window until it is removed', async () => {
    const stop = vi.fn();
    mockAppWindow.onCloseRequested.mockResolvedValue(stop);
    mockSafeInvoke.mockImplementation(pendingPromise);

    const { unmount } = render(Layout, { children: createChildrenSnippet() });
    expect(mockAppWindow.onCloseRequested).toHaveBeenCalledOnce();
    await vi.advanceTimersByTimeAsync(0);
    expect(stop).not.toHaveBeenCalled();

    unmount();
    expect(stop).toHaveBeenCalledOnce();
  });

  it('shows a loading spinner during application initialisation', () => {
    mockSafeInvoke.mockImplementation(pendingPromise);
    const { container } = render(Layout, { children: createChildrenSnippet() });
    const spinner = container.querySelector('.animate-spin');
    expect(spinner).not.toBeNull();
  });

  it('shows app brand during loading', () => {
    mockSafeInvoke.mockImplementation(pendingPromise);
    render(Layout, { children: createChildrenSnippet() });
    expect(screen.getByText('app_name')).toBeInTheDocument();
  });

  it('shows a "Startup Failed" error when init_database fails', async () => {
    mockSafeInvoke.mockImplementation(async (command: string) => {
      if (command === 'show_main_window') return { ok: true, data: undefined };
      if (command === 'get_app_version') return { ok: true, data: '1.0.0' };
      if (command === 'init_database') return { ok: false, error: { message: 'DB init error' } };
      return { ok: true, data: undefined };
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
    await waitFor(() => expect(mockSafeInvoke).toHaveBeenCalledWith('init_database'), {
      timeout: 2000
    });
  });

  it('keeps the page unmounted until init_database completes', async () => {
    let finishInit: (result: { ok: true; data: undefined }) => void = () => {};
    mockSafeInvoke.mockImplementation((command: string) =>
      command === 'init_database'
        ? new Promise((resolve) => (finishInit = resolve))
        : Promise.resolve({ ok: true, data: undefined })
    );

    render(Layout, { children: createChildrenSnippet() });
    await waitFor(() => expect(mockSafeInvoke).toHaveBeenCalledWith('init_database'), {
      timeout: 2000
    });

    // The page queries the database on mount, so it must wait for the migrations.
    expect(screen.queryByTestId('layout-slot')).not.toBeInTheDocument();
    expect(screen.getByText('app_loading_message')).toBeInTheDocument();

    finishInit({ ok: true, data: undefined });
    await waitFor(() => expect(screen.getByTestId('layout-slot')).toBeInTheDocument(), {
      timeout: 2000
    });
  });

  it('never mounts the page before the onboarding wizard on a first launch', async () => {
    const { settingsState } = await import('#lib/features/settings/SettingsState.svelte.ts');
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
    const { settingsState } = await import('#lib/features/settings/SettingsState.svelte.ts');
    mockSuccessfulStartup();
    render(Layout, { children: createChildrenSnippet() });
    await waitFor(() => expect(settingsState.initialize).toHaveBeenCalled(), { timeout: 2000 });
  });

  it('hydrates finance state during successful startup', async () => {
    mockSuccessfulStartup();
    render(Layout, { children: createChildrenSnippet() });

    await waitFor(() => {
      expect(mockFinanceState.ensureLoaded).toHaveBeenCalledTimes(1);
    });
  });

  it('mounts initialization surface within 100ms in test environment', () => {
    mockSafeInvoke.mockImplementation(pendingPromise);
    const start = performance.now();
    const { container } = render(Layout, { children: createChildrenSnippet() });
    const elapsed = performance.now() - start;

    expect(container.querySelector('.animate-spin')).not.toBeNull();
    expect(elapsed).toBeLessThan(100);
  });

  it('keeps dashboard shell unmounted while onboarding status is unresolved', async () => {
    const { settingsState } = await import('#lib/features/settings/SettingsState.svelte.ts');
    settingsState.initialize = vi.fn(
      () => new Promise<void>((resolve) => setTimeout(() => resolve(), 60_000))
    );

    mockSafeInvoke.mockImplementation(pendingPromise);
    render(Layout, { children: createChildrenSnippet() });

    expect(screen.queryByTestId('layout-slot')).not.toBeInTheDocument();
    expect(screen.getByText('app_loading_message')).toBeInTheDocument();
  });

  it('defaults to onboarding wizard when has_completed_onboarding is false', async () => {
    const { settingsState } = await import('#lib/features/settings/SettingsState.svelte.ts');
    settingsState.settings.has_completed_onboarding = false;

    mockSuccessfulStartup();
    render(Layout, { children: createChildrenSnippet() });

    await waitFor(() => expect(screen.getByText('onboarding_title')).toBeInTheDocument(), {
      timeout: 2000
    });

    expect(mockSafeInvoke).not.toHaveBeenCalledWith('init_database');

    settingsState.settings.has_completed_onboarding = true;
  });
});
