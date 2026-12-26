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
  import { GlobalDrawers, setGlobalDrawers } from '#lib/state/global-drawers.svelte.ts';
  import { AppStartup } from '#lib/state/startup.svelte.ts';
  import { localeState } from '#lib/state/locale.svelte.ts';
  import { guardWindowClose, holdNavigation } from '#lib/navigation-guard.ts';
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
  import { onMount } from 'svelte';
  import { collectionState } from '#lib/features/collection/CollectionState.svelte.ts';
  import PurchaseDrawer from '#lib/features/purchases/PurchaseDrawer.svelte';
  import { recordedPurchases } from '#lib/features/purchases/recordedPurchases.svelte.ts';
  import AddWishlistItemDrawer from '#lib/features/wishlists/AddWishlistItemDrawer.svelte';
  import LogMaintenanceDrawer from '#lib/features/maintenance/components/LogMaintenanceDrawer.svelte';
  import { financeState } from '#lib/state/finance.svelte.ts';
  import WelcomeWizard from '#lib/features/onboarding/WelcomeWizard.svelte';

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
    drawers.closeAll();
  });

  // Create and provide contexts
  const drawers = new GlobalDrawers();
  const wishlistState = createWishlistState();
  const dashboardState = createDashboardState();
  const depotState = createDepotState();
  const publicationsState = new PublicationsState();
  const trackInventoryService = new TrackInventoryService();

  setGlobalDrawers(drawers);
  setWishlistContext(wishlistState);
  setDashboardContext(dashboardState);
  setDepotContext(depotState);
  setTrackInventoryContext(trackInventoryService);
  setSceneryInventoryContext(new SceneryInventoryService());
  setSparePartsContext(new SparePartsService());
  setPublicationsContext(publicationsState);

  const startup = new AppStartup(() =>
    Promise.all([
      dashboardState.load(),
      collectionState.fetchCollection(),
      wishlistState.fetchWishlists(),
      financeState.ensureLoaded()
    ])
  );

  $effect(() => drawers.followMenu());
  $effect(() => guardWindowClose());
  $effect(() => {
    void financeState.startListening();
    return () => financeState.stopListening();
  });

  onMount(() => {
    void startup.start();
  });
</script>

{#if startup.phase === 'failed'}
  <SignalFailureView
    errorId={generateErrorId()}
    moduleLabel={m.module_label_signal_box()}
    onReset={() => {
      window.location.href = '/';
    }}
  />
{:else if startup.phase === 'loading'}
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
{:else if startup.phase === 'welcome'}
  <WelcomeWizard onComplete={() => void startup.finishWelcome()} />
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

      {#if drawers.isPurchaseOpen}
        <PurchaseDrawer
          onClose={() => drawers.closePurchase()}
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

      {#if drawers.isWishlistItemOpen}
        <AddWishlistItemDrawer
          open
          onClose={() => drawers.closeWishlistItem()}
          onSaved={() => drawers.closeWishlistItem()}
        />
      {/if}

      {#if drawers.isMaintenanceOpen}
        <LogMaintenanceDrawer
          open
          initialLocoId={drawers.vehicleId}
          onClose={() => drawers.closeMaintenance()}
          onSuccess={() => void dashboardState.loadDueMaintenance()}
        />
      {/if}
    </Tooltip.Provider>
  {/key}
{/if}
