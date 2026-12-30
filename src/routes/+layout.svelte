<script lang="ts">
  import { page } from '$app/state';
  import { beforeNavigate } from '$app/navigation';
  import '../app.css';
  import './layout.css';
  import LogoSprite from '#lib/components/LogoSprite.svelte';
  import SidebarNavigation from '#lib/components/SidebarNavigation.svelte';
  import BottomNavigation from '#lib/components/BottomNavigation.svelte';
  import PageBar from '#lib/components/PageBar.svelte';
  import DatabaseFailureView from '#lib/components/signal-failure/DatabaseFailureView.svelte';
  import SignalFailureView from '#lib/components/signal-failure/SignalFailureView.svelte';
  import TrainFront from '@lucide/svelte/icons/train-front';
  import { fade } from 'svelte/transition';
  import { GlobalDrawers, setGlobalDrawers } from '#lib/state/global-drawers.svelte.ts';
  import { AppStartup } from '#lib/state/startup.svelte.ts';
  import { manufacturerLogos } from '#lib/state/manufacturer-logos.svelte.ts';
  import { railwayCompanyLogos } from '#lib/state/railway-company-logos.svelte.ts';
  import { localeState } from '#lib/state/locale.svelte.ts';
  import { guardWindowClose, holdNavigation } from '#lib/navigation-guard.ts';
  import { handleBackButton } from '#lib/back-button.ts';
  import * as m from '#lib/paraglide/messages.js';
  import { generateErrorId } from '#lib/services/error-id.ts';
  import {
    AddWishlistItemDrawer,
    createWishlistState,
    setWishlistContext
  } from '#lib/features/wishlists/index.ts';
  import { DashboardState, setDashboardContext } from '#lib/features/dashboard/index.ts';
  import { ExportState, setExportContext } from '#lib/features/backup/index.ts';
  import { CloudBackupState, setCloudBackupContext } from '#lib/features/cloud-backup/index.ts';
  import { createDepotState, setDepotContext } from '#lib/features/depot/index.ts';
  import { PublicationsState, setPublicationsContext } from '#lib/features/publications/index.ts';
  import { Toaster } from '#lib/components/ui/sonner/index.ts';
  import * as Tooltip from '#lib/components/ui/tooltip/index.ts';
  import { onMount, untrack } from 'svelte';
  import { getErrorMessage } from '#lib/shared/domain/index.ts';
  import { toaster } from '#lib/toaster.ts';
  import { createCollectionState, setCollectionContext } from '#lib/features/collecting/index.ts';
  import { SearchBar } from '#lib/features/search/index.ts';
  import { PrototypeLibrary, setPrototypeLibrary } from '#lib/features/prototypes/index.ts';
  import { PurchaseDrawer } from '#lib/features/purchases/index.ts';
  import { LibraryState, setLibraryContext } from '#lib/features/settings/index.ts';
  import { LogMaintenanceDrawer } from '#lib/features/maintenance/index.ts';
  import { WelcomeWizard } from '#lib/features/onboarding/index.ts';

  let sidebarCollapsed = $state(false);
  let isScrolled = $state(false);
  let { children } = $props();

  const constrainedPagePrefixes: string[] = [];
  const useConstrainedPageContent = $derived(
    constrainedPagePrefixes.some(
      (prefix) => page.url.pathname === prefix || page.url.pathname.startsWith(`${prefix}/`)
    )
  );

  /** Raises the header above the content that scrolls under it. Each page starts from its top. */
  function trackScroll(node: HTMLElement) {
    const update = () => (isScrolled = node.scrollTop > 0);
    node.addEventListener('scroll', update, { passive: true });
    return () => {
      node.removeEventListener('scroll', update);
      isScrolled = false;
    };
  }

  // Close all layout-level drawers when the user navigates to another page
  beforeNavigate((navigation) => {
    if (navigation.shallow && navigation.type === 'goto') return;
    if (holdNavigation(navigation)) return;
    drawers.closeAll();
  });

  // Create and provide contexts
  const drawers = new GlobalDrawers();
  const collectionState = createCollectionState();
  // The collection has the names of prototypes, liveries and manufacturers, and the ids of sellers
  const prototypeLibrary = new PrototypeLibrary(() => collectionState.invalidate());
  const libraryState = new LibraryState(() => collectionState.invalidate());
  const wishlistState = createWishlistState();
  const dashboardState = new DashboardState();
  const depotState = createDepotState();
  const publicationsState = new PublicationsState();
  const cloudBackupState = new CloudBackupState();
  const exportState = new ExportState();

  setGlobalDrawers(drawers);
  setCollectionContext(collectionState);
  setPrototypeLibrary(prototypeLibrary);
  setLibraryContext(libraryState);
  setWishlistContext(wishlistState);
  setDashboardContext(dashboardState);
  setDepotContext(depotState);
  setPublicationsContext(publicationsState);
  setCloudBackupContext(cloudBackupState);
  setExportContext(exportState);

  const startup = new AppStartup(() =>
    Promise.all([
      dashboardState.loadBudget(),
      collectionState.fetchCollection(),
      wishlistState.fetchWishlists(),
      manufacturerLogos.load(),
      railwayCompanyLogos.load()
    ])
  );

  $effect(() => {
    const { error } = collectionState;
    if (error) untrack(() => toaster.error(getErrorMessage(error), { duration: 5000 }));
  });
  $effect(() => guardWindowClose());
  $effect(() => handleBackButton());

  onMount(() => {
    void startup.start();
  });
</script>

<svelte:window
  onkeydown={(event) => {
    if (startup.phase === 'ready') drawers.handleShortcut(event);
  }}
/>

{#if startup.phase === 'failed' && startup.databaseFailure}
  <DatabaseFailureView
    failure={startup.databaseFailure}
    errorId={generateErrorId()}
    onReset={() => {
      window.location.href = '/';
    }}
  />
{:else if startup.phase === 'failed'}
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
  <LogoSprite />
  <!-- Messages are not reactive: a new language redraws the app -->
  {#key localeState.activeLocale}
    <Tooltip.Provider>
      <div
        class="shell flex h-screen w-full flex-col overflow-hidden bg-sidebar font-sans text-foreground lg:flex-row"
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
        <div
          class="relative flex h-full min-w-0 flex-1 flex-col overflow-hidden"
          data-scrolled={isScrolled || undefined}
        >
          <!-- Header. In small windows below the z-40 backdrops, so that drawers cover it. -->
          <header class="shell-header sticky top-0 z-35 lg:z-50" data-tauri-drag-region>
            <div
              class="flex h-14 items-center gap-1 px-4 lg:h-auto lg:py-4"
              style="pointer-events: auto;"
            >
              <PageBar />
              <div class="ml-auto">
                <SearchBar />
              </div>
            </div>
          </header>

          <!-- Page Content (recessed below the sidebar and header) -->
          <main class="shell-well relative flex-1 overflow-hidden">
            {#key page.url.pathname}
              <div
                class="h-full w-full max-w-full overflow-y-auto p-4 pb-24 lg:p-8 lg:pb-8"
                in:fade={{ duration: 150, delay: 1 }}
                {@attach trackScroll}
              >
                <div class={['space-y-8', useConstrainedPageContent && 'page-content-constrained']}>
                  {@render children()}
                </div>
              </div>
            {/key}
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
            void dashboardState.loadBudget();
            void publicationsState.load();
            drawers.announceSaved('purchase');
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
          onSuccess={() => {
            void dashboardState.loadDueMaintenance();
            drawers.announceSaved('service');
          }}
        />
      {/if}
    </Tooltip.Provider>
  {/key}
{/if}
