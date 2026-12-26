<script lang="ts">
  import { page } from '$app/state';
  import { beforeNavigate } from '$app/navigation';
  import '../app.css';
  import './layout.css';
  import SidebarNavigation from '#lib/components/SidebarNavigation.svelte';
  import BottomNavigation from '#lib/components/BottomNavigation.svelte';
  import SearchBar from '#lib/components/SearchBar.svelte';
  import SignalFailureView from '#lib/components/signal-failure/SignalFailureView.svelte';
  import TrainFront from '@lucide/svelte/icons/train-front';
  import { fade } from 'svelte/transition';
  import { appState } from '#lib/stores/app.svelte.ts';
  import { applyLanguage, localeState } from '#lib/stores/locale.svelte.ts';
  import { themeState } from '#lib/stores/themeStore.svelte.ts';
  import { holdNavigation, holdWindowClose } from '#lib/navigation-guard.ts';
  import { log } from '#lib/tauri-logger.ts';
  import * as m from '#lib/paraglide/messages.js';
  import { generateErrorId } from '#lib/services/error-id.ts';
  import {
    createWishlistState,
    setWishlistContext
  } from '#lib/features/wishlists/WishlistState.svelte.ts';
  import {
    createDashboardState,
    setDashboardContext
  } from '#lib/features/dashboard/DashboardState.svelte.ts';
  import { createDepotState, setDepotContext } from '#lib/features/depot/DepotState.svelte.ts';
  import {
    SceneryInventoryService,
    setSceneryInventoryContext
  } from '#lib/features/scenery-inventory/index.ts';
  import { PublicationsState, setPublicationsContext } from '#lib/features/publications/index.ts';
  import { SparePartsService, setSparePartsContext } from '#lib/features/spare-parts/index.ts';
  import {
    TrackInventoryService,
    setTrackInventoryContext
  } from '#lib/features/track-inventory/index.ts';
  import { Toaster } from '#lib/components/ui/sonner/index.ts';
  import * as Tooltip from '#lib/components/ui/tooltip/index.ts';
  import { safeInvoke } from '#lib/services/index.ts';
  import { onMount, setContext } from 'svelte';
  import { settingsState } from '#lib/features/settings/SettingsState.svelte.ts';
  import { regionalManager } from '#lib/features/settings/RegionalManager.svelte.ts';
  import { collectionState } from '#lib/features/collection/CollectionState.svelte.ts';
  import { listen } from '@tauri-apps/api/event';
  import PurchaseDrawer from '#lib/features/purchases/PurchaseDrawer.svelte';
  import { recordedPurchases } from '#lib/features/purchases/recordedPurchases.svelte.ts';
  import AddWishlistItemDrawer from '#lib/features/wishlists/AddWishlistItemDrawer.svelte';
  import LogMaintenanceDrawer from '#lib/features/maintenance/components/LogMaintenanceDrawer.svelte';
  import { financeState } from '#lib/state/finance.svelte.ts';
  import WelcomeWizard from '#lib/features/onboarding/WelcomeWizard.svelte';
  import {
    bootstrapNeedsOnboarding,
    completeOnboardingStatus
  } from '#lib/features/onboarding/onboarding-state.svelte.ts';

  let loading = $state(true);
  let needsOnboarding = $state(false);
  let error = $state<string | null>(null);
  let showPurchaseDrawer = $state(false);
  let showWishlistDrawer = $state(false);
  let showLogMaintenanceDrawer = $state(false);
  let maintenanceLocoId = $state<string | null>(null);
  let sidebarCollapsed = $state(false);
  let { children } = $props();

  const constrainedPagePrefixes: string[] = [];
  const useConstrainedPageContent = $derived(
    constrainedPagePrefixes.some(
      (prefix) => page.url.pathname === prefix || page.url.pathname.startsWith(`${prefix}/`)
    )
  );

  // Close all layout-level drawers when the user navigates to another page
  beforeNavigate((navigation) => {
    if (navigation.shallow && navigation.type === 'goto') return;
    if (holdNavigation(navigation)) return;
    showPurchaseDrawer = false;
    showWishlistDrawer = false;
    showLogMaintenanceDrawer = false;
  });

  // Expose open function so any child route can open the purchase drawer
  setContext('openPurchaseDrawer', () => {
    showPurchaseDrawer = true;
  });

  // Expose open function so any child route can open the wishlist item drawer
  setContext('openWishlistDrawer', () => {
    showWishlistDrawer = true;
  });

  // Expose open function so any child route can open the log maintenance drawer
  setContext('openLogMaintenanceDrawer', (ownedRollingStockId?: string) => {
    maintenanceLocoId = ownedRollingStockId ?? null;
    showLogMaintenanceDrawer = true;
  });

  // Create and provide contexts
  const wishlistState = createWishlistState();
  const dashboardState = createDashboardState();
  const depotState = createDepotState();
  const publicationsState = new PublicationsState();
  const trackInventoryService = new TrackInventoryService();

  setWishlistContext(wishlistState);
  setDashboardContext(dashboardState);
  setDepotContext(depotState);
  setTrackInventoryContext(trackInventoryService);
  setSceneryInventoryContext(new SceneryInventoryService());
  setSparePartsContext(new SparePartsService());
  setPublicationsContext(publicationsState);

  type TauriAwareWindow = Window & {
    __TAURI_INTERNALS__?: unknown;
  };

  function hasTauriBridge(): boolean {
    return (
      typeof window !== 'undefined' && (window as TauriAwareWindow).__TAURI_INTERNALS__ != null
    );
  }

  function isTauriHosted(): boolean {
    return typeof window !== 'undefined' && window.location.host === 'tauri.localhost';
  }

  async function waitForTauriBridge(timeoutMs = 4_000, pollMs = 50): Promise<boolean> {
    if (hasTauriBridge()) return true;

    const startedAt = Date.now();
    while (Date.now() - startedAt < timeoutMs) {
      await new Promise((resolve) => setTimeout(resolve, pollMs));
      if (hasTauriBridge()) {
        return true;
      }
    }

    return false;
  }

  // Manage Tauri event listeners and finance state subscription using $effect
  // so setup and cleanup are co-located.
  $effect(() => {
    let cancelled = false;
    let unlistenPurchase: (() => void) | undefined;
    let unlistenMaintenance: (() => void) | undefined;

    const setupListeners = async () => {
      try {
        const u1 = await listen('open-purchase-drawer', () => {
          showPurchaseDrawer = true;
        });
        const u2 = await listen('open-maintenance-drawer', () => {
          maintenanceLocoId = null;
          showLogMaintenanceDrawer = true;
        });

        // If the effect was torn down while we were awaiting, clean up immediately.
        if (cancelled) {
          u1();
          u2();
          return;
        }

        unlistenPurchase = u1;
        unlistenMaintenance = u2;
      } catch {
        // Tauri not available (e.g. test environment) — skip listener
      }

      if (!cancelled) {
        await financeState.startListening();
      }
    };

    setupListeners();

    return () => {
      cancelled = true;
      unlistenPurchase?.();
      unlistenMaintenance?.();
      financeState.stopListening();
    };
  });

  $effect(() => {
    let cancelled = false;
    let stopHolding: (() => void) | undefined;

    void (async () => {
      try {
        if (isTauriHosted()) await waitForTauriBridge();
        const stop = await holdWindowClose();
        if (cancelled) stop();
        else stopHolding = stop;
      } catch (err) {
        // Without it, the window closes as usual
        log.warn(`Unsaved changes are not checked when the window closes: ${String(err)}`);
      }
    })();

    return () => {
      cancelled = true;
      stopHolding?.();
    };
  });

  onMount(() => {
    void (async () => {
      try {
        if (isTauriHosted()) {
          const bridgeReady = await waitForTauriBridge();
          if (!bridgeReady) {
            throw new Error('Tauri bridge did not become ready during startup');
          }
        }

        // Show the window before any backend work so Android never stays on a blank surface
        // if settings initialization or IPC setup is slow.
        const showWindowResult = await safeInvoke<void>('show_main_window');
        if (!showWindowResult.ok) {
          log.warn(`Failed to show main window: ${String(showWindowResult.error)}`);
        }

        // Ensure the initial app-loading spinner from app.html is removed promptly.
        const loader = document.getElementById('app-loading');
        if (loader) {
          loader.remove();
        }

        // 0. Initialize settings and derive onboarding status.
        await settingsState.initialize();
        await applyLanguage(settingsState.settings.language);
        needsOnboarding = bootstrapNeedsOnboarding(settingsState.settings);

        // 0a. Detect OS locale for regional formatting.
        await regionalManager.init();

        // 1. Initialize theme from settings.
        await themeState.initializeFromSettings();

        if (needsOnboarding) {
          loading = false;
          return;
        }

        // 3. Fetch app version (non-critical, but good to have early).
        const versionResult = await safeInvoke<string>('get_app_version');
        if (versionResult.ok) {
          appState.setVersion(versionResult.data);
        }

        // 4. Initialize Database (Critical).
        const initResult = await safeInvoke<void>('init_database');
        if (!initResult.ok) {
          const message =
            initResult.error?.message ??
            String(initResult.error ?? 'Database initialization failed');
          throw new Error(message);
        }

        // Pages query the database as soon as they mount, so keep the loading screen
        // up until the migrations have run.
        loading = false;

        await Promise.all([
          dashboardState.load(),
          collectionState.fetchCollection(),
          wishlistState.fetchWishlists(),
          financeState.ensureLoaded()
        ]);
      } catch (err) {
        log.error(`Startup failed: ${String(err)}`);
        // Capture the error to show in the UI.
        error = err instanceof Error ? err.message : String(err);
        loading = false;
      }
    })();
  });
</script>

{#if error}
  <SignalFailureView
    errorId={generateErrorId()}
    moduleLabel={m.module_label_signal_box()}
    onReset={() => {
      window.location.href = '/';
    }}
  />
{:else if loading}
  <!-- No outro: until it ended, this would push the app that replaces it below the window -->
  <div
    class="flex h-screen w-full flex-col items-center justify-center overflow-hidden bg-background font-sans text-foreground"
    in:fade={{ delay: 1 }}
  >
    <div class="flex flex-col items-center gap-4">
      <div class="flex items-center gap-3">
        <div
          class="h-10 w-10 animate-spin rounded-full border-2 border-primary border-t-transparent"
        ></div>
        <div class="flex items-center gap-2">
          <TrainFront class="text-primary" size={28} />
          <span class="text-lg font-semibold tracking-wide">{m.app_name()}</span>
        </div>
      </div>
      <p class="text-sm text-muted-foreground">{m.app_loading_message()}</p>
    </div>
  </div>
{:else if needsOnboarding}
  <WelcomeWizard
    onComplete={async () => {
      needsOnboarding = false;
      loading = true;
      try {
        await completeOnboardingStatus(settingsState);
        await applyLanguage(settingsState.settings.language);

        const versionResult = await safeInvoke<string>('get_app_version');
        if (versionResult.ok) {
          appState.setVersion(versionResult.data);
        }

        const initResult = await safeInvoke<void>('init_database');
        if (!initResult.ok) {
          const message =
            initResult.error?.message ??
            String(initResult.error ?? 'Database initialization failed');
          throw new Error(message);
        }

        await Promise.all([
          collectionState.fetchCollection(),
          wishlistState.fetchWishlists(),
          financeState.ensureLoaded()
        ]);
      } catch (err) {
        error = err instanceof Error ? err.message : String(err);
      } finally {
        loading = false;
      }
    }}
  />
{:else}
  <!-- Messages are not reactive: a new language redraws the app -->
  {#key localeState.activeLocale}
    <Tooltip.Provider>
      <div
        class="flex h-screen w-full flex-col overflow-hidden bg-sidebar font-sans text-foreground lg:flex-row"
        in:fade={{ delay: 1 }}
      >
        <!-- Sidebar Left (Desktop) -->
        <div
          class="relative z-50 hidden h-full shrink-0 overflow-hidden lg:block"
          style:width={sidebarCollapsed ? '64px' : '256px'}
          style="transition: width 0.35s cubic-bezier(0.34, 1.56, 0.64, 1);"
        >
          <SidebarNavigation
            collapsed={sidebarCollapsed}
            onToggle={() => (sidebarCollapsed = !sidebarCollapsed)}
          />
        </div>

        <!-- Transparent, so that sidebar and header share one unbroken surface -->
        <div class="relative flex h-full min-w-0 flex-1 flex-col overflow-hidden">
          <!-- Header -->
          <header class="sticky top-0 z-50" data-tauri-drag-region>
            <div class="flex items-center justify-between p-4" style="pointer-events: auto;">
              <!-- Mobile: Logo / Brand (Visible only when sidebar is hidden) -->
              <div class="flex items-center gap-2 lg:hidden">
                <TrainFront class="text-primary" size={24} />
                <span class="text-sm font-bold tracking-widest uppercase">{m.app_name()}</span>
              </div>

              <!-- Right Actions -->
              <div class="ml-auto flex items-center gap-4">
                <SearchBar />
              </div>
            </div>
          </header>

          <!-- Page Content (recessed below the sidebar and header) -->
          <main class="shell-well relative flex-1 overflow-hidden">
            <div class="h-full w-full max-w-full overflow-y-auto p-4 pb-24 lg:p-8 lg:pb-8">
              {#key page.url.pathname}
                <div
                  in:fade={{ duration: 150, delay: 1 }}
                  class={['space-y-8', useConstrainedPageContent && 'page-content-constrained']}
                >
                  {@render children()}
                </div>
              {/key}
            </div>
          </main>

          <!-- Footer / Bottom Nav -->
          <BottomNavigation />
          <!-- Clear of the search bar, the close button of a drawer, its footer and the bottom navigation -->
          <Toaster
            richColors
            position="bottom-center"
            offset={{ bottom: 88 }}
            mobileOffset={{ bottom: 88 }}
          />
        </div>
      </div>

      {#if showPurchaseDrawer}
        <PurchaseDrawer
          onClose={() => (showPurchaseDrawer = false)}
          onSaved={() => {
            void collectionState.forceRefresh();
            void dashboardState.load();
            void dashboardState.loadBudget();
            void financeState.refresh();
            void publicationsState.load();
            recordedPurchases.announce();
          }}
        />
      {/if}

      {#if showWishlistDrawer}
        <AddWishlistItemDrawer
          open={showWishlistDrawer}
          onClose={() => (showWishlistDrawer = false)}
          onSaved={() => (showWishlistDrawer = false)}
        />
      {/if}

      {#if showLogMaintenanceDrawer}
        <LogMaintenanceDrawer
          open={showLogMaintenanceDrawer}
          initialLocoId={maintenanceLocoId}
          onClose={() => (showLogMaintenanceDrawer = false)}
          onSuccess={() => void dashboardState.loadDueMaintenance()}
        />
      {/if}
    </Tooltip.Provider>
  {/key}
{/if}
